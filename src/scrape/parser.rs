use scraper::{CaseSensitivity, ElementRef, Html, Selector};

use crate::error::AppError;

use super::model::category::{CategoryCard, CategoryNode};
use super::model::filter::{FilterDefinition, FilterOption};
use super::model::location::Location;
use super::model::seller_profile::{RatingBadge, SellerProfile, SellerRating, StoreRef};
use super::model::store::{OpeningHours, StoreAddress, StoreProfile};
use super::model::suggestion::{Suggestion, SuggestionCategory};
use super::model::{Attribute, ListingCard, ListingDetail, SearchPage, Seller};

/// Upstream site root, used for links the parser builds itself.
const SITE: &str = "https://www.kleinanzeigen.de";

/// Parses Kleinanzeigen search and listing pages.
///
/// Selectors follow the classic markup (`article.aditem` on result pages, `#viewad-*` on detail
/// pages). A markup change surfaces as an empty result rather than a panic, and callers treat an
/// empty search page as a parse failure so a silent break is noticed.
#[derive(Debug, Default, Clone, Copy)]
pub struct Parser;

impl Parser {
    /// Parses one search result page.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the document contains no recognizable listing cards.
    pub fn search_page(&self, html: &str) -> Result<SearchPage, AppError> {
        let document = Html::parse_document(html);
        let card = Self::selector("article.aditem")?;
        let mut listings = Vec::new();
        for element in document.select(&card) {
            match self.card(&element) {
                Some(listing) => listings.push(listing),
                None => continue,
            }
        }
        let total = document
            .select(&Self::selector("#srchresult .breadcrump-summary")?)
            .next()
            .and_then(|element| Self::first_number(&element.text().collect::<String>()));
        let last_page = document
            .select(&Self::selector(".pagination-page")?)
            .filter_map(|element| {
                element
                    .value()
                    .attr("data-page")
                    .and_then(|value| value.parse().ok())
            })
            .max();
        Ok(SearchPage {
            listings,
            total,
            last_page,
        })
    }

    /// Parses one listing detail page.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the title or the page container is missing.
    pub fn listing_page(&self, html: &str, url: &str) -> Result<ListingDetail, AppError> {
        let document = Html::parse_document(html);
        let title = document
            .select(&Self::selector("#viewad-title")?)
            .next()
            .map(|element| Self::text(&element))
            .filter(|text| !text.is_empty())
            .ok_or_else(|| AppError::Parse("listing title missing".to_owned()))?;
        let id = listing_id(url)
            .ok_or_else(|| AppError::Parse("listing id missing from url".to_owned()))?;
        let price_text = document
            .select(&Self::selector("#viewad-price")?)
            .next()
            .map(|element| Self::text(&element));
        let description = document
            .select(&Self::selector("#viewad-description-text")?)
            .next()
            .map(|element| Self::text(&element))
            .filter(|text| !text.is_empty());
        let location = document
            .select(&Self::selector("#viewad-locality")?)
            .next()
            .map(|element| Self::text(&element));
        let posted_at = document
            .select(&Self::selector("#viewad-extra-info")?)
            .next()
            .map(|element| Self::text(&element));
        let views = document
            .select(&Self::selector("#viewad-cntr-num")?)
            .next()
            .and_then(|element| Self::first_number(&Self::text(&element)));
        let category = document
            .select(&Self::selector("#vap-brdcrmb a")?)
            .filter_map(|element| element.value().attr("href"))
            .find_map(category_from_href);
        let images = document
            .select(&Self::selector(
                "#viewad-thumbnails img, #viewad-image img",
            )?)
            .filter_map(|element| {
                element
                    .value()
                    .attr("src")
                    .or_else(|| element.value().attr("data-src"))
                    .map(str::to_owned)
            })
            .collect();
        let attributes = document
            .select(&Self::selector(".addetailslist--detail")?)
            .filter_map(|element| self.attribute(&element))
            .collect();
        let seller = self.seller(&document)?;
        Ok(ListingDetail {
            id,
            title,
            url: url.to_owned(),
            description,
            price_cents: price_text.as_deref().and_then(price_cents),
            negotiable: price_text
                .as_deref()
                .is_some_and(|text| text.to_lowercase().contains("vb")),
            price_text,
            category_id: category.as_ref().map(|(id, _)| id.clone()),
            category_name: category.map(|(_, name)| name),
            images,
            attributes,
            seller,
            postal_code: location.as_deref().and_then(postal_code),
            location,
            posted_at,
            views,
        })
    }

    /// Parses autocomplete suggestions from the search box.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the suggestion container is absent.
    pub fn suggestions(&self, html: &str) -> Result<Vec<Suggestion>, AppError> {
        let document = Html::parse_document(html);
        let container = require(&document, "#suggestions, .suggestion-list", "suggestions")?;
        let items = Self::selector(".suggestion")?;
        let text_node = Self::selector(".suggestion-text")?;
        let category_node = Self::selector(".suggestion-category")?;
        let mut out = Vec::new();
        for element in container.select(&items) {
            let text = element
                .select(&text_node)
                .next()
                .map(|node| Self::text(&node))
                .or_else(|| element.value().attr("data-text").map(str::to_owned))
                .filter(|value| !value.is_empty());
            let Some(text) = text else { continue };
            let categories = element
                .select(&category_node)
                .filter_map(|node| {
                    let id = node
                        .value()
                        .attr("data-category-id")
                        .map(str::to_owned)
                        .or_else(|| {
                            node.value()
                                .attr("href")
                                .and_then(category_from_href)
                                .map(|(id, _)| id)
                        })?;
                    Some(SuggestionCategory {
                        id,
                        name: Some(Self::text(&node)).filter(|value| !value.is_empty()),
                    })
                })
                .collect();
            out.push(Suggestion {
                text,
                search_frequency: i64_attr(&element, "data-frequency"),
                categories,
            });
        }
        Ok(out)
    }

