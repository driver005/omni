# External source samples

Captured on 2026-12-14 from the German host through the project's Chrome 149 `wreq` client (or
curl with browser headers where noted). Used by the parser tests in `src/sources/`.

| Fixture | Source | Covers |
|---|---|---|
| `amazon_search.html` | `https://www.amazon.de/s?k=sony+wh-1000xm4&language=de_DE`, two organic result cards kept | `div[data-component-type="s-search-result"][data-asin]`, `h2 span` title, `.a-price .a-offscreen`, `img.s-image` |
| `ebay_search.html` | `https://www.ebay.de/sch/i.html?_nkw=sony+wh-1000xm4`, three real item cards kept | `li.s-card[data-listingid]`, `.s-card__title`, `.s-card__price`, `.s-card__image`, `.s-card__subtitle` |
| `shopify_products.json` | `https://www.ugmonk.com/products.json?limit=5`, two products kept with first paragraph of `body_html` | Shopify `/products.json` fields: id, handle, vendor, product_type, variants[].price/available, images[], published_at |
| `amazon_search_edges.html` | hand-built, modeled on Amazon.de result cards | sponsored duplicate + standalone sponsored card, missing price / strikethrough-only, alternate title/price selectors, `data-src`, price range, rating/review/brand |
| `amazon_bot_check.html` | hand-built, modeled on Amazon's interstitial | `bm-verify` / `validateCaptcha` detection |
| `ebay_search_legacy.html` | hand-built, modeled on eBay's legacy search markup | `li.s-item`, `data-itemid`, `.s-item__title`, `.s-item__price`, `.s-item__image-img`, `.SECONDARY_INFO` condition |
| `ebay_browse_search.json` | hand-built, modeled on Browse API response | `itemSummaries`: legacyItemId, price value/currency, condition, location, seller, categoryPath, buyingOptions, shippingOptions |
| `shopify_rich.json` | hand-built, modeled on `/products.json` | compare_at_price, options, tags array, sku/barcode, numeric price, multiple variants/images |
| `shopify_empty.json` | hand-built | `{"products":[]}` end-of-catalog signal |
| `shopify_cap_error.json` | hand-built | `{"errors":"Page * Limit exceeds the 25000 limit."}` |
| `shopify_html_response.json` | hand-built | HTML bot wall served instead of JSON |
| `shopify_non_shopify.json` | hand-built | JSON without a `products` array |

Notes:
- Amazon answers with a bot check on some requests; the fixture is from a normal search response.
- eBay's HTML endpoint returns 403 unless the request carries `sec-ch-ua*` headers and a Chrome
  user agent; the fixture was fetched with curl using those browser headers, and the connector now
  sends the same set via `browser_headers()` (live crawl of 60 listings succeeded).
- `products.json` on several Shopify stores is behind Cloudflare for plain curl; the `wreq`
  fingerprint fetched ugmonk and 100percentpure.
