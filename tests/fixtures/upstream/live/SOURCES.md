# Live upstream samples

Captured from the Kleinanzeigen app API and Algolia on **2026-12-14** (German IP, app
credentials, `okhttp/4.10.0`). Every call was made once, three seconds apart, with `size=50`;
nothing here is re-fetched by the test suite.

Each file is trimmed to the fields `src/upstream/normalize.rs` reads — whole arrays were cut to a
few entries and long descriptions/imprints shortened — but the outer JAXB wrapper (`{…}ad`,
`{…}ads`) and every nested wrapper object are kept verbatim, so `normalize::unwrap` sees the same
shape the API sends. Values were verified against `kleinanzeigen/parsers.py`: normalising a
fixture with both implementations gives identical output.

| Fixture | Endpoint | Query / category | Covers |
| --- | --- | --- | --- |
| `listing_price_reduction.json` | `api/ads/3590657698.json` | detail of a C-Max search hit | `price-reduction.starting-price-in-euro`, BOOLEAN + DATE + LONG attributes, `bump_up` promotion |
| `listing_shipping.json` | `api/ads.json` | `q=fahrrad&size=50&page=0`, row `3599146984` | `shipping-options` (`DHL_001`, `HERMES_001`) -> carriers, `buy_now` label, PLEASE_CONTACT price |
| `listing_attributes.json` | `api/ads/3384937847.json` | detail of an Immobilien hit (category 196) | DECIMAL/LONG/BOOLEAN attributes, ENUM label vs token, store ref without slug |
| `listing_documents.json` | `api/ads/3329395074.json` | detail of a Häuser-zum-Kauf hit (category 208) | `documents` -> `[{title, link}]` |
| `listing_media_constructed.json` | `api/ads/3599147690.json` **+ hand-added `medias` block** | detail of a BMW X3 hit (category 216) | `medias` -> `virtual_tours` |
| `store_website.json` | `api/stores/139173.json` | store id from a `store-id` of the Haustiere search | `externalUrl` -> `website`, phones, address split |
| `store_hours.json` | `api/stores/202135.json` | store id 202135 | two `openingHours` rows -> two entries |
| `locations_postal.json` | `api/locations.json` | `q=83707&depth=0` | `id-name` that is a postal code -> `postal_code` |
| `suggestions_live.json` | `POST autocomplete.kleinanzeigen.de/1/indexes/ebayk_prod_suggest/query` | `query=fahrrad&hitsPerPage=5` | real Algolia hit shape (`completion`, `frequency`, `categories[].localizedNames.de_DE`, category `0` skipped) |
| `search_immobilien.json` | `api/ads.json` | `categoryId=195&size=50&page=0` | category cards (203, 208, …) + realistic rows |
| `search_jobs.json` | `api/ads.json` | `categoryId=102&size=50&page=0` | category cards (102, 111, 118) |
| `categories_full.json` | `api/categories.json` | full tree, trimmed to the Immobilien and Jobs branches | `flatten_categories` paths for 195/203/208/102 |

## Not found live

- **`medias` (virtual tours).** 36 ad details (Autos, Immobilien incl. TOPAD, Jobs, Musik, plus
  20 fresh Immobilien details from 195/208) and ~650 search rows never carried a `media` entry;
  `medias.media` was `[]` in every answer. The searches `q=video`, `q=360`, `q=Rundgang`,
  `categoryId=195/216/102/73/80/130/153/161/185/268/271` were tried, and `medias` is also stripped
  from search rows even when the detail has content (as with `documents`).
  `listing_media_constructed.json` therefore keeps a real ad and adds the `medias` block in the
  schema shape `parsers.py` reads, so the branch is covered; the file name, this note and the test
  comment all mark it as constructed. It pins the mapping, not the token values the API uses.
- **Multi-valued attributes.** No ad in the sample (~650 search rows, 16 details) had an attribute
  with more than one `value` entry, although several filter keys are `search-multi-select`. The
  multi-value path is covered by a unit test in `normalize.rs` with a schema-shaped attribute.
- **`phoneNumber2`.** Six stores were sampled (`139173`, `202135`, `73185`, `9043`, `25544`, `4747`);
  none carried `phoneNumber2`. The two-number shape is pinned by the schema-shaped
  `store_keeps_both_phone_numbers_in_order` test; `store_website.json` / `store_hours.json` cover
  `website` and multiple opening hours instead.