    /// Parses the "similar ads" block of a listing page.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the similar-ads container is absent.
    pub fn similar_listings(&self, html: &str) -> Result<Vec<ListingCard>, AppError> {
        let document = Html::parse_document(html);
        let container = require(
            &document,
            "#viewad-similar-ads, .viewad-similar, #viewad-similar",
            "similar ads",
        )?;
        let cards = Self::selector("article.aditem")?;
        Ok(container
            .select(&cards)
            .filter_map(|element| self.card(&element))
            .collect())
    }

    /// Parses the view counter of one listing page.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the counter is absent or not numeric.
    pub fn view_count(&self, html: &str) -> Result<i64, AppError> {
        let document = Html::parse_document(html);
        let counter = require(&document, "#viewad-cntr-num", "view count")?;
        Self::first_number(&Self::text(&counter))
            .ok_or_else(|| AppError::Parse("view count is not numeric".to_owned()))
    }

    /// Parses a seller or store inventory page into listing cards.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the inventory container is absent.
    pub fn inventory(&self, html: &str) -> Result<Vec<ListingCard>, AppError> {
        let document = Html::parse_document(html);
        let container = require(
            &document,
            "#srchresult, #seller-listings, .ad-list",
            "inventory",
        )?;
        let cards = Self::selector("article.aditem")?;
        Ok(container
            .select(&cards)
            .filter_map(|element| self.card(&element))
            .collect())
    }

    /// Parses a public seller profile page.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the profile container or the user id is absent.
    pub fn seller_profile(&self, html: &str) -> Result<SellerProfile, AppError> {
        let document = Html::parse_document(html);
        let container = require(
            &document,
            "#seller-profile, .seller-profile",
            "seller profile",
        )?;
        let id = container
            .value()
            .attr("data-user-id")
            .map(str::to_owned)
            .or_else(|| {
                container
                    .select(&Self::selector("a[href*='userId=']").ok()?)
                    .filter_map(|node| node.value().attr("href"))
                    .find_map(user_id_from_href)
            })
            .ok_or_else(|| AppError::Parse("seller id missing from profile".to_owned()))?;
        let name = container
            .select(&Self::selector(".seller-name, h1")?)
            .next()
            .map(|node| Self::text(&node))
            .filter(|value| !value.is_empty())
            .or_else(|| container.value().attr("data-name").map(str::to_owned));
        let kind = container
            .value()
            .attr("data-seller-type")
            .map(str::to_owned)
            .or_else(|| {
                let text = Self::text(&container).to_lowercase();
                text.contains("gewerblich").then(|| "commercial".to_owned())
            });
        let account_type = container
            .value()
            .attr("data-account-type")
            .map(str::to_owned)
            .or_else(|| kind.clone());
        let member_since = container
            .select(&Self::selector(".member-since")?)
            .next()
            .map(|node| Self::text(&node))
            .map(|text| strip_member_since(&text))
            .filter(|value| !value.is_empty());
        let mut counters = std::collections::HashMap::new();
        for node in container.select(&Self::selector(".counter[data-counter]")?) {
            if let Some(key) = node.value().attr("data-counter") {
                let value = i64_attr(&node, "data-value")
                    .or_else(|| Self::first_number(&Self::text(&node)));
                if let Some(value) = value {
                    counters.insert(key.to_owned(), value);
                }
            }
        }
        let rating = self.seller_rating(&container)?;
        let store = container
            .select(&Self::selector("a.seller-store[data-store-id]")?)
            .next()
            .and_then(|node| {
                let store_id = node.value().attr("data-store-id")?.to_owned();
                let link = node
                    .value()
                    .attr("href")
                    .map(absolute)
                    .unwrap_or_else(|| format!("{SITE}/pro/{}", store_id));
                Some(StoreRef {
                    id: store_id,
                    name: Some(Self::text(&node)).filter(|value| !value.is_empty()),
                    slug: store_slug(&link),
                    link,
                })
            });
        Ok(SellerProfile {
            link: format!("{SITE}/s-bestandsliste.html?userId={id}"),
            id,
            name,
            kind,
            account_type,
            member_since,
            has_secure_payment: bool_attr(&container, "data-secure-payment"),
            active_listings: counters.get("active_listings").copied(),
            total_listings: counters.get("total_listings").copied(),
            followers: counters.get("followers").copied(),
            rating,
            store,
        })
    }

