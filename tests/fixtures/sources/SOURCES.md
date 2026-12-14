# External source samples

Captured on 2026-12-14 from the German host through the project's Chrome 149 `wreq` client (or
curl with browser headers where noted). Used by the parser tests in `src/sources/`.

| Fixture | Source | Covers |
|---|---|---|
| `amazon_search.html` | `https://www.amazon.de/s?k=sony+wh-1000xm4&language=de_DE`, two organic result cards kept | `div[data-component-type="s-search-result"][data-asin]`, `h2 span` title, `.a-price .a-offscreen`, `img.s-image` |
| `ebay_search.html` | `https://www.ebay.de/sch/i.html?_nkw=sony+wh-1000xm4`, three real item cards kept | `li.s-card[data-listingid]`, `.s-card__title`, `.s-card__price`, `.s-card__image`, `.s-card__subtitle` |
| `shopify_products.json` | `https://www.ugmonk.com/products.json?limit=5`, two products kept with first paragraph of `body_html` | Shopify `/products.json` fields: id, handle, vendor, product_type, variants[].price/available, images[], published_at |

Notes:
- Amazon answers with a bot check on some requests; the fixture is from a normal search response.
- eBay's HTML endpoint returned 403 to the plain `wreq` request from this host, so the fixture was
  fetched with curl using the same browser headers; the parser targets the current `s-card` markup.
- `products.json` on several Shopify stores is behind Cloudflare for plain curl; the `wreq`
  fingerprint fetched ugmonk and 100percentpure.