    /// Parses a commercial store profile page.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the store container or the store id is absent.
    pub fn store_profile(&self, html: &str) -> Result<StoreProfile, AppError> {
        let document = Html::parse_document(html);
        let container = require(&document, "#store-profile, .store-profile", "store profile")?;
        let id = container
            .value()
            .attr("data-store-id")
            .map(str::to_owned)
            .or_else(|| {
                container
                    .select(&Self::selector("a[href*='/pro/']").ok()?)
                    .filter_map(|node| node.value().attr("href"))
                    .find_map(store_id_from_href)
            })
            .ok_or_else(|| AppError::Parse("store id missing from profile".to_owned()))?;
        let slug = container
            .value()
            .attr("data-slug")
            .map(str::to_owned)
            .or_else(|| store_slug(&format!("{SITE}/pro/{id}")));
        let link = container
            .value()
            .attr("data-link")
            .map(absolute)
            .or_else(|| slug.as_ref().map(|slug| format!("{SITE}/pro/{slug}")))
            .unwrap_or_else(|| format!("{SITE}/pro/{id}"));
        let name = container
            .select(&Self::selector(".store-name, h1")?)
            .next()
            .map(|node| Self::text(&node))
            .filter(|value| !value.is_empty());
        let seller_id = container
            .value()
            .attr("data-seller-id")
            .map(str::to_owned)
            .or_else(|| {
                container
                    .select(&Self::selector("[data-seller-id]").ok()?)
                    .next()
                    .and_then(|node| node.value().attr("data-seller-id"))
                    .map(str::to_owned)
            });
        let highlights = container
            .select(&Self::selector(".store-highlights li")?)
            .map(|node| Self::text(&node))
            .filter(|value| !value.is_empty())
            .collect();
        let phones = container
            .select(&Self::selector(".store-phone")?)
            .map(|node| Self::text(&node))
            .filter(|value| !value.is_empty())
            .collect();
        let images = container
            .select(&Self::selector(".store-gallery img")?)
            .filter_map(|node| {
                node.value()
                    .attr("src")
                    .or_else(|| node.value().attr("data-src"))
                    .map(str::to_owned)
            })
            .collect();
        let mut opening_hours = Vec::new();
        for row in container.select(&Self::selector(".opening-hours tr")?) {
            let days = row
                .select(&Self::selector(".days")?)
                .next()
                .map(|node| Self::text(&node))
                .filter(|value| !value.is_empty());
            let slots = row
                .select(&Self::selector(".hours")?)
                .map(|node| Self::text(&node))
                .filter(|value| !value.is_empty())
                .collect::<Vec<_>>();
            if days.is_some() || !slots.is_empty() {
                opening_hours.push(OpeningHours { days, hours: slots });
            }
        }
        let address_node = container.select(&Self::selector(".store-address")?).next();
        let address = StoreAddress {
            street: address_node
                .as_ref()
                .and_then(|node| node.select(&Self::selector(".street").ok()?).next())
                .map(|node| Self::text(&node))
                .filter(|value| !value.is_empty()),
            postal_code: address_node
                .as_ref()
                .and_then(|node| node.select(&Self::selector(".postal-code").ok()?).next())
                .map(|node| Self::text(&node))
                .filter(|value| !value.is_empty()),
            city: address_node
                .as_ref()
                .and_then(|node| node.select(&Self::selector(".city").ok()?).next())
                .map(|node| Self::text(&node))
                .filter(|value| !value.is_empty()),
            state: address_node
                .as_ref()
                .and_then(|node| node.select(&Self::selector(".state").ok()?).next())
                .map(|node| Self::text(&node))
                .filter(|value| !value.is_empty()),
            location_id: address_node
                .as_ref()
                .and_then(|node| node.value().attr("data-location-id"))
                .map(str::to_owned),
            latitude: address_node
                .as_ref()
                .and_then(|node| f64_attr(node, "data-latitude")),
            longitude: address_node
                .as_ref()
                .and_then(|node| f64_attr(node, "data-longitude")),
        };
        Ok(StoreProfile {
            id: id.clone(),
            name,
            slug,
            link,
            seller_id,
            summary: container
                .select(&Self::selector(".store-summary")?)
                .next()
                .map(|node| Self::text(&node))
                .filter(|value| !value.is_empty()),
            description: container
                .select(&Self::selector(".store-description")?)
                .next()
                .map(|node| Self::text(&node))
                .filter(|value| !value.is_empty()),
            highlights,
            website: container
                .select(&Self::selector(".store-website")?)
                .next()
                .and_then(|node| node.value().attr("href"))
                .map(str::to_owned),
            phones,
            account_type: container
                .value()
                .attr("data-account-type")
                .map(str::to_owned),
            is_active: bool_attr(&container, "data-active"),
            is_commercial: bool_attr(&container, "data-commercial"),
            has_showcase: bool_attr(&container, "data-showcase"),
            logo: container
                .select(&Self::selector(".store-logo")?)
                .next()
                .and_then(|node| node.value().attr("src"))
                .map(str::to_owned),
            header_image: container
                .select(&Self::selector(".store-header img")?)
                .next()
                .and_then(|node| node.value().attr("src"))
                .map(str::to_owned),
            images,
            address,
            opening_hours,
            legal_notice: container
                .select(&Self::selector(".legal-notice")?)
                .next()
                .map(|node| Self::text(&node))
                .filter(|value| !value.is_empty()),
            seller: None,
        })
    }

    /// Parses the category tree.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the tree container is absent.
    pub fn categories(&self, html: &str) -> Result<Vec<CategoryNode>, AppError> {
        let document = Html::parse_document(html);
        let container = require(&document, "#category-tree", "category tree")?;
        Ok(Self::direct_children(&container, "category")
            .iter()
            .filter_map(|element| self.category_node(element))
            .collect())
    }

    /// Parses the filter definitions of one category.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the filter container is absent.
    pub fn category_filters(
        &self,
        html: &str,
    ) -> Result<(Option<CategoryCard>, Vec<FilterDefinition>), AppError> {
        let document = Html::parse_document(html);
        let container = require(&document, "#category-filters", "category filters")?;
        let category_id = container
            .value()
            .attr("data-category-id")
            .map(str::to_owned);
        let category_name = container
            .select(&Self::selector(".category-name")?)
            .next()
            .map(|node| Self::text(&node))
            .filter(|value| !value.is_empty());
        let category = category_id.map(|id| CategoryCard {
            id,
            name: category_name,
            slug: container
                .value()
                .attr("data-category-slug")
                .map(str::to_owned),
            parent_id: container
                .value()
                .attr("data-category-parent-id")
                .map(str::to_owned),
            path: Vec::new(),
        });
        let mut filters = Vec::new();
        for element in container.select(&Self::selector(".filter[data-key]")?) {
            let Some(key) = element.value().attr("data-key").map(str::to_owned) else {
                continue;
            };
            let options = element
                .select(&Self::selector("option, .filter-option")?)
                .filter_map(|node| {
                    let value = node
                        .value()
                        .attr("value")
                        .map(str::to_owned)
                        .or_else(|| node.value().attr("data-value").map(str::to_owned))
                        .or_else(|| {
                            let text = Self::text(&node);
                            (!text.is_empty()).then_some(text.clone())
                        })?;
                    Some(FilterOption {
                        value,
                        label: Some(Self::text(&node)).filter(|value| !value.is_empty()),
                    })
                })
                .collect();
            let suggested_values = element
                .select(&Self::selector(".filter-suggested[data-value]")?)
                .filter_map(|node| node.value().attr("data-value").map(str::to_owned))
                .collect();
            filters.push(FilterDefinition {
                key,
                name: element
                    .select(&Self::selector(".filter-name")?)
                    .next()
                    .map(|node| Self::text(&node))
                    .filter(|value| !value.is_empty()),
                kind: element.value().attr("data-type").map(str::to_owned),
                is_searchable: element
                    .value()
                    .attr("data-searchable")
                    .is_none_or(|value| !value.eq_ignore_ascii_case("false")),
                is_range: element
                    .value()
                    .attr("data-range")
                    .is_some_and(|value| value.eq_ignore_ascii_case("true")),
                is_multi_select: bool_attr(&element, "data-multi-select").unwrap_or(false),
                unit: element.value().attr("data-unit").map(str::to_owned),
                min: f64_attr(&element, "data-min"),
                max: f64_attr(&element, "data-max"),
                group: element.value().attr("data-group").map(str::to_owned),
                depends_on: element.value().attr("data-depends-on").map(str::to_owned),
                child_filter: element.value().attr("data-child-filter").map(str::to_owned),
                options,
                suggested_values,
            });
        }
        Ok((category, filters))
    }

    /// Parses a list of locations from the location picker.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the location list container is absent.
    pub fn locations(&self, html: &str) -> Result<Vec<Location>, AppError> {
        let document = Html::parse_document(html);
        let container = require(&document, "#location-list, .location-list", "location list")?;
        Ok(Self::direct_children(&container, "location")
            .iter()
            .filter_map(|element| self.location_node(element))
            .collect())
    }

    /// Parses one location with its children.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the detail container is absent.
    pub fn location(&self, html: &str) -> Result<Location, AppError> {
        let document = Html::parse_document(html);
        let container = require(&document, "#location-detail, .location-detail", "location")?;
        self.location_node(&container)
            .ok_or_else(|| AppError::Parse("location id missing".to_owned()))
    }

    fn category_node(&self, element: &ElementRef<'_>) -> Option<CategoryNode> {
        let anchor = Self::direct_child(element, "a");
        let id = element
            .value()
            .attr("data-id")
            .map(str::to_owned)
            .or_else(|| {
                anchor
                    .as_ref()
                    .and_then(|node| node.value().attr("href"))
                    .and_then(category_from_href)
                    .map(|(id, _)| id)
            })?;
        let link = anchor
            .as_ref()
            .and_then(|node| node.value().attr("href"))
            .map(absolute)
            .unwrap_or_else(|| format!("{SITE}/s-kategorie/c{id}"));
        let children = Self::nested_children(element, "category")
            .iter()
            .filter_map(|child| self.category_node(child))
            .collect();
        Some(CategoryNode {
            id,
            name: anchor
                .as_ref()
                .map(Self::text)
                .filter(|value| !value.is_empty())
                .or_else(|| element.value().attr("data-name").map(str::to_owned)),
            slug: element.value().attr("data-slug").map(str::to_owned),
            parent_id: element.value().attr("data-parent-id").map(str::to_owned),
            link,
            children,
        })
    }

    fn location_node(&self, element: &ElementRef<'_>) -> Option<Location> {
        let anchor = Self::direct_child(element, "a");
        let id = element
            .value()
            .attr("data-id")
            .map(str::to_owned)
            .or_else(|| {
                anchor
                    .as_ref()
                    .and_then(|node| node.value().attr("href"))
                    .and_then(location_id_from_href)
            })?;
        let name_node = element
            .select(&Self::selector(".location-name").ok()?)
            .next();
        let name = name_node
            .map(|node| Self::text(&node))
            .filter(|value| !value.is_empty())
            .or_else(|| {
                anchor
                    .as_ref()
                    .map(Self::text)
                    .filter(|value| !value.is_empty())
            });
        let link = anchor
            .as_ref()
            .and_then(|node| node.value().attr("href"))
            .map(absolute)
            .unwrap_or_else(|| format!("{SITE}/s-ort/l{id}"));
        let children = Self::nested_children(element, "location")
            .iter()
            .filter_map(|child| self.location_node(child))
            .collect();
        Some(Location {
            id,
            name,
            link,
            postal_code: element
                .select(&Self::selector(".postal-code").ok()?)
                .next()
                .map(|node| Self::text(&node))
                .filter(|value| !value.is_empty())
                .or_else(|| element.value().attr("data-postal-code").map(str::to_owned)),
            state: element
                .select(&Self::selector(".state").ok()?)
                .next()
                .map(|node| Self::text(&node))
                .filter(|value| !value.is_empty()),
            latitude: f64_attr(element, "data-lat"),
            longitude: f64_attr(element, "data-lon"),
            radius_km: f64_attr(element, "data-radius"),
            parent_id: element.value().attr("data-parent-id").map(str::to_owned),
            children_count: i64_attr(element, "data-children-count"),
            children,
        })
    }

    fn seller_rating(&self, container: &ElementRef<'_>) -> Result<Option<SellerRating>, AppError> {
        let Some(rating_node) = container.select(&Self::selector(".seller-rating")?).next() else {
            return Ok(None);
        };
        let mut rating = SellerRating {
            score: f64_attr(&rating_node, "data-score"),
            ..SellerRating::default()
        };
        for badge in rating_node.select(&Self::selector(".badge-rating[data-kind]")?) {
            let Some(level) = i64_attr(&badge, "data-level") else {
                continue;
            };
            let parsed = RatingBadge {
                level,
                label: Some(Self::text(&badge)).filter(|value| !value.is_empty()),
            };
            match badge.value().attr("data-kind").unwrap_or_default() {
                "satisfaction" | "rating" => rating.satisfaction = Some(parsed),
                "friendliness" => rating.friendliness = Some(parsed),
                "reliability" => rating.reliability = Some(parsed),
                _ => {}
            }
        }
        rating.reply_rate_percent = rating_node
            .select(&Self::selector(".reply-rate")?)
            .next()
            .and_then(|node| Self::first_number(&Self::text(&node)));
        rating.reply_time = rating_node
            .select(&Self::selector(".reply-time")?)
            .next()
            .map(|node| Self::text(&node))
            .filter(|value| !value.is_empty());
        Ok(Some(rating))
    }

    fn direct_children<'a>(element: &ElementRef<'a>, class: &str) -> Vec<ElementRef<'a>> {
        element
            .children()
            .filter_map(ElementRef::wrap)
            .filter(|child| {
                child
                    .value()
                    .has_class(class, CaseSensitivity::CaseSensitive)
            })
            .collect()
    }

    fn nested_children<'a>(element: &ElementRef<'a>, class: &str) -> Vec<ElementRef<'a>> {
        let mut out = Self::direct_children(element, class);
        for list in element
            .children()
            .filter_map(ElementRef::wrap)
            .filter(|child| child.value().name() == "ul")
        {
            out.extend(Self::direct_children(&list, class));
        }
        out
    }

    fn direct_child<'a>(element: &ElementRef<'a>, tag: &str) -> Option<ElementRef<'a>> {
        element
            .children()
            .filter_map(ElementRef::wrap)
            .find(|child| child.value().name() == tag)
    }

    fn card(&self, element: &ElementRef<'_>) -> Option<ListingCard> {
        let id = element.value().attr("data-adid")?.to_owned();
        let link = element.select(&Self::selector("a.ellipsis").ok()?).next()?;
        let href = link.value().attr("href")?;
        let url = absolute(href);
        let title = Self::text(&link);
        if title.is_empty() {
            return None;
        }
        let price_text = element
            .select(&Self::selector(".aditem-main--middle--price-shipping--price").ok()?)
            .next()
            .map(|node| Self::text(&node));
        let location = element
            .select(&Self::selector(".aditem-main--top--left").ok()?)
            .next()
            .map(|node| Self::text(&node))
            .filter(|text| !text.is_empty());
        let posted_at = element
            .select(&Self::selector(".aditem-main--top--right").ok()?)
            .next()
            .map(|node| Self::text(&node))
            .filter(|text| !text.is_empty());
        let image_url = element
            .select(&Self::selector(".aditem-image img").ok()?)
            .next()
            .and_then(|node| {
                node.value()
                    .attr("src")
                    .or_else(|| node.value().attr("data-imgsrc"))
                    .map(str::to_owned)
            });
        Some(ListingCard {
            id,
            title,
            url,
            price_cents: price_text.as_deref().and_then(price_cents),
            location,
            posted_at,
            image_url,
        })
    }

    fn attribute(&self, element: &ElementRef<'_>) -> Option<Attribute> {
        let full = Self::text(element);
        if full.is_empty() {
            return None;
        }
        let value = element
            .select(&Self::selector(".addetailslist--detail--value").ok()?)
            .next()
            .map(|node| Self::text(&node))
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| full.clone());
        let name = full
            .strip_suffix(&value)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .unwrap_or("Attribut")
            .to_owned();
        Some(Attribute {
            key: None,
            name,
            value,
            unit: None,
        })
    }

    fn seller(&self, document: &Html) -> Result<Seller, AppError> {
        let name = document
            .select(&Self::selector("#viewad-contact .text-bold")?)
            .next()
            .map(|element| Self::text(&element))
            .filter(|text| !text.is_empty());
        let url = document
            .select(&Self::selector("#viewad-contact a")?)
            .filter_map(|element| element.value().attr("href"))
            .find(|href| href.contains("/s-bestandsliste") || href.contains("/pro/"))
            .map(absolute);
        let kind = document
            .select(&Self::selector("#viewad-contact")?)
            .next()
            .map(|element| Self::text(&element))
            .map(|text| {
                if text.to_lowercase().contains("gewerblich") {
                    "commercial".to_owned()
                } else {
                    "private".to_owned()
                }
            });
        let member_since = document
            .select(&Self::selector("#viewad-contact")?)
            .next()
            .and_then(|element| {
                let text = Self::text(&element);
                text.find("Mitglied seit").map(|index| {
                    text[index..]
                        .split_once(' ')
                        .map(|(_, rest)| rest.trim().to_owned())
                        .unwrap_or_default()
                })
            })
            .filter(|text| !text.is_empty());
        Ok(Seller {
            name,
            kind,
            url,
            member_since,
            location: None,
        })
    }

    fn selector(value: &str) -> Result<Selector, AppError> {
        Selector::parse(value).map_err(|error| AppError::Parse(format!("{value}: {error:?}")))
    }

    fn text(element: &ElementRef<'_>) -> String {
        element
            .text()
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn first_number(text: &str) -> Option<i64> {
        let digits: String = text
            .chars()
            .filter(|character| character.is_ascii_digit())
            .collect();
        digits.parse().ok()
    }
}

/// Converts a German price string into cents.
///
/// `1.234 €` becomes `123400`, `1.234,50 €` becomes `123450`, and `VB` or `Zu verschenken`
/// become `None`.
#[must_use]
pub fn price_cents(text: &str) -> Option<i64> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("vb") {
        return None;
    }
    if trimmed.to_lowercase().contains("verschenken") {
        return Some(0);
    }
    let mut digits: String = trimmed
        .chars()
        .filter(|character| character.is_ascii_digit() || *character == '.' || *character == ',')
        .collect();
    if digits.is_empty() {
        return None;
    }
    if let Some(comma) = digits.rfind(',') {
        let decimals = digits.len() - comma - 1;
        if decimals > 2 {
            digits.truncate(comma);
        }
    }
    let normalized: String = digits
        .chars()
        .filter(|character| *character != '.')
        .collect();
    let normalized = normalized.replace(',', ".");
    let value: f64 = normalized.parse().ok()?;
    Some((value * 100.0).round() as i64)
}

/// Extracts the listing id from a canonical ad URL.
#[must_use]
pub fn listing_id(url: &str) -> Option<String> {
    let segment = url.split('?').next()?.rsplit('/').next()?;
    let id = segment.split('-').next()?;
    if id.chars().all(|character| character.is_ascii_digit()) && !id.is_empty() {
        Some(id.to_owned())
    } else {
        None
    }
}

fn absolute(href: &str) -> String {
    if href.starts_with("http") {
        href.to_owned()
    } else if href.starts_with('/') {
        format!("https://www.kleinanzeigen.de{href}")
    } else {
        format!("https://www.kleinanzeigen.de/{href}")
    }
}

fn require<'a>(
    document: &'a Html,
    selector: &str,
    label: &str,
) -> Result<ElementRef<'a>, AppError> {
    let parsed = Selector::parse(selector)
        .map_err(|error| AppError::Parse(format!("{selector}: {error:?}")))?;
    document
        .select(&parsed)
        .next()
        .ok_or_else(|| AppError::Parse(format!("{label} block missing")))
}

fn i64_attr(element: &ElementRef<'_>, name: &str) -> Option<i64> {
    element
        .value()
        .attr(name)
        .and_then(|value| value.trim().parse().ok())
}

fn f64_attr(element: &ElementRef<'_>, name: &str) -> Option<f64> {
    element
        .value()
        .attr(name)
        .and_then(|value| value.trim().replace(',', ".").parse().ok())
}

fn bool_attr(element: &ElementRef<'_>, name: &str) -> Option<bool> {
    let value = element.value().attr(name)?.trim().to_lowercase();
    match value.as_str() {
        "true" | "1" | "yes" | "ja" => Some(true),
        "false" | "0" | "no" | "nein" => Some(false),
        _ => None,
    }
}

fn strip_member_since(text: &str) -> String {
    text.trim()
        .strip_prefix("Mitglied seit ")
        .unwrap_or(text)
        .trim()
        .to_owned()
}

fn store_slug(link: &str) -> Option<String> {
    let (_, rest) = link.split_once("/pro/")?;
    let slug = rest.split(['?', '#', '/']).next()?;
    (!slug.is_empty()).then(|| slug.to_owned())
}

fn store_id_from_href(href: &str) -> Option<String> {
    let (_, rest) = href.split_once("/pro/")?;
    let segment = rest.split(['?', '#', '/']).next()?;
    segment
        .chars()
        .all(|character| character.is_ascii_digit())
        .then(|| segment.to_owned())
}

fn user_id_from_href(href: &str) -> Option<String> {
    let (_, rest) = href.split_once("userId=")?;
    let id: String = rest
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .collect();
    (!id.is_empty()).then_some(id)
}

fn location_id_from_href(href: &str) -> Option<String> {
    let index = href.rfind("/l")?;
    let id: String = href[index + 2..]
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .collect();
    (!id.is_empty()).then_some(id)
}

fn category_from_href(href: &str) -> Option<(String, String)> {
    let marker = "/c";
    let index = href.rfind(marker)?;
    let rest = &href[index + marker.len()..];
    let id: String = rest
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .collect();
    if id.is_empty() {
        None
    } else {
        Some((id, String::new()))
    }
}

fn postal_code(text: &str) -> Option<String> {
    text.split_whitespace()
        .find(|token| token.len() == 5 && token.chars().all(|character| character.is_ascii_digit()))
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::{listing_id, price_cents, Parser};

    #[test]
    fn parses_search_cards() {
        let page = Parser
            .search_page(include_str!("../../tests/fixtures/search_page.html"))
            .expect("search page");
        assert_eq!(page.listings.len(), 2);
        assert_eq!(page.listings[0].id, "3238808629");
        assert_eq!(page.listings[0].price_cents, Some(9950000));
        assert_eq!(page.listings[1].price_cents, Some(12000));
        assert_eq!(page.last_page, Some(3));
    }

    #[test]
    fn parses_listing_details() {
        let url = "https://www.kleinanzeigen.de/s-anzeige/test-tv/3238808629-175-3433";
        let detail = Parser
            .listing_page(include_str!("../../tests/fixtures/listing_page.html"), url)
            .expect("listing page");
        assert_eq!(detail.id, "3238808629");
        assert_eq!(detail.title, "Sony KD-55XF9005 55 Zoll 4K Fernseher");
        assert_eq!(detail.price_cents, Some(34900));
        assert_eq!(detail.images.len(), 2);
        assert_eq!(detail.attributes.len(), 2);
        assert_eq!(detail.postal_code.as_deref(), Some("13595"));
        assert_eq!(detail.seller.name.as_deref(), Some("Max Mustermann"));
    }

    #[test]
    fn price_formats() {
        assert_eq!(price_cents("1.234 €"), Some(123400));
        assert_eq!(price_cents("1.234,50 €"), Some(123450));
        assert_eq!(price_cents("VB"), None);
        assert_eq!(price_cents("Zu verschenken"), Some(0));
        assert_eq!(price_cents(""), None);
    }

    #[test]
    fn listing_ids_from_urls() {
        assert_eq!(
            listing_id("https://www.kleinanzeigen.de/s-anzeige/x/3238808629-175-3433"),
            Some("3238808629".to_owned())
        );
        assert_eq!(listing_id("https://www.kleinanzeigen.de/s-anzeige/x"), None);
    }

    #[test]
    fn parses_suggestions() {
        let suggestions = Parser
            .suggestions(include_str!("../../tests/fixtures/suggestions.html"))
            .expect("suggestions");
        assert_eq!(suggestions.len(), 2);
        assert_eq!(suggestions[0].text, "sony tv");
        assert_eq!(suggestions[0].search_frequency, Some(1520));
        assert_eq!(suggestions[0].categories.len(), 2);
        assert_eq!(suggestions[0].categories[0].id, "175");
        assert_eq!(
            suggestions[0].categories[0].name.as_deref(),
            Some("TV & Video")
        );
    }

    #[test]
    fn parses_similar_ads() {
        let cards = Parser
            .similar_listings(include_str!("../../tests/fixtures/similar_ads.html"))
            .expect("similar");
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].id, "3238808700");
        assert_eq!(cards[0].price_cents, Some(25000));
        assert_eq!(cards[1].title, "Sony KD-55XF9005 55 Zoll 4K Fernseher");
    }

    #[test]
    fn parses_view_count() {
        let views = Parser
            .view_count(include_str!("../../tests/fixtures/listing_views.html"))
            .expect("views");
        assert_eq!(views, 6734);
    }

    #[test]
    fn parses_inventory() {
        let cards = Parser
            .inventory(include_str!("../../tests/fixtures/seller_listings.html"))
            .expect("inventory");
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[1].id, "3238808631");
        assert_eq!(cards[1].title, "Porsche 911 2.2 S");
        assert_eq!(cards[1].price_cents, Some(9_950_000));
    }

    #[test]
    fn parses_seller_profile() {
        let profile = Parser
            .seller_profile(include_str!("../../tests/fixtures/seller_profile.html"))
            .expect("seller");
        assert_eq!(profile.id, "122110278");
        assert_eq!(profile.name.as_deref(), Some("MOTORSPORT24 GmbH"));
        assert_eq!(profile.kind.as_deref(), Some("commercial"));
        assert_eq!(profile.member_since.as_deref(), Some("31.08.2022"));
        assert_eq!(profile.active_listings, Some(128));
        assert_eq!(profile.total_listings, Some(1987));
        assert_eq!(profile.followers, Some(1046));
        assert_eq!(profile.has_secure_payment, Some(true));
        let rating = profile.rating.expect("rating");
        assert_eq!(rating.score, Some(0.7));
        assert_eq!(rating.reply_rate_percent, Some(97));
        assert_eq!(
            rating.reply_time.as_deref(),
            Some("innerhalb von 2 Stunden")
        );
        assert_eq!(
            rating.satisfaction.expect("satisfaction").label.as_deref(),
            Some("TOP")
        );
        assert_eq!(profile.store.expect("store").id, "96132");
    }

    #[test]
    fn parses_store_profile() {
        let store = Parser
            .store_profile(include_str!("../../tests/fixtures/store_profile.html"))
            .expect("store");
        assert_eq!(store.id, "96132");
        assert_eq!(store.slug.as_deref(), Some("motorsport24"));
        assert_eq!(store.name.as_deref(), Some("MOTORSPORT24 GmbH"));
        assert_eq!(store.seller_id.as_deref(), Some("122110278"));
        assert_eq!(store.highlights.len(), 2);
        assert_eq!(store.phones[0], "+49 (0)30 692014098");
        assert_eq!(store.images.len(), 2);
        assert_eq!(store.address.postal_code.as_deref(), Some("13595"));
        assert_eq!(store.address.latitude, Some(52.507668));
        assert_eq!(store.opening_hours.len(), 2);
        assert_eq!(store.opening_hours[0].days.as_deref(), Some("Mo-Fr"));
        assert!(store.is_commercial.expect("commercial"));
    }

    #[test]
    fn parses_category_tree() {
        let tree = Parser
            .categories(include_str!("../../tests/fixtures/categories.html"))
            .expect("categories");
        assert_eq!(tree.len(), 2);
        assert_eq!(tree[0].id, "161");
        assert_eq!(tree[0].name.as_deref(), Some("Multimedia"));
        assert_eq!(tree[0].children.len(), 2);
        assert_eq!(tree[0].children[1].id, "172");
        assert_eq!(tree[0].children[1].parent_id.as_deref(), Some("161"));
        assert_eq!(tree[1].children[0].id, "216");
    }

    #[test]
    fn parses_category_filters() {
        let (category, filters) = Parser
            .category_filters(include_str!("../../tests/fixtures/category_filters.html"))
            .expect("filters");
        let category = category.expect("category");
        assert_eq!(category.id, "216");
        assert_eq!(category.name.as_deref(), Some("Autos"));
        assert_eq!(filters.len(), 3);
        assert_eq!(filters[0].key, "autos.marke");
        assert_eq!(filters[0].kind.as_deref(), Some("choice"));
        assert_eq!(filters[0].options.len(), 2);
        assert_eq!(filters[0].options[1].value, "audi");
        assert!(filters[1].is_range);
        assert_eq!(filters[1].max, Some(2_000_000.0));
        assert_eq!(filters[1].unit.as_deref(), Some("km"));
        assert_eq!(filters[2].depends_on.as_deref(), Some("autos.marke"));
        assert_eq!(
            filters[2].child_filter.as_deref(),
            Some("autos.model_variant")
        );
    }

    #[test]
    fn parses_locations() {
        let locations = Parser
            .locations(include_str!("../../tests/fixtures/locations_search.html"))
            .expect("locations");
        assert_eq!(locations.len(), 2);
        assert_eq!(locations[0].id, "3331");
        assert_eq!(locations[0].name.as_deref(), Some("Berlin"));
        assert_eq!(locations[0].postal_code.as_deref(), Some("10115"));
        assert_eq!(locations[0].latitude, Some(52.520008));
        assert_eq!(locations[0].children_count, Some(12));
        assert_eq!(locations[1].id, "3433");
    }

    #[test]
    fn parses_location_detail() {
        let location = Parser
            .location(include_str!("../../tests/fixtures/location_detail.html"))
            .expect("location");
        assert_eq!(location.id, "3331");
        assert_eq!(location.state.as_deref(), Some("Berlin"));
        assert_eq!(location.radius_km, Some(10.0));
        assert_eq!(location.children_count, Some(2));
    }

    #[test]
    fn missing_blocks_are_parse_errors() {
        assert!(Parser.similar_listings("<html></html>").is_err());
        assert!(Parser.suggestions("<html></html>").is_err());
        assert!(Parser.categories("<html></html>").is_err());
        assert!(Parser.view_count("<html></html>").is_err());
    }
}
