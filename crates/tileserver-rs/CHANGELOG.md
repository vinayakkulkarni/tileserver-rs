# Changelog

## [2.43.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.43.0...v2.43.1) (2026-12-23)


### Bug Fixes

* **deps:** update every dependency to its latest release ([#1783](https://github.com/vinayakkulkarni/tileserver-rs/issues/1783)) ([bc90aba](https://github.com/vinayakkulkarni/tileserver-rs/commit/bc90aba8d5f8e3fbf11c84036d435c1e1bcee69e))
* **postgres:** connect over TLS and honour sslmode and the ssl_* settings ([#1798](https://github.com/vinayakkulkarni/tileserver-rs/issues/1798)) ([6bae8ca](https://github.com/vinayakkulkarni/tileserver-rs/commit/6bae8ca1803ce036c4371a0b219ac39fcfd847d7)), refs [#1797](https://github.com/vinayakkulkarni/tileserver-rs/issues/1797)

## [2.43.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.42.0...v2.43.0) (2026-12-08)


### Features

* **mcp:** add seven read-only tools for schema, features and tile inspection ([a647b96](https://github.com/vinayakkulkarni/tileserver-rs/commit/a647b968811da0fe7170968a3c0a8b4deed72ae9))
* **mcp:** search a dynamic STAC source live and report its settings ([a647b96](https://github.com/vinayakkulkarni/tileserver-rs/commit/a647b968811da0fe7170968a3c0a8b4deed72ae9))


### Bug Fixes

* **config:** reject max_total_items = 0 ([a647b96](https://github.com/vinayakkulkarni/tileserver-rs/commit/a647b968811da0fe7170968a3c0a8b4deed72ae9))
* **stac:** keep earlier pages when a later page is not an item collection ([a647b96](https://github.com/vinayakkulkarni/tileserver-rs/commit/a647b968811da0fe7170968a3c0a8b4deed72ae9))


### Code Refactoring

* remove dead code, unused dependencies and duplicate helpers ([a647b96](https://github.com/vinayakkulkarni/tileserver-rs/commit/a647b968811da0fe7170968a3c0a8b4deed72ae9))
* split the functions over the CRAP threshold ([a647b96](https://github.com/vinayakkulkarni/tileserver-rs/commit/a647b968811da0fe7170968a3c0a8b4deed72ae9))

## [2.42.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.41.5...v2.42.0) (2026-12-07)


### Features

* **mosaic:** add `mosaic_seam_fill` to close sub-pixel seams between rotated-grid neighbours ([#1731](https://github.com/vinayakkulkarni/tileserver-rs/issues/1731)) ([0fead37](https://github.com/vinayakkulkarni/tileserver-rs/commit/0fead37e98e6a88a40b55a1badca00caf54240a9))
* **stac:** add `search_bbox_pad` to recover under-reported footprints ([#1739](https://github.com/vinayakkulkarni/tileserver-rs/issues/1739)) ([ceb7b95](https://github.com/vinayakkulkarni/tileserver-rs/commit/ceb7b95e7731869839e66eda9b3f00148caf3372))
* **stac:** cap per-tile mosaic fan-out with `mosaic_max_assets` ([#1737](https://github.com/vinayakkulkarni/tileserver-rs/issues/1737)) ([0925055](https://github.com/vinayakkulkarni/tileserver-rs/commit/092505558f158203943f5fc05fb23bace129886e))
* **stac:** coalesce identical bbox searches across a viewport ([#1735](https://github.com/vinayakkulkarni/tileserver-rs/issues/1735)) ([f55607e](https://github.com/vinayakkulkarni/tileserver-rs/commit/f55607ef1edfa2cd6f55e0c10ff3f2b51cb4ecb4))
* **stac:** pin a source to one instant with `datetime` ([#1736](https://github.com/vinayakkulkarni/tileserver-rs/issues/1736)) ([5281c2f](https://github.com/vinayakkulkarni/tileserver-rs/commit/5281c2f0dfa70cc3ed8431e3f5c84971e0224f79))


### Bug Fixes

* **manager:** route raster tiles through the global tile cache ([#1732](https://github.com/vinayakkulkarni/tileserver-rs/issues/1732)) ([567e14d](https://github.com/vinayakkulkarni/tileserver-rs/commit/567e14d8d8383e78c3319381618e22885d4e7e36))
* **stac:** canonicalize S3 asset hrefs, enforce the zoom window on the dynamic path ([#1738](https://github.com/vinayakkulkarni/tileserver-rs/issues/1738)) ([3207890](https://github.com/vinayakkulkarni/tileserver-rs/commit/32078902f0130879105fc34d893e8341a20211dc))
* **stac:** paginate dynamic bbox-search across `links[rel=next]` ([#1733](https://github.com/vinayakkulkarni/tileserver-rs/issues/1733)) ([81441c6](https://github.com/vinayakkulkarni/tileserver-rs/commit/81441c6a43ffd27d5340caf3d4604c5f7c2556c1))
* **stac:** retry transient search failures; never cache blank tiles ([#1734](https://github.com/vinayakkulkarni/tileserver-rs/issues/1734)) ([f427e64](https://github.com/vinayakkulkarni/tileserver-rs/commit/f427e647abb0152233d5de814f79ae7000ed8aca))


### Documentation

* **stac:** describe the mosaic keys and the shared-search rules ([#1772](https://github.com/vinayakkulkarni/tileserver-rs/issues/1772)) ([183a6d6](https://github.com/vinayakkulkarni/tileserver-rs/commit/183a6d6ec293df8e65a5d436b10a9a37d2cb50a2))

## [2.41.5](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.41.4...v2.41.5) (2026-11-26)


### Bug Fixes

* **security:** escape inspector popup data and make uploads opt-in ([#1722](https://github.com/vinayakkulkarni/tileserver-rs/issues/1722)) ([d703a76](https://github.com/vinayakkulkarni/tileserver-rs/commit/d703a760f444378b83d304f1a2d70449996e5636))

## [2.41.4](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.41.3...v2.41.4) (2026-11-18)


### Bug Fixes

* **client:** open the style viewer at the URL hash or the style camera ([#1684](https://github.com/vinayakkulkarni/tileserver-rs/issues/1684)) ([3410892](https://github.com/vinayakkulkarni/tileserver-rs/commit/3410892c59f9ad3c129735ee235b9b24ce6e695a))


### Documentation

* relaunch README and marketing with the one-binary pitch and demo video ([#1682](https://github.com/vinayakkulkarni/tileserver-rs/issues/1682)) ([580b892](https://github.com/vinayakkulkarni/tileserver-rs/commit/580b892cc20e35a24dd3ecfbef107a88f3ef4b5e))

## [2.41.3](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.41.2...v2.41.3) (2026-11-08)


### Bug Fixes

* security audit fixes (10 confirmed findings, 6 hardening leads) ([#1657](https://github.com/vinayakkulkarni/tileserver-rs/issues/1657)) ([0afbc6d](https://github.com/vinayakkulkarni/tileserver-rs/commit/0afbc6d11db76bee6fa1c3d4b1e37fbce7ba7bbe))


### Code Refactoring

* bring the last two CRAP offenders under the threshold ([#1654](https://github.com/vinayakkulkarni/tileserver-rs/issues/1654)) ([d662ebd](https://github.com/vinayakkulkarni/tileserver-rs/commit/d662ebd446b251783b4c9530021c86f63b662cb1))

## [2.41.2](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.41.1...v2.41.2) (2026-11-08)


### Bug Fixes

* **deps:** bump @geoql/v-maplibre from 3.0.1 to 3.1.0 ([#1644](https://github.com/vinayakkulkarni/tileserver-rs/issues/1644)) ([249a9ec](https://github.com/vinayakkulkarni/tileserver-rs/commit/249a9ec9a74eeb9fc9a7ab0abcd6b5c9e64e85b3))
* **deps:** bump @lucide/vue from 1.61.0 to 1.66.0 ([#1643](https://github.com/vinayakkulkarni/tileserver-rs/issues/1643)) ([310b549](https://github.com/vinayakkulkarni/tileserver-rs/commit/310b5498e3c9d107fa36bef08738f7c47d6372be))
* **deps:** bump @mlc-ai/web-llm from 0.2.86 to 0.2.87 ([#1641](https://github.com/vinayakkulkarni/tileserver-rs/issues/1641)) ([54ef454](https://github.com/vinayakkulkarni/tileserver-rs/commit/54ef45483c5f458e3c643cb61747fb70368777e2))
* **deps:** bump @tanstack/vue-query from 5.105.0 to 5.105.3 ([#1648](https://github.com/vinayakkulkarni/tileserver-rs/issues/1648)) ([fd760d0](https://github.com/vinayakkulkarni/tileserver-rs/commit/fd760d027cfec63ddc4a9d4e59091ab33f1ec9c3))
* **deps:** bump cc from 1.10.0 to 1.11.0 ([#1651](https://github.com/vinayakkulkarni/tileserver-rs/issues/1651)) ([6802b80](https://github.com/vinayakkulkarni/tileserver-rs/commit/6802b80e29f8cfde405ae9ebd4126c53e3ab9dfb))
* **deps:** bump eslint from 10.13.0 to 10.14.0 ([#1640](https://github.com/vinayakkulkarni/tileserver-rs/issues/1640)) ([663ca46](https://github.com/vinayakkulkarni/tileserver-rs/commit/663ca4636227313acc8ed764247da41aae1d1403))
* **deps:** bump maplibre-gl-inspect from 0.0.10 to 0.0.12 ([#1649](https://github.com/vinayakkulkarni/tileserver-rs/issues/1649)) ([4bb7f02](https://github.com/vinayakkulkarni/tileserver-rs/commit/4bb7f025de5a11f63dfba7c46bc41c0bba91ca32))
* **deps:** bump motion-v from 2.8.0 to 2.9.0 ([#1634](https://github.com/vinayakkulkarni/tileserver-rs/issues/1634)) ([f0e6c54](https://github.com/vinayakkulkarni/tileserver-rs/commit/f0e6c54193e33df62987b85b6ee277455dd76d74))
* **deps:** bump node-forge from 1.4.0 to 1.4.2 ([#1642](https://github.com/vinayakkulkarni/tileserver-rs/issues/1642)) ([2bdab16](https://github.com/vinayakkulkarni/tileserver-rs/commit/2bdab169f6ff05ebc36f42b70cf09c386b0291c5))
* **deps:** bump oxfmt from 0.74.0 to 0.75.0 ([#1635](https://github.com/vinayakkulkarni/tileserver-rs/issues/1635)) ([bb82b3c](https://github.com/vinayakkulkarni/tileserver-rs/commit/bb82b3cbb82abf80ed34febbceac99edac6ecc15))
* **deps:** bump parquet from 60.0.0 to 60.1.0 in the arrow group ([#1637](https://github.com/vinayakkulkarni/tileserver-rs/issues/1637)) ([f8f5b7b](https://github.com/vinayakkulkarni/tileserver-rs/commit/f8f5b7bdee6ef4159169e43bc139e04f06ac3fea))
* **deps:** bump rusqlite from 0.41.0 to 0.41.1 ([#1638](https://github.com/vinayakkulkarni/tileserver-rs/issues/1638)) ([6bdcc26](https://github.com/vinayakkulkarni/tileserver-rs/commit/6bdcc2655cbf7508db3af0ce960a3acf8711549f))
* **deps:** bump ureq from 3.5.0 to 3.5.1 ([#1650](https://github.com/vinayakkulkarni/tileserver-rs/issues/1650)) ([22ae96d](https://github.com/vinayakkulkarni/tileserver-rs/commit/22ae96dcac74ca0bf257cd65dfe5cb56b3aea318))
* **deps:** upgrade dependencies, block SQL functions in CQL2 filters, cut CRAP offenders 43 to 2 ([#1652](https://github.com/vinayakkulkarni/tileserver-rs/issues/1652)) ([55cdd09](https://github.com/vinayakkulkarni/tileserver-rs/commit/55cdd097e89885ecde16be19b470ed3adf3b6c94))


### Miscellaneous

* install rust-skills with the skills cli ([#1645](https://github.com/vinayakkulkarni/tileserver-rs/issues/1645)) ([b5c8e33](https://github.com/vinayakkulkarni/tileserver-rs/commit/b5c8e33d25c7f7d5fc93fcbabc1378e42d7bf741))

## [2.41.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.41.0...v2.41.1) (2026-11-02)


### Bug Fixes

* apply the rust-skills audit findings ([#1632](https://github.com/vinayakkulkarni/tileserver-rs/issues/1632)) ([3aad9a7](https://github.com/vinayakkulkarni/tileserver-rs/commit/3aad9a7508bde1155f75f862c13be0ac4d9cf33e))
* **dataset_cache:** wake parked renders when reclaim closes idle handles ([#1631](https://github.com/vinayakkulkarni/tileserver-rs/issues/1631)) ([9ecc767](https://github.com/vinayakkulkarni/tileserver-rs/commit/9ecc767df4b274ddc015e748c7f424d17d0703ae))
* **pmtiles:** take u64 offsets in custom backends for pmtiles 0.26 ([#1628](https://github.com/vinayakkulkarni/tileserver-rs/issues/1628)) ([d499260](https://github.com/vinayakkulkarni/tileserver-rs/commit/d499260f2e144f97cabc7cdc24f4bae1518806b3))

## [2.41.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.40.0...v2.41.0) (2026-11-02)


### Features

* **cli:** add an inspect subcommand for PMTiles and MBTiles archives ([#1615](https://github.com/vinayakkulkarni/tileserver-rs/issues/1615)) ([6e58043](https://github.com/vinayakkulkarni/tileserver-rs/commit/6e58043e8602fb7efac60820b9ddde2e816aa5fc))
* **live:** push source reloads to clients over WebSocket ([#1617](https://github.com/vinayakkulkarni/tileserver-rs/issues/1617)) ([18aca7c](https://github.com/vinayakkulkarni/tileserver-rs/commit/18aca7c807eb0f5afa5509f26a130d87fde604d8))
* **metrics:** analytics dashboard with request statistics ([#1616](https://github.com/vinayakkulkarni/tileserver-rs/issues/1616)) ([9769292](https://github.com/vinayakkulkarni/tileserver-rs/commit/9769292af7fd7f31d1e81f746860f87101122a19))


### Bug Fixes

* **deps:** bump @nuxtjs/color-mode from 4.0.1 to 4.1.0 ([#1619](https://github.com/vinayakkulkarni/tileserver-rs/issues/1619)) ([3563346](https://github.com/vinayakkulkarni/tileserver-rs/commit/3563346bf7abc57a36774809d09bd7ec5e15747a))
* **deps:** bump @tanstack/ai from 1.0.0 to 1.0.1 ([#1622](https://github.com/vinayakkulkarni/tileserver-rs/issues/1622)) ([7bd6887](https://github.com/vinayakkulkarni/tileserver-rs/commit/7bd68870b89770d0ba48695e2e415d57b45b006e))
* **deps:** bump duckdb from 1.20000.0 to 1.20000.1 ([#1623](https://github.com/vinayakkulkarni/tileserver-rs/issues/1623)) ([743ecae](https://github.com/vinayakkulkarni/tileserver-rs/commit/743ecae805aa8dd6b75cbfa0985b3e4fa41d00e3))
* **deps:** bump mlt-core from 0.22.0 to 0.22.1 ([#1624](https://github.com/vinayakkulkarni/tileserver-rs/issues/1624)) ([2021ff5](https://github.com/vinayakkulkarni/tileserver-rs/commit/2021ff5461b7d1991f3e77ce5906be4a86ba0679))
* **deps:** bump nuxt from 4.6.2 to 4.6.3 ([#1620](https://github.com/vinayakkulkarni/tileserver-rs/issues/1620)) ([6aaab25](https://github.com/vinayakkulkarni/tileserver-rs/commit/6aaab25c0d6fd406b91296422d62867b2d10a36f))
* **deps:** bump pageant from 0.2.4 to 0.2.5 ([#1613](https://github.com/vinayakkulkarni/tileserver-rs/issues/1613)) ([e8c7419](https://github.com/vinayakkulkarni/tileserver-rs/commit/e8c74193a9ec8589d5c81d8ea295f62d6b268785))
* **deps:** bump pmtiles from 0.25.0 to 0.26.0 ([#1626](https://github.com/vinayakkulkarni/tileserver-rs/issues/1626)) ([040561b](https://github.com/vinayakkulkarni/tileserver-rs/commit/040561b499b6862b6f3de3eabcfc88b0f3cb6d20))
* **deps:** bump scalar_api_reference from 0.2.17 to 0.2.19 ([#1625](https://github.com/vinayakkulkarni/tileserver-rs/issues/1625)) ([19bfe51](https://github.com/vinayakkulkarni/tileserver-rs/commit/19bfe5186dff12412e506fc595e8de1d01d6933a))
* **deps:** bump the arrow group with 3 updates ([#1621](https://github.com/vinayakkulkarni/tileserver-rs/issues/1621)) ([8309cff](https://github.com/vinayakkulkarni/tileserver-rs/commit/8309cff840a372b08e453961fd90fbb33ffa063c))
* **deps:** bump wrangler from 4.153.0 to 4.156.0 ([#1618](https://github.com/vinayakkulkarni/tileserver-rs/issues/1618)) ([44de75c](https://github.com/vinayakkulkarni/tileserver-rs/commit/44de75c115ab9fc60e00364c016277958954a660))


### Documentation

* document live updates, stats and inspect for 2.41.0 ([#1627](https://github.com/vinayakkulkarni/tileserver-rs/issues/1627)) ([2697a83](https://github.com/vinayakkulkarni/tileserver-rs/commit/2697a83b0c345c98fa825a60ce61b08f67dee760))

## [2.40.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.39.0...v2.40.0) (2026-10-31)


### Features

* **analytics:** send events to Plausible, OpenPanel and GA4 ([#1593](https://github.com/vinayakkulkarni/tileserver-rs/issues/1593)) ([43d62f5](https://github.com/vinayakkulkarni/tileserver-rs/commit/43d62f5f5093e4fb4c7eccf4e862ec86070bb29b))


### Bug Fixes

* **cog,dem:** normalise remote paths to /vsicurl/ so GDAL uses range reads ([#1557](https://github.com/vinayakkulkarni/tileserver-rs/issues/1557)) ([8f3155e](https://github.com/vinayakkulkarni/tileserver-rs/commit/8f3155ebbf03482f4e7d0034ad1707d8817bc3b4))
* **cog:** warp-maintained destination alpha for RGB(A) sources ([#1556](https://github.com/vinayakkulkarni/tileserver-rs/issues/1556)) ([71f7306](https://github.com/vinayakkulkarni/tileserver-rs/commit/71f730666620f66e37faa5c51601a9510cde6c99))
* **dataset_cache:** bound the open-dataset cache by estimated bytes ([#1558](https://github.com/vinayakkulkarni/tileserver-rs/issues/1558)) ([b8bbcac](https://github.com/vinayakkulkarni/tileserver-rs/commit/b8bbcac12ad4238e2dddde7a84bfb194ffca862f))
* **deps:** bump @commitlint/cli from 21.2.3 to 21.2.4 ([#1584](https://github.com/vinayakkulkarni/tileserver-rs/issues/1584)) ([314eba1](https://github.com/vinayakkulkarni/tileserver-rs/commit/314eba104f98e2a25738831558c23992c7ec74ca))
* **deps:** bump @iconify-json/simple-icons from 1.2.100 to 1.2.101 ([#1606](https://github.com/vinayakkulkarni/tileserver-rs/issues/1606)) ([89da09f](https://github.com/vinayakkulkarni/tileserver-rs/commit/89da09f26822eedc32176b9dbda7fed206a9f8e8))
* **deps:** bump @lucide/vue from 1.55.0 to 1.59.0 ([#1579](https://github.com/vinayakkulkarni/tileserver-rs/issues/1579)) ([c1e9456](https://github.com/vinayakkulkarni/tileserver-rs/commit/c1e9456f772f4a222736a0ffd5b844344b154883))
* **deps:** bump @tanstack/ai from 0.68.0 to 0.69.0 ([#1561](https://github.com/vinayakkulkarni/tileserver-rs/issues/1561)) ([817cac3](https://github.com/vinayakkulkarni/tileserver-rs/commit/817cac36577369320057968a9b8a1f542506deea))
* **deps:** bump @tanstack/ai-vue from 0.26.3 to 0.26.4 ([#1563](https://github.com/vinayakkulkarni/tileserver-rs/issues/1563)) ([949f263](https://github.com/vinayakkulkarni/tileserver-rs/commit/949f263d1bc0e692ce614bf6a45c01339929782d))
* **deps:** bump @tanstack/query-db-collection from 1.4.3 to 1.4.5 ([#1571](https://github.com/vinayakkulkarni/tileserver-rs/issues/1571)) ([90a1878](https://github.com/vinayakkulkarni/tileserver-rs/commit/90a18789f4b81704115237bf2bdd021962b420ba))
* **deps:** bump @tanstack/query-db-collection from 1.4.5 to 1.4.7 ([#1583](https://github.com/vinayakkulkarni/tileserver-rs/issues/1583)) ([19f3e5c](https://github.com/vinayakkulkarni/tileserver-rs/commit/19f3e5cdbe02c57df677d01647ff8f1036986b17))
* **deps:** bump @tanstack/vue-db from 0.3.10 to 0.3.11 ([#1586](https://github.com/vinayakkulkarni/tileserver-rs/issues/1586)) ([b9b3ff4](https://github.com/vinayakkulkarni/tileserver-rs/commit/b9b3ff4dda2e434c05b1b842c1890597dd5929d9))
* **deps:** bump @tanstack/vue-db from 0.3.8 to 0.3.10 ([#1581](https://github.com/vinayakkulkarni/tileserver-rs/issues/1581)) ([2e7e6b5](https://github.com/vinayakkulkarni/tileserver-rs/commit/2e7e6b5d7ebf812ef34a9fd184dd080bfda4113d))
* **deps:** bump @tanstack/vue-query from 5.104.2 to 5.104.3 ([#1570](https://github.com/vinayakkulkarni/tileserver-rs/issues/1570)) ([3d343c8](https://github.com/vinayakkulkarni/tileserver-rs/commit/3d343c8fb81ccfcba981071f2b545ff80385933f))
* **deps:** bump @tanstack/vue-query from 5.104.5 to 5.105.0 ([#1604](https://github.com/vinayakkulkarni/tileserver-rs/issues/1604)) ([86b6756](https://github.com/vinayakkulkarni/tileserver-rs/commit/86b6756642527811dbd955e5e86d540a783afca1))
* **deps:** bump arc-swap from 1.9.2 to 1.9.3 ([#1587](https://github.com/vinayakkulkarni/tileserver-rs/issues/1587)) ([2dc80f8](https://github.com/vinayakkulkarni/tileserver-rs/commit/2dc80f8e5504c533d2d7d83a7cfb7ec65516b8d8))
* **deps:** bump brotli from 9.0.0 to 9.1.0 ([#1602](https://github.com/vinayakkulkarni/tileserver-rs/issues/1602)) ([b82c56f](https://github.com/vinayakkulkarni/tileserver-rs/commit/b82c56f562243b23c87c999ffcc492b4d231e93f))
* **deps:** bump cc from 1.8.0 to 1.9.0 ([#1592](https://github.com/vinayakkulkarni/tileserver-rs/issues/1592)) ([c5ff6da](https://github.com/vinayakkulkarni/tileserver-rs/commit/c5ff6daca00ce73af725cfc102dea287e041b670))
* **deps:** bump duckdb from 1.10506.0 to 1.10506.1 ([#1574](https://github.com/vinayakkulkarni/tileserver-rs/issues/1574)) ([1245d10](https://github.com/vinayakkulkarni/tileserver-rs/commit/1245d100c99c17c2eefc98dbc9ac5710a9ee035a))
* **deps:** bump eslint from 10.12.0 to 10.13.0 ([#1569](https://github.com/vinayakkulkarni/tileserver-rs/issues/1569)) ([6588cfc](https://github.com/vinayakkulkarni/tileserver-rs/commit/6588cfcbcc45c7d6b42409b6326db810750e158f))
* **deps:** bump eslint-plugin-better-tailwindcss from 4.9.0 to 4.10.0 ([#1591](https://github.com/vinayakkulkarni/tileserver-rs/issues/1591)) ([e48a1a2](https://github.com/vinayakkulkarni/tileserver-rs/commit/e48a1a2b48f56a0386347f9c990311fa2f1ee945))
* **deps:** bump eslint-plugin-oxlint from 1.88.0 to 1.89.0 ([#1588](https://github.com/vinayakkulkarni/tileserver-rs/issues/1588)) ([f0eb298](https://github.com/vinayakkulkarni/tileserver-rs/commit/f0eb298e45c2d7a2e03d93bc7e78f170ecbfb250))
* **deps:** bump libc from 0.2.190 to 0.2.191 ([#1576](https://github.com/vinayakkulkarni/tileserver-rs/issues/1576)) ([3f579f8](https://github.com/vinayakkulkarni/tileserver-rs/commit/3f579f8a53c856e3e5c2812a3412ce20f012bb28))
* **deps:** bump maplibre-gl from 6.14.0 to 6.15.0 ([#1585](https://github.com/vinayakkulkarni/tileserver-rs/issues/1585)) ([d579fa1](https://github.com/vinayakkulkarni/tileserver-rs/commit/d579fa199578e690ea785a7ff56b79bc6cc80647))
* **deps:** bump maplibre-gl from 6.15.0 to 6.16.0 ([#1600](https://github.com/vinayakkulkarni/tileserver-rs/issues/1600)) ([f08d6ce](https://github.com/vinayakkulkarni/tileserver-rs/commit/f08d6cecb282aaae03d3a1f24e5e5d49680643dc))
* **deps:** bump mlt-core from 0.20.3 to 0.20.4 ([#1567](https://github.com/vinayakkulkarni/tileserver-rs/issues/1567)) ([95f9b82](https://github.com/vinayakkulkarni/tileserver-rs/commit/95f9b829f7b457f0df27212c977c6942eaf66da1))
* **deps:** bump mlt-core from 0.20.4 to 0.21.0 ([#1582](https://github.com/vinayakkulkarni/tileserver-rs/issues/1582)) ([ff3fece](https://github.com/vinayakkulkarni/tileserver-rs/commit/ff3fecec0c74ff05893d7e60de29018753d36e00))
* **deps:** bump nuxt from 4.6.1 to 4.6.2 ([#1590](https://github.com/vinayakkulkarni/tileserver-rs/issues/1590)) ([6c013d5](https://github.com/vinayakkulkarni/tileserver-rs/commit/6c013d5c60a9abaede7e45cc70870126b75bb31d))
* **deps:** bump oxlint from 1.87.0 to 1.88.0 ([#1562](https://github.com/vinayakkulkarni/tileserver-rs/issues/1562)) ([12b79d0](https://github.com/vinayakkulkarni/tileserver-rs/commit/12b79d0803c82d983837dfa3f66ccf09ced9152d))
* **deps:** bump pmtiles from 0.24.1 to 0.25.0 ([#1566](https://github.com/vinayakkulkarni/tileserver-rs/issues/1566)) ([1eebe87](https://github.com/vinayakkulkarni/tileserver-rs/commit/1eebe872b09302d383fe0897bb6d6bf377c4d041))
* **deps:** bump rmcp from 3.7.0 to 3.8.0 ([#1607](https://github.com/vinayakkulkarni/tileserver-rs/issues/1607)) ([4b67dd7](https://github.com/vinayakkulkarni/tileserver-rs/commit/4b67dd7ee2228830324c3a8572979dabd82edfca))
* **deps:** bump russh from 0.64.1 to 0.65.0 ([#1601](https://github.com/vinayakkulkarni/tileserver-rs/issues/1601)) ([f124db9](https://github.com/vinayakkulkarni/tileserver-rs/commit/f124db995788088d885a1f9f776fd63be58179de))
* **deps:** bump scalar_api_reference from 0.2.14 to 0.2.15 ([#1573](https://github.com/vinayakkulkarni/tileserver-rs/issues/1573)) ([82c023a](https://github.com/vinayakkulkarni/tileserver-rs/commit/82c023ac4d2ddb33e336e9f0d01d0d4801f91b59))
* **deps:** bump stac from 0.17.6 to 0.17.7 ([#1608](https://github.com/vinayakkulkarni/tileserver-rs/issues/1608)) ([74154ae](https://github.com/vinayakkulkarni/tileserver-rs/commit/74154aebd675c784337340d012282f96d990c780))
* **deps:** bump tokio from 1.53.2 to 1.53.3 ([#1565](https://github.com/vinayakkulkarni/tileserver-rs/issues/1565)) ([4955d6f](https://github.com/vinayakkulkarni/tileserver-rs/commit/4955d6fcf2910760760b016c11f5006d6a72a236))
* **deps:** bump vitest from 5.0.4 to 5.0.5 ([#1580](https://github.com/vinayakkulkarni/tileserver-rs/issues/1580)) ([6597011](https://github.com/vinayakkulkarni/tileserver-rs/commit/6597011e4e43f199d6102efd5390c2aea3b78efa))
* **deps:** bump vue from 3.5.43 to 3.5.44 ([#1572](https://github.com/vinayakkulkarni/tileserver-rs/issues/1572)) ([0772603](https://github.com/vinayakkulkarni/tileserver-rs/commit/0772603b4ec869cb7db916e17a9420c2c4366d74))
* **deps:** bump wrangler from 4.149.0 to 4.151.0 ([#1564](https://github.com/vinayakkulkarni/tileserver-rs/issues/1564)) ([0499d13](https://github.com/vinayakkulkarni/tileserver-rs/commit/0499d13b2996b20070254be632a7842e5a6afe83))
* **deps:** bump wrangler from 4.151.0 to 4.151.1 ([#1578](https://github.com/vinayakkulkarni/tileserver-rs/issues/1578)) ([7cfd147](https://github.com/vinayakkulkarni/tileserver-rs/commit/7cfd1474ab289c9fd698fc93bb52d196fe110c34))
* **deps:** bump wrangler from 4.151.1 to 4.151.2 ([#1589](https://github.com/vinayakkulkarni/tileserver-rs/issues/1589)) ([9902d73](https://github.com/vinayakkulkarni/tileserver-rs/commit/9902d731f78bacee89244f118c3f3f0273bd2c66))
* **deps:** bump wrangler from 4.152.0 to 4.153.0 ([#1605](https://github.com/vinayakkulkarni/tileserver-rs/issues/1605)) ([221f77d](https://github.com/vinayakkulkarni/tileserver-rs/commit/221f77df623a2d768d532f671cf0a75a437d4e68))
* **deps:** bump zstd from 0.14.2 to 0.14.3 ([#1575](https://github.com/vinayakkulkarni/tileserver-rs/issues/1575)) ([aaf7cb0](https://github.com/vinayakkulkarni/tileserver-rs/commit/aaf7cb0f06cb4dd73f7b0ef45e36ebf928cad7d8))
* **raster:** honour resampling in the warp, refresh the out-db file cache ([#1603](https://github.com/vinayakkulkarni/tileserver-rs/issues/1603)) ([3340e59](https://github.com/vinayakkulkarni/tileserver-rs/commit/3340e59067d526078c541a8d393b2403ada88d82))


### Documentation

* link live demo and related projects ([#1598](https://github.com/vinayakkulkarni/tileserver-rs/issues/1598)) ([c6e1c04](https://github.com/vinayakkulkarni/tileserver-rs/commit/c6e1c04a2c99a0801c8f6336d63b5642670fdfa0))


### Miscellaneous

* **deps:** latest dependencies, node 26 and pnpm 12.15.0 ([#1594](https://github.com/vinayakkulkarni/tileserver-rs/issues/1594)) ([5f275ad](https://github.com/vinayakkulkarni/tileserver-rs/commit/5f275adf00ef676cfcc6aa73b700905b301888b6))
* **release:** keep Cargo.lock in step with the release version ([#1554](https://github.com/vinayakkulkarni/tileserver-rs/issues/1554)) ([bff0948](https://github.com/vinayakkulkarni/tileserver-rs/commit/bff09487b232fa25ecef9a427326e004caf4ad9b))
* remove mentions of private repos from public files ([#1597](https://github.com/vinayakkulkarni/tileserver-rs/issues/1597)) ([dc4e1c2](https://github.com/vinayakkulkarni/tileserver-rs/commit/dc4e1c28a8e44194307b024f2c4c567fdf7d66b5))

## [2.39.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.38.0...v2.39.0) (2026-10-16)


### Features

* **filter:** per-feature CEL filtering for vector tile sources ([#1543](https://github.com/vinayakkulkarni/tileserver-rs/issues/1543)) ([56be33e](https://github.com/vinayakkulkarni/tileserver-rs/commit/56be33efa4ffd8c02274801f1444130c09a5eaa9))
* **llm:** remote LLM providers and server proxy for Map AI ([#1548](https://github.com/vinayakkulkarni/tileserver-rs/issues/1548)) ([335cc7c](https://github.com/vinayakkulkarni/tileserver-rs/commit/335cc7ce44432eb4b19479caf17ed36b4d2295fc))


### Bug Fixes

* **client:** validate llm paint property names and values before setPaintProperty ([#1544](https://github.com/vinayakkulkarni/tileserver-rs/issues/1544)) ([e785838](https://github.com/vinayakkulkarni/tileserver-rs/commit/e78583885ee9c1af294079a1bac043ecc765edcf))
* **deps:** bump @comark/nuxt from 0.6.2 to 0.7.0 ([#1480](https://github.com/vinayakkulkarni/tileserver-rs/issues/1480)) ([217d1b3](https://github.com/vinayakkulkarni/tileserver-rs/commit/217d1b31cf4cc893d0348cbafade9e13d4557320))
* **deps:** bump @iconify-json/simple-icons from 1.2.93 to 1.2.94 ([#1432](https://github.com/vinayakkulkarni/tileserver-rs/issues/1432)) ([3b94d5e](https://github.com/vinayakkulkarni/tileserver-rs/commit/3b94d5e93b101a6f5a87e5be06e3244973b4691e))
* **deps:** bump @iconify-json/simple-icons from 1.2.94 to 1.2.95 ([#1465](https://github.com/vinayakkulkarni/tileserver-rs/issues/1465)) ([8e243fe](https://github.com/vinayakkulkarni/tileserver-rs/commit/8e243febd440a837507c6909229bdfd45191ea1d))
* **deps:** bump @iconify-json/simple-icons from 1.2.95 to 1.2.96 ([#1486](https://github.com/vinayakkulkarni/tileserver-rs/issues/1486)) ([a8244d0](https://github.com/vinayakkulkarni/tileserver-rs/commit/a8244d0cb3e49aab8e742c1a44351e1417d4d83f))
* **deps:** bump @lucide/vue from 1.34.0 to 1.37.0 ([#1430](https://github.com/vinayakkulkarni/tileserver-rs/issues/1430)) ([8816e20](https://github.com/vinayakkulkarni/tileserver-rs/commit/8816e2026118508d827525f6dd73ece232317f85))
* **deps:** bump @lucide/vue from 1.37.0 to 1.38.0 ([#1433](https://github.com/vinayakkulkarni/tileserver-rs/issues/1433)) ([204952d](https://github.com/vinayakkulkarni/tileserver-rs/commit/204952d56ddb1d7a9b95473d973257e15735ffdb))
* **deps:** bump @lucide/vue from 1.38.0 to 1.41.0 ([#1456](https://github.com/vinayakkulkarni/tileserver-rs/issues/1456)) ([e902097](https://github.com/vinayakkulkarni/tileserver-rs/commit/e902097e3984ae3cc78919801eeef0d072c2327d))
* **deps:** bump @lucide/vue from 1.41.0 to 1.46.0 ([#1491](https://github.com/vinayakkulkarni/tileserver-rs/issues/1491)) ([b19c727](https://github.com/vinayakkulkarni/tileserver-rs/commit/b19c7279fb265ecec6fbfeda7b63e0a68222db41))
* **deps:** bump @lucide/vue from 1.46.0 to 1.47.0 ([#1505](https://github.com/vinayakkulkarni/tileserver-rs/issues/1505)) ([73c481e](https://github.com/vinayakkulkarni/tileserver-rs/commit/73c481ed75cf21a5a9c6ab89dc3b907165f18508))
* **deps:** bump @maplibre/mlt from 1.2.0 to 1.2.1 ([#1476](https://github.com/vinayakkulkarni/tileserver-rs/issues/1476)) ([1107fdc](https://github.com/vinayakkulkarni/tileserver-rs/commit/1107fdccfd02e5764f7fdb4dde1525bc2a6c10ff))
* **deps:** bump @mlc-ai/web-llm from 0.2.84 to 0.2.85 ([#1487](https://github.com/vinayakkulkarni/tileserver-rs/issues/1487)) ([20df883](https://github.com/vinayakkulkarni/tileserver-rs/commit/20df8836de68ff1e78f21658925cbdf05baeae01))
* **deps:** bump @nuxt/content from 3.15.2 to 3.16.0 ([#1428](https://github.com/vinayakkulkarni/tileserver-rs/issues/1428)) ([7688d3b](https://github.com/vinayakkulkarni/tileserver-rs/commit/7688d3bc0a797189795d0b3846521c5dc957e024))
* **deps:** bump @tanstack/ai from 0.49.1 to 0.52.0 ([#1423](https://github.com/vinayakkulkarni/tileserver-rs/issues/1423)) ([db2fb38](https://github.com/vinayakkulkarni/tileserver-rs/commit/db2fb3827f260220c3ce26da1ca97576c442710b))
* **deps:** bump @tanstack/ai from 0.52.0 to 0.53.0 ([#1440](https://github.com/vinayakkulkarni/tileserver-rs/issues/1440)) ([98d0605](https://github.com/vinayakkulkarni/tileserver-rs/commit/98d0605a81a43f2cdd3fc206340af3e982f1d064))
* **deps:** bump @tanstack/ai from 0.52.0 to 0.54.0 ([#1484](https://github.com/vinayakkulkarni/tileserver-rs/issues/1484)) ([e288a04](https://github.com/vinayakkulkarni/tileserver-rs/commit/e288a040cdba4685be38e355a5298ddab837d80d))
* **deps:** bump @tanstack/ai-vue from 0.19.1 to 0.19.4 ([#1426](https://github.com/vinayakkulkarni/tileserver-rs/issues/1426)) ([6cde417](https://github.com/vinayakkulkarni/tileserver-rs/commit/6cde4177ecafc1e338eccbb87c510b7e221b5211))
* **deps:** bump @tanstack/query-db-collection from 1.2.10 to 1.2.11 ([#1418](https://github.com/vinayakkulkarni/tileserver-rs/issues/1418)) ([d8ee601](https://github.com/vinayakkulkarni/tileserver-rs/commit/d8ee601fffcd590455138c7ed7a3c1d98777b072))
* **deps:** bump @tanstack/query-db-collection from 1.2.11 to 1.2.12 ([#1434](https://github.com/vinayakkulkarni/tileserver-rs/issues/1434)) ([d3ebefb](https://github.com/vinayakkulkarni/tileserver-rs/commit/d3ebefb066c4389b46fc9af95d55ddd30284ab93))
* **deps:** bump @tanstack/query-db-collection from 1.2.12 to 1.2.13 ([#1474](https://github.com/vinayakkulkarni/tileserver-rs/issues/1474)) ([37f4ed9](https://github.com/vinayakkulkarni/tileserver-rs/commit/37f4ed98e560a2819d06f673a6759dff0af170ba))
* **deps:** bump @tanstack/query-db-collection from 1.2.13 to 1.2.15 ([#1492](https://github.com/vinayakkulkarni/tileserver-rs/issues/1492)) ([d999266](https://github.com/vinayakkulkarni/tileserver-rs/commit/d9992660b8d55642711abaa0924a5dfbe67c0f36))
* **deps:** bump @tanstack/vue-db from 0.1.10 to 0.2.1 ([#1496](https://github.com/vinayakkulkarni/tileserver-rs/issues/1496)) ([5cf997c](https://github.com/vinayakkulkarni/tileserver-rs/commit/5cf997cf513b73fb3e5efdc0264ff81f575ddf38))
* **deps:** bump @tanstack/vue-db from 0.1.7 to 0.1.8 ([#1429](https://github.com/vinayakkulkarni/tileserver-rs/issues/1429)) ([3fd01f4](https://github.com/vinayakkulkarni/tileserver-rs/commit/3fd01f43a0c592bef620fc3c0b7989e312cec9cc))
* **deps:** bump @tanstack/vue-db from 0.1.8 to 0.1.9 ([#1437](https://github.com/vinayakkulkarni/tileserver-rs/issues/1437)) ([eafef60](https://github.com/vinayakkulkarni/tileserver-rs/commit/eafef60be2074544285c4d783518344bb3715cf6))
* **deps:** bump @tanstack/vue-db from 0.1.9 to 0.1.10 ([#1473](https://github.com/vinayakkulkarni/tileserver-rs/issues/1473)) ([e1a38db](https://github.com/vinayakkulkarni/tileserver-rs/commit/e1a38db09711e54e669b05dfeca49a2be97e2695))
* **deps:** bump @tanstack/vue-query from 5.102.5 to 5.102.8 ([#1419](https://github.com/vinayakkulkarni/tileserver-rs/issues/1419)) ([6676d43](https://github.com/vinayakkulkarni/tileserver-rs/commit/6676d43a45dc94b5820cf3195b870c529bf8b4fa))
* **deps:** bump @types/node from 26.3.0 to 26.4.0 ([#1416](https://github.com/vinayakkulkarni/tileserver-rs/issues/1416)) ([9bd0826](https://github.com/vinayakkulkarni/tileserver-rs/commit/9bd08262564f2997bf23887f5ad7e60087d77eb7))
* **deps:** bump @types/node from 26.4.0 to 26.4.1 ([#1447](https://github.com/vinayakkulkarni/tileserver-rs/issues/1447)) ([c677523](https://github.com/vinayakkulkarni/tileserver-rs/commit/c677523ba1159bc3f5af838cf317246e4457a6ae))
* **deps:** bump @types/node from 26.4.1 to 26.5.1 ([#1467](https://github.com/vinayakkulkarni/tileserver-rs/issues/1467)) ([58ebd70](https://github.com/vinayakkulkarni/tileserver-rs/commit/58ebd70915ef299f77b5d640530a8cb47c529fc8))
* **deps:** bump askama from 0.16.0 to 0.16.1 ([#1455](https://github.com/vinayakkulkarni/tileserver-rs/issues/1455)) ([0e86703](https://github.com/vinayakkulkarni/tileserver-rs/commit/0e86703f05e66635a622b5df9667b3cf52aa9f27))
* **deps:** bump cc from 1.4.4 to 1.4.5 ([#1450](https://github.com/vinayakkulkarni/tileserver-rs/issues/1450)) ([f1bf037](https://github.com/vinayakkulkarni/tileserver-rs/commit/f1bf037115f27a02dfbd37a9ba9cc7aef557923b))
* **deps:** bump cc from 1.4.5 to 1.4.6 ([#1488](https://github.com/vinayakkulkarni/tileserver-rs/issues/1488)) ([d360615](https://github.com/vinayakkulkarni/tileserver-rs/commit/d3606158a88bc80a3272b6a6194b8fc49740f069))
* **deps:** bump cc from 1.4.6 to 1.4.7 ([#1513](https://github.com/vinayakkulkarni/tileserver-rs/issues/1513)) ([c13445b](https://github.com/vinayakkulkarni/tileserver-rs/commit/c13445b4f4554ed793acb3d1425ea2a5648367e8))
* **deps:** bump cc from 1.4.7 to 1.5.1 ([#1518](https://github.com/vinayakkulkarni/tileserver-rs/issues/1518)) ([a75b75b](https://github.com/vinayakkulkarni/tileserver-rs/commit/a75b75b2349d11f0a2b7fb1b022d3fe215df8cc1))
* **deps:** bump clap from 4.6.6 to 4.6.7 ([#1495](https://github.com/vinayakkulkarni/tileserver-rs/issues/1495)) ([8f88e1c](https://github.com/vinayakkulkarni/tileserver-rs/commit/8f88e1cb2571a037d0b78470586521a28103845a))
* **deps:** bump crossbeam-channel from 0.5.16 to 0.5.17 ([#1454](https://github.com/vinayakkulkarni/tileserver-rs/issues/1454)) ([fce0546](https://github.com/vinayakkulkarni/tileserver-rs/commit/fce0546bce94b4b546cb528a357fed04f54e437e))
* **deps:** bump devalue from 5.9.0 to 5.9.2 ([#1497](https://github.com/vinayakkulkarni/tileserver-rs/issues/1497)) ([53136e0](https://github.com/vinayakkulkarni/tileserver-rs/commit/53136e08b7422424dac52bbff7edb60bd194e6b1))
* **deps:** bump devalue from 5.9.2 to 5.9.4 ([#1526](https://github.com/vinayakkulkarni/tileserver-rs/issues/1526)) ([805e138](https://github.com/vinayakkulkarni/tileserver-rs/commit/805e138c2ea130df188e03fd6785a2c56c2a00b2))
* **deps:** bump duckdb from 1.10505.0 to 1.10506.0 ([#1527](https://github.com/vinayakkulkarni/tileserver-rs/issues/1527)) ([2c01eb6](https://github.com/vinayakkulkarni/tileserver-rs/commit/2c01eb6e53c1d7157d4c0e7496dbac00baff71d0))
* **deps:** bump eslint from 10.9.1 to 10.10.0 ([#1457](https://github.com/vinayakkulkarni/tileserver-rs/issues/1457)) ([395366a](https://github.com/vinayakkulkarni/tileserver-rs/commit/395366a51a2b4e7ddf96deece34bb3415a378022))
* **deps:** bump eslint-plugin-oxlint from 1.80.0 to 1.81.0 ([#1439](https://github.com/vinayakkulkarni/tileserver-rs/issues/1439)) ([ba87b3e](https://github.com/vinayakkulkarni/tileserver-rs/commit/ba87b3eb3df28b5cd026a53accf9f0746ca13fc7))
* **deps:** bump fast-uri from 3.1.4 to 3.1.8 ([#1519](https://github.com/vinayakkulkarni/tileserver-rs/issues/1519)) ([1282a84](https://github.com/vinayakkulkarni/tileserver-rs/commit/1282a84e2b8f4e0ef03b269735cfcc90b3d2e07d))
* **deps:** bump flate2 from 1.1.9 to 1.1.10 ([#1425](https://github.com/vinayakkulkarni/tileserver-rs/issues/1425)) ([cc57d54](https://github.com/vinayakkulkarni/tileserver-rs/commit/cc57d5490d30f5fa8b9d1737ecd835656c8b2088))
* **deps:** bump jsonwebtoken from 11.0.0 to 11.1.0 ([#1504](https://github.com/vinayakkulkarni/tileserver-rs/issues/1504)) ([c97d7ec](https://github.com/vinayakkulkarni/tileserver-rs/commit/c97d7ecd5d9e9a2e63503e26a671f234c5d11541))
* **deps:** bump libc from 0.2.189 to 0.2.190 ([#1535](https://github.com/vinayakkulkarni/tileserver-rs/issues/1535)) ([12dcb31](https://github.com/vinayakkulkarni/tileserver-rs/commit/12dcb316684c169520b886993d23ca7e71deb2a3))
* **deps:** bump lint-staged from 17.3.0 to 17.4.1 ([#1431](https://github.com/vinayakkulkarni/tileserver-rs/issues/1431)) ([e860f1f](https://github.com/vinayakkulkarni/tileserver-rs/commit/e860f1f008b54745e818aff3a878c1575e534301))
* **deps:** bump lint-staged from 17.4.1 to 17.5.0 ([#1462](https://github.com/vinayakkulkarni/tileserver-rs/issues/1462)) ([1858456](https://github.com/vinayakkulkarni/tileserver-rs/commit/1858456df26ba34c466a0a5a4131839893ff187d))
* **deps:** bump lint-staged from 17.5.0 to 17.5.1 ([#1482](https://github.com/vinayakkulkarni/tileserver-rs/issues/1482)) ([390528b](https://github.com/vinayakkulkarni/tileserver-rs/commit/390528b9011acff81dd513ddf58caed5d46a0bfd))
* **deps:** bump maplibre-gl from 6.6.0 to 6.7.0 ([#1458](https://github.com/vinayakkulkarni/tileserver-rs/issues/1458)) ([489701b](https://github.com/vinayakkulkarni/tileserver-rs/commit/489701b864b6ef861149a57a64d71d57a3d27dc7))
* **deps:** bump maplibre-gl from 6.7.0 to 6.8.0 ([#1463](https://github.com/vinayakkulkarni/tileserver-rs/issues/1463)) ([d592272](https://github.com/vinayakkulkarni/tileserver-rs/commit/d592272dee6944112f1d748cbc8f6118b1563484))
* **deps:** bump maplibre-gl from 6.8.0 to 6.9.0 ([#1481](https://github.com/vinayakkulkarni/tileserver-rs/issues/1481)) ([86d500a](https://github.com/vinayakkulkarni/tileserver-rs/commit/86d500a13403c5f86b4a090d959f256161fa8654))
* **deps:** bump maplibre-gl from 6.9.0 to 6.10.0 ([#1507](https://github.com/vinayakkulkarni/tileserver-rs/issues/1507)) ([c9d5f8f](https://github.com/vinayakkulkarni/tileserver-rs/commit/c9d5f8f600bb3edc04f0305cdb2523d5acdd7f25))
* **deps:** bump mlt-core from 0.12.6 to 0.12.7 ([#1436](https://github.com/vinayakkulkarni/tileserver-rs/issues/1436)) ([b71e0e1](https://github.com/vinayakkulkarni/tileserver-rs/commit/b71e0e1f8657730e5fe8f3fdedac59a84ba190c5))
* **deps:** bump mlt-core from 0.12.7 to 0.12.8 ([#1449](https://github.com/vinayakkulkarni/tileserver-rs/issues/1449)) ([7934407](https://github.com/vinayakkulkarni/tileserver-rs/commit/7934407aac09738e7c33a0fcb222cf96b0a0784b))
* **deps:** bump mlt-core from 0.12.9 to 0.13.0 ([#1493](https://github.com/vinayakkulkarni/tileserver-rs/issues/1493)) ([630ed6e](https://github.com/vinayakkulkarni/tileserver-rs/commit/630ed6e34657efd5709f9da503dcda776e3c1ce7))
* **deps:** bump mlt-core from 0.13.0 to 0.14.2 ([#1514](https://github.com/vinayakkulkarni/tileserver-rs/issues/1514)) ([89cdb6e](https://github.com/vinayakkulkarni/tileserver-rs/commit/89cdb6e3a40b30496e1ddf19c82ce26a05ed1155))
* **deps:** bump mlt-core from 0.14.5 to 0.15.1 ([#1523](https://github.com/vinayakkulkarni/tileserver-rs/issues/1523)) ([accc2b3](https://github.com/vinayakkulkarni/tileserver-rs/commit/accc2b3c9be6ba1a2d541fcf6d10df10239bb590))
* **deps:** bump mlt-core from 0.15.1 to 0.16.0 ([#1525](https://github.com/vinayakkulkarni/tileserver-rs/issues/1525)) ([8005c40](https://github.com/vinayakkulkarni/tileserver-rs/commit/8005c409d26bd3db234230bd2285aae415203891))
* **deps:** bump mlt-core from 0.16.0 to 0.19.2 ([#1532](https://github.com/vinayakkulkarni/tileserver-rs/issues/1532)) ([d88225f](https://github.com/vinayakkulkarni/tileserver-rs/commit/d88225f88fcd13e1c215b9586df1ee2263af420e))
* **deps:** bump motion-v from 2.4.0 to 2.4.1 ([#1448](https://github.com/vinayakkulkarni/tileserver-rs/issues/1448)) ([a04c38a](https://github.com/vinayakkulkarni/tileserver-rs/commit/a04c38ae7cde52e112a24bee9719c451cea0e883))
* **deps:** bump motion-v from 2.4.1 to 2.4.2 ([#1459](https://github.com/vinayakkulkarni/tileserver-rs/issues/1459)) ([59f64d8](https://github.com/vinayakkulkarni/tileserver-rs/commit/59f64d890fcb518753fd307a0b7a534fbc2d71b0))
* **deps:** bump motion-v from 2.4.2 to 2.4.4 ([#1499](https://github.com/vinayakkulkarni/tileserver-rs/issues/1499)) ([cc6cb41](https://github.com/vinayakkulkarni/tileserver-rs/commit/cc6cb411167b65bdcbf068b3c887af32f8294fc5))
* **deps:** bump object_store from 0.14.1 to 0.14.2 ([#1512](https://github.com/vinayakkulkarni/tileserver-rs/issues/1512)) ([8af58ce](https://github.com/vinayakkulkarni/tileserver-rs/commit/8af58cebe13368492daf6a70d8bb2c1f58053612))
* **deps:** bump oxfmt from 0.65.0 to 0.66.0 ([#1441](https://github.com/vinayakkulkarni/tileserver-rs/issues/1441)) ([e456152](https://github.com/vinayakkulkarni/tileserver-rs/commit/e456152ff69e5b35e62a875c2dcef90adfd174c2))
* **deps:** bump oxfmt from 0.66.0 to 0.67.0 ([#1475](https://github.com/vinayakkulkarni/tileserver-rs/issues/1475)) ([58e89e3](https://github.com/vinayakkulkarni/tileserver-rs/commit/58e89e339ffe27dd23d1b1277850ff6c962f2939))
* **deps:** bump oxlint from 1.80.0 to 1.81.0 ([#1453](https://github.com/vinayakkulkarni/tileserver-rs/issues/1453)) ([9bb0d89](https://github.com/vinayakkulkarni/tileserver-rs/commit/9bb0d89fc11847d6a2c4f34c029c9e847d3e2dfe))
* **deps:** bump oxlint from 1.81.0 to 1.82.0 ([#1469](https://github.com/vinayakkulkarni/tileserver-rs/issues/1469)) ([917aae8](https://github.com/vinayakkulkarni/tileserver-rs/commit/917aae8072d68eb87d4de8a38ac71bbae4d47a92))
* **deps:** bump oxlint from 1.82.0 to 1.83.0 ([#1494](https://github.com/vinayakkulkarni/tileserver-rs/issues/1494)) ([9c19f96](https://github.com/vinayakkulkarni/tileserver-rs/commit/9c19f965b5b2cf033dd8fcc09c25cc60e9338a95))
* **deps:** bump pageant from 0.2.2 to 0.2.3 ([#1524](https://github.com/vinayakkulkarni/tileserver-rs/issues/1524)) ([b93b33e](https://github.com/vinayakkulkarni/tileserver-rs/commit/b93b33e674425fbd4cab95e36b2dc002f340c047))
* **deps:** bump postcss-selector-parser from 7.1.4 to 7.1.6 ([#1530](https://github.com/vinayakkulkarni/tileserver-rs/issues/1530)) ([9ad942a](https://github.com/vinayakkulkarni/tileserver-rs/commit/9ad942aa89a1c5f41b1f9a195b36f8fca95e21f4))
* **deps:** bump reqwest from 0.13.4 to 0.13.5 ([#1478](https://github.com/vinayakkulkarni/tileserver-rs/issues/1478)) ([26420c9](https://github.com/vinayakkulkarni/tileserver-rs/commit/26420c9404d945a865c7d6b55900da257a516e38))
* **deps:** bump rmcp from 3.1.4 to 3.2.0 ([#1435](https://github.com/vinayakkulkarni/tileserver-rs/issues/1435)) ([fc0a54e](https://github.com/vinayakkulkarni/tileserver-rs/commit/fc0a54ea1f3aefd40d16301317de26c45e8aae3b))
* **deps:** bump rmcp from 3.2.0 to 3.3.0 ([#1471](https://github.com/vinayakkulkarni/tileserver-rs/issues/1471)) ([1852ea4](https://github.com/vinayakkulkarni/tileserver-rs/commit/1852ea45d56ebee1be67e949499e15f29f2e1cc6))
* **deps:** bump rmcp from 3.3.0 to 3.4.0 ([#1502](https://github.com/vinayakkulkarni/tileserver-rs/issues/1502)) ([5541e12](https://github.com/vinayakkulkarni/tileserver-rs/commit/5541e1256aa1fc8b6c70428e27777f8105ad8310))
* **deps:** bump rmcp from 3.4.0 to 3.4.1 ([#1516](https://github.com/vinayakkulkarni/tileserver-rs/issues/1516)) ([2cc1038](https://github.com/vinayakkulkarni/tileserver-rs/commit/2cc10389b430de9ede4918ddf26e5090cd11f7d7))
* **deps:** bump rmcp from 3.4.1 to 3.5.0 ([#1528](https://github.com/vinayakkulkarni/tileserver-rs/issues/1528)) ([b1e3e01](https://github.com/vinayakkulkarni/tileserver-rs/commit/b1e3e013ac3487c2bc75eec17c2c04a3f0eaeaf1))
* **deps:** bump russh from 0.63.1 to 0.63.2 ([#1445](https://github.com/vinayakkulkarni/tileserver-rs/issues/1445)) ([77b4001](https://github.com/vinayakkulkarni/tileserver-rs/commit/77b4001d504219c34a02c7e420e37ecf6b21f884))
* **deps:** bump russh from 0.63.2 to 0.63.3 ([#1470](https://github.com/vinayakkulkarni/tileserver-rs/issues/1470)) ([a428819](https://github.com/vinayakkulkarni/tileserver-rs/commit/a4288195ada45e14daec095ca9ee4c4c134f3a78))
* **deps:** bump russh from 0.63.3 to 0.64.0 ([#1534](https://github.com/vinayakkulkarni/tileserver-rs/issues/1534)) ([dcd0fc5](https://github.com/vinayakkulkarni/tileserver-rs/commit/dcd0fc54f472b33d2048289ea78a7cb78174f038))
* **deps:** bump rustls from 0.23.43 to 0.23.45 ([#1531](https://github.com/vinayakkulkarni/tileserver-rs/issues/1531)) ([022fa56](https://github.com/vinayakkulkarni/tileserver-rs/commit/022fa5690c6630bc599650e7fb60a05fa250c4c8))
* **deps:** bump scalar_api_reference from 0.2.2 to 0.2.3 ([#1510](https://github.com/vinayakkulkarni/tileserver-rs/issues/1510)) ([d3e628c](https://github.com/vinayakkulkarni/tileserver-rs/commit/d3e628cb7284b48bd40c2a67f66766eb22901987))
* **deps:** bump scalar_api_reference from 0.2.5 to 0.2.8 ([#1522](https://github.com/vinayakkulkarni/tileserver-rs/issues/1522)) ([b2a14a9](https://github.com/vinayakkulkarni/tileserver-rs/commit/b2a14a9af060c0cc3a81bdf939d130a5b5ef9a9e))
* **deps:** bump schemars from 1.2.2 to 1.2.3 ([#1550](https://github.com/vinayakkulkarni/tileserver-rs/issues/1550)) ([9c58bbd](https://github.com/vinayakkulkarni/tileserver-rs/commit/9c58bbddd74ec6f3d239ab1416e477e075cc2ba3))
* **deps:** bump seroval from 1.6.2 to 1.6.8 ([#1529](https://github.com/vinayakkulkarni/tileserver-rs/issues/1529)) ([2ab4634](https://github.com/vinayakkulkarni/tileserver-rs/commit/2ab46344cd70766c94556accffec6a9f3fc75026))
* **deps:** bump shell-quote from 1.10.0 to 1.12.0 ([#1533](https://github.com/vinayakkulkarni/tileserver-rs/issues/1533)) ([5ec5462](https://github.com/vinayakkulkarni/tileserver-rs/commit/5ec54621307f5342c667f74e1bea64e56d93407e))
* **deps:** bump stac from 0.17.4 to 0.17.5 ([#1420](https://github.com/vinayakkulkarni/tileserver-rs/issues/1420)) ([5be500e](https://github.com/vinayakkulkarni/tileserver-rs/commit/5be500e8f27f613fe9e16a31fa740bca32c9e9fb))
* **deps:** bump stac from 0.17.5 to 0.17.6 ([#1452](https://github.com/vinayakkulkarni/tileserver-rs/issues/1452)) ([e061c69](https://github.com/vinayakkulkarni/tileserver-rs/commit/e061c6975a4ecc02799382805022b55811ce9c22))
* **deps:** bump the arrow group with 4 updates ([#1442](https://github.com/vinayakkulkarni/tileserver-rs/issues/1442)) ([7118433](https://github.com/vinayakkulkarni/tileserver-rs/commit/71184334b22b9eafd4df3e7f351bd09aabaf8c0e))
* **deps:** bump the opentelemetry group with 5 updates ([#1509](https://github.com/vinayakkulkarni/tileserver-rs/issues/1509)) ([99c24ac](https://github.com/vinayakkulkarni/tileserver-rs/commit/99c24ac69f5ffd430f863768fc3e05f8e870a6de))
* **deps:** bump thiserror from 2.0.20 to 2.0.21 ([#1517](https://github.com/vinayakkulkarni/tileserver-rs/issues/1517)) ([8b7c40a](https://github.com/vinayakkulkarni/tileserver-rs/commit/8b7c40a1c71b1fc2cebec10659992dc41b041559))
* **deps:** bump toml from 1.1.4+spec-1.1.0 to 1.1.5+spec-1.1.0 ([#1443](https://github.com/vinayakkulkarni/tileserver-rs/issues/1443)) ([8e7c58c](https://github.com/vinayakkulkarni/tileserver-rs/commit/8e7c58ccb3db17e36d0b952b1ae2e4c4321c1271))
* **deps:** bump toml from 1.1.5+spec-1.1.0 to 1.1.6+spec-1.1.0 ([#1468](https://github.com/vinayakkulkarni/tileserver-rs/issues/1468)) ([8c75555](https://github.com/vinayakkulkarni/tileserver-rs/commit/8c75555aa28209270fd251d9210b789e373e7777))
* **deps:** bump tower-http from 0.7.0 to 0.7.1 ([#1438](https://github.com/vinayakkulkarni/tileserver-rs/issues/1438)) ([b0809ec](https://github.com/vinayakkulkarni/tileserver-rs/commit/b0809ec7901318f8248e861a509b8180d4b2f36c))
* **deps:** bump tracing-opentelemetry in the opentelemetry group ([#1515](https://github.com/vinayakkulkarni/tileserver-rs/issues/1515)) ([02b44a8](https://github.com/vinayakkulkarni/tileserver-rs/commit/02b44a857e6ca64fd5787830ff02a4a18db0fc40))
* **deps:** bump ureq from 3.4.0 to 3.4.1 ([#1460](https://github.com/vinayakkulkarni/tileserver-rs/issues/1460)) ([f2557e3](https://github.com/vinayakkulkarni/tileserver-rs/commit/f2557e34fc3b065835a7a2d6b0bf5f08a4fe71d8))
* **deps:** bump ureq from 3.4.1 to 3.4.2 ([#1489](https://github.com/vinayakkulkarni/tileserver-rs/issues/1489)) ([495c111](https://github.com/vinayakkulkarni/tileserver-rs/commit/495c1115a0c84bdb8aa5a851e8bceea357a1971d))
* **deps:** bump uuid from 1.25.0 to 1.26.0 ([#1421](https://github.com/vinayakkulkarni/tileserver-rs/issues/1421)) ([d7a23fd](https://github.com/vinayakkulkarni/tileserver-rs/commit/d7a23fd943be2e4ee9307d323cb6d0e9c7d42c90))
* **deps:** bump uuid from 1.26.0 to 1.26.1 ([#1477](https://github.com/vinayakkulkarni/tileserver-rs/issues/1477)) ([1b12ab0](https://github.com/vinayakkulkarni/tileserver-rs/commit/1b12ab083228fec29d669d89498f4636e112625a))
* **deps:** bump uuid from 1.26.1 to 1.27.0 ([#1537](https://github.com/vinayakkulkarni/tileserver-rs/issues/1537)) ([410f973](https://github.com/vinayakkulkarni/tileserver-rs/commit/410f973a045f27718d33e4b11bdf44e9f813cdfd))
* **deps:** bump vite from 8.2.2 to 8.3.0 ([#1479](https://github.com/vinayakkulkarni/tileserver-rs/issues/1479)) ([92f1446](https://github.com/vinayakkulkarni/tileserver-rs/commit/92f14460b14cbc01b4d3821ae1bd20fe271cb73b))
* **deps:** bump vue from 3.5.40 to 3.5.42 ([#1417](https://github.com/vinayakkulkarni/tileserver-rs/issues/1417)) ([4021325](https://github.com/vinayakkulkarni/tileserver-rs/commit/40213250ca32b1d9456779e06abdf1c661fd4a2e))
* **deps:** bump vue from 3.5.42 to 3.5.43 ([#1500](https://github.com/vinayakkulkarni/tileserver-rs/issues/1500)) ([25412b1](https://github.com/vinayakkulkarni/tileserver-rs/commit/25412b1b277396d23431330840c5a8e07d041413))
* **deps:** bump wrangler from 4.126.0 to 4.127.1 ([#1424](https://github.com/vinayakkulkarni/tileserver-rs/issues/1424)) ([f2fec67](https://github.com/vinayakkulkarni/tileserver-rs/commit/f2fec673a7530b93498e35f61e13fdfb1beb6961))
* **deps:** bump wrangler from 4.127.1 to 4.129.0 ([#1461](https://github.com/vinayakkulkarni/tileserver-rs/issues/1461)) ([8cbe560](https://github.com/vinayakkulkarni/tileserver-rs/commit/8cbe560cbf2cc22cfdceaa02bf0e5c448af6751f))
* **deps:** bump wrangler from 4.129.0 to 4.129.1 ([#1464](https://github.com/vinayakkulkarni/tileserver-rs/issues/1464)) ([740cd2d](https://github.com/vinayakkulkarni/tileserver-rs/commit/740cd2d263fbdd37653d9a57d6f398ab71aea410))
* **deps:** bump wrangler from 4.129.1 to 4.131.0 ([#1472](https://github.com/vinayakkulkarni/tileserver-rs/issues/1472)) ([eac37ff](https://github.com/vinayakkulkarni/tileserver-rs/commit/eac37ff8436f3ec9cf03f36f0ef5c6b7141a17cc))
* **deps:** bump wrangler from 4.131.0 to 4.131.1 ([#1485](https://github.com/vinayakkulkarni/tileserver-rs/issues/1485)) ([df86568](https://github.com/vinayakkulkarni/tileserver-rs/commit/df865681eb4c5da704c1d5ba003fb2c49e5827cb))
* **deps:** bump wrangler from 4.131.1 to 4.134.0 ([#1503](https://github.com/vinayakkulkarni/tileserver-rs/issues/1503)) ([7388aee](https://github.com/vinayakkulkarni/tileserver-rs/commit/7388aeead36cc968711ab918c7fe999d8edfde74))
* **deps:** bump zod from 4.4.3 to 4.6.5 ([#1490](https://github.com/vinayakkulkarni/tileserver-rs/issues/1490)) ([c4377a8](https://github.com/vinayakkulkarni/tileserver-rs/commit/c4377a8df375b1c3881724d8c54f8cf4b8bfc206))
* **deps:** upgrade all dependencies to latest ([#1539](https://github.com/vinayakkulkarni/tileserver-rs/issues/1539)) ([e3a5b5f](https://github.com/vinayakkulkarni/tileserver-rs/commit/e3a5b5ffe62c2228f7142b455d33d13d39e128ce))
* **mcp:** use ServerConfig for rmcp 3.5 get_info ([#1538](https://github.com/vinayakkulkarni/tileserver-rs/issues/1538)) ([8a31044](https://github.com/vinayakkulkarni/tileserver-rs/commit/8a310446bea3a83251e34d39285a19dfc43a138e))
* **sources:** keep the MVT cursor after ClosePath in duckdb and geoparquet encoders ([#1545](https://github.com/vinayakkulkarni/tileserver-rs/issues/1545)) ([8448832](https://github.com/vinayakkulkarni/tileserver-rs/commit/8448832f9ed6927fbea1cf6bff6c9a614594b9a8))


### Performance Improvements

* **postgres:** serve function-source tiles from the tile cache ([#1551](https://github.com/vinayakkulkarni/tileserver-rs/issues/1551)) ([d6897a6](https://github.com/vinayakkulkarni/tileserver-rs/commit/d6897a6fc6e81322a28382e7eeab3e09dec09e03))


### Documentation

* add map tiles hosting cost calculator ([#1536](https://github.com/vinayakkulkarni/tileserver-rs/issues/1536)) ([667df3a](https://github.com/vinayakkulkarni/tileserver-rs/commit/667df3a8a761cb95e7acba9fec6b05ed255a3687))
* require rust 1.98 and pnpm 12 for builds ([#1540](https://github.com/vinayakkulkarni/tileserver-rs/issues/1540)) ([7c53d26](https://github.com/vinayakkulkarni/tileserver-rs/commit/7c53d265eda5ad314458e9e8361668526db5f6d8))


### Miscellaneous

* raise nuxt-doctor score from 71 to 100 ([#1541](https://github.com/vinayakkulkarni/tileserver-rs/issues/1541)) ([77f2a79](https://github.com/vinayakkulkarni/tileserver-rs/commit/77f2a79afeb4c5d931a492b9b5a7026961f4fb65))


### Code Refactoring

* **cel:** split preset_hash by feature so its id param is named ([#1553](https://github.com/vinayakkulkarni/tileserver-rs/issues/1553)) ([d0834b5](https://github.com/vinayakkulkarni/tileserver-rs/commit/d0834b593fb79a524740a04ceaf4e2e707226e3b))

## [2.38.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.37.0...v2.38.0) (2026-08-27)


### Features

* **client:** route server requests through subfolder-aware apiUrl ([e36bde8](https://github.com/vinayakkulkarni/tileserver-rs/commit/e36bde87a5d75ad2b3937ed9c129dc37e615e691))
* serve GUI and API under a URL subfolder ([#1385](https://github.com/vinayakkulkarni/tileserver-rs/issues/1385)) ([#1414](https://github.com/vinayakkulkarni/tileserver-rs/issues/1414)) ([018dbbf](https://github.com/vinayakkulkarni/tileserver-rs/commit/018dbbfe6ca1b59f0e25f58b513ed561aa2740a9))
* **server:** serve GUI and API under a URL subfolder ([c76f205](https://github.com/vinayakkulkarni/tileserver-rs/commit/c76f20579b36a4d99cc4fea02f517610657096c5))


### Bug Fixes

* **build:** restore compilation after dependabot dep bumps ([c178a5e](https://github.com/vinayakkulkarni/tileserver-rs/commit/c178a5ea2b705c49abe97e0cd2e89e127a23ed96))
* **deps:** bump @lucide/vue from 1.31.0 to 1.33.0 ([#1394](https://github.com/vinayakkulkarni/tileserver-rs/issues/1394)) ([19cb52c](https://github.com/vinayakkulkarni/tileserver-rs/commit/19cb52c078af14f58129a4111db8755265c95c70))
* **deps:** bump @maplibre/mlt from 1.1.12 to 1.2.0 ([#1402](https://github.com/vinayakkulkarni/tileserver-rs/issues/1402)) ([c52170c](https://github.com/vinayakkulkarni/tileserver-rs/commit/c52170c81749e1127e7ffcedaa30f6112c2d74d4))
* **deps:** bump @tanstack/ai from 0.44.1 to 0.48.0 ([#1411](https://github.com/vinayakkulkarni/tileserver-rs/issues/1411)) ([b2c8c18](https://github.com/vinayakkulkarni/tileserver-rs/commit/b2c8c182053382906b8dc852a8aaa44b29491de3))
* **deps:** bump @tanstack/ai-vue from 0.16.2 to 0.18.1 ([#1401](https://github.com/vinayakkulkarni/tileserver-rs/issues/1401)) ([f8836b1](https://github.com/vinayakkulkarni/tileserver-rs/commit/f8836b1137e92606b710771ca03377a889cad450))
* **deps:** bump @tanstack/query-db-collection from 1.2.4 to 1.2.7 ([#1408](https://github.com/vinayakkulkarni/tileserver-rs/issues/1408)) ([386e04a](https://github.com/vinayakkulkarni/tileserver-rs/commit/386e04a2a63490028655a7a25db2fff7d15937c1))
* **deps:** bump @tanstack/vue-db from 0.1.1 to 0.1.4 ([#1406](https://github.com/vinayakkulkarni/tileserver-rs/issues/1406)) ([f366d26](https://github.com/vinayakkulkarni/tileserver-rs/commit/f366d26822559f6ebad4e617443e63a027507248))
* **deps:** bump axum-test from 21.0.0 to 21.1.0 ([#1400](https://github.com/vinayakkulkarni/tileserver-rs/issues/1400)) ([0cfa813](https://github.com/vinayakkulkarni/tileserver-rs/commit/0cfa813d7e6a2270c37ff764fa2475d17d052db6))
* **deps:** bump cc from 1.4.2 to 1.4.3 ([#1388](https://github.com/vinayakkulkarni/tileserver-rs/issues/1388)) ([06f2f44](https://github.com/vinayakkulkarni/tileserver-rs/commit/06f2f4438611072e1083c77a8f22f1abf20b8603))
* **deps:** bump cc from 1.4.3 to 1.4.4 ([#1405](https://github.com/vinayakkulkarni/tileserver-rs/issues/1405)) ([4724434](https://github.com/vinayakkulkarni/tileserver-rs/commit/47244346c8ceecd31041e747ea1d868898eee018))
* **deps:** bump eslint from 10.8.1 to 10.9.0 ([#1412](https://github.com/vinayakkulkarni/tileserver-rs/issues/1412)) ([b854d2e](https://github.com/vinayakkulkarni/tileserver-rs/commit/b854d2eafab436675f8de4ebfb6ec98516ada620))
* **deps:** bump eslint-plugin-oxlint from 1.78.0 to 1.79.0 ([#1397](https://github.com/vinayakkulkarni/tileserver-rs/issues/1397)) ([7cd027f](https://github.com/vinayakkulkarni/tileserver-rs/commit/7cd027f81d03e9a58da083029e31d3efdd1a8024))
* **deps:** bump maplibre-gl from 6.3.0 to 6.4.0 ([#1391](https://github.com/vinayakkulkarni/tileserver-rs/issues/1391)) ([58b8c20](https://github.com/vinayakkulkarni/tileserver-rs/commit/58b8c20a4dc627ab375c2e6963cd99b1f63aa986))
* **deps:** bump maplibre-gl from 6.4.0 to 6.4.1 ([#1395](https://github.com/vinayakkulkarni/tileserver-rs/issues/1395)) ([0262825](https://github.com/vinayakkulkarni/tileserver-rs/commit/02628257608c112269e8147d313aba82ac5604ac))
* **deps:** bump maplibre-gl from 6.4.1 to 6.5.0 ([#1409](https://github.com/vinayakkulkarni/tileserver-rs/issues/1409)) ([e428922](https://github.com/vinayakkulkarni/tileserver-rs/commit/e428922b63e6134d860b4d256ac034294ee0a543))
* **deps:** bump mlt-core from 0.12.4 to 0.12.5 ([#1398](https://github.com/vinayakkulkarni/tileserver-rs/issues/1398)) ([a887d48](https://github.com/vinayakkulkarni/tileserver-rs/commit/a887d4833f62ab34e7e7d6b5269e4fe7216c393c))
* **deps:** bump motion-v from 2.3.0 to 2.4.0 ([#1390](https://github.com/vinayakkulkarni/tileserver-rs/issues/1390)) ([ca98c42](https://github.com/vinayakkulkarni/tileserver-rs/commit/ca98c42db46001caf87e0ac79c13e27e6648cbd2))
* **deps:** bump oxfmt from 0.63.0 to 0.64.0 ([#1403](https://github.com/vinayakkulkarni/tileserver-rs/issues/1403)) ([757a5d3](https://github.com/vinayakkulkarni/tileserver-rs/commit/757a5d3ea07e510a273ae83c8f8757dc7c6a2120))
* **deps:** bump oxlint from 1.78.0 to 1.79.0 ([#1410](https://github.com/vinayakkulkarni/tileserver-rs/issues/1410)) ([a81aeec](https://github.com/vinayakkulkarni/tileserver-rs/commit/a81aeec8727ab7d6cb4fed938637da016e459a1c))
* **deps:** bump pkg-config from 0.3.33 to 0.3.34 ([#1387](https://github.com/vinayakkulkarni/tileserver-rs/issues/1387)) ([5e7edf4](https://github.com/vinayakkulkarni/tileserver-rs/commit/5e7edf4127e89ab23dfeb072673b6d7aa75700fd))
* **deps:** bump rmcp from 3.1.2 to 3.1.3 ([#1393](https://github.com/vinayakkulkarni/tileserver-rs/issues/1393)) ([0ccb641](https://github.com/vinayakkulkarni/tileserver-rs/commit/0ccb6412272fb2f2a6d71f89ba2dd6a7a5d6ca69))
* **deps:** bump rmcp from 3.1.3 to 3.1.4 ([#1399](https://github.com/vinayakkulkarni/tileserver-rs/issues/1399)) ([8a4f680](https://github.com/vinayakkulkarni/tileserver-rs/commit/8a4f680a014137c9e536b6bd1b43db201bad1fab))
* **deps:** bump russh from 0.62.5 to 0.62.6 ([#1384](https://github.com/vinayakkulkarni/tileserver-rs/issues/1384)) ([3ae835b](https://github.com/vinayakkulkarni/tileserver-rs/commit/3ae835ba9a9f2f520d85f67d240fadefceeb6d87))
* **deps:** bump russh from 0.62.6 to 0.62.7 ([#1392](https://github.com/vinayakkulkarni/tileserver-rs/issues/1392)) ([ff5c733](https://github.com/vinayakkulkarni/tileserver-rs/commit/ff5c733868c47b9c5260943fc273915450f5ccc9))
* **deps:** bump russh from 0.62.7 to 0.63.0 ([#1407](https://github.com/vinayakkulkarni/tileserver-rs/issues/1407)) ([290b501](https://github.com/vinayakkulkarni/tileserver-rs/commit/290b501a848ce71cd048f3d062c1ab345afb7124))
* **deps:** bump uuid from 1.24.0 to 1.24.1 ([#1386](https://github.com/vinayakkulkarni/tileserver-rs/issues/1386)) ([620dd86](https://github.com/vinayakkulkarni/tileserver-rs/commit/620dd86f43b046b60221393259d17fbfe4202d6a))
* **deps:** bump uuid from 1.24.1 to 1.25.0 ([#1413](https://github.com/vinayakkulkarni/tileserver-rs/issues/1413)) ([35e0cdd](https://github.com/vinayakkulkarni/tileserver-rs/commit/35e0cdd594d998713c1831a11074620506adf5e0))
* **deps:** bump vue-tsc from 3.3.10 to 3.3.11 ([#1404](https://github.com/vinayakkulkarni/tileserver-rs/issues/1404)) ([ff1786d](https://github.com/vinayakkulkarni/tileserver-rs/commit/ff1786d8a2ab165743060703fadc3af61f884e50))
* **deps:** bump vue-tsc from 3.3.9 to 3.3.10 ([#1389](https://github.com/vinayakkulkarni/tileserver-rs/issues/1389)) ([916ca34](https://github.com/vinayakkulkarni/tileserver-rs/commit/916ca34ab0aa8c00bd9e1f0f8eea95c0d6fc2e80))
* **deps:** bump wrangler from 4.123.0 to 4.125.0 ([#1396](https://github.com/vinayakkulkarni/tileserver-rs/issues/1396)) ([7c3a7c7](https://github.com/vinayakkulkarni/tileserver-rs/commit/7c3a7c7f30b25b9c48256364808409f03b985753))
* **mcp:** mount admin OAuth routes when OAuth is disabled ([600abdf](https://github.com/vinayakkulkarni/tileserver-rs/commit/600abdfeaf0ddc1884d8382a5e46bd1ca7ea66b1))


### Miscellaneous

* **deps:** update npm and cargo dependencies ([6824ce9](https://github.com/vinayakkulkarni/tileserver-rs/commit/6824ce91d55183038fd2e217365dc7441f773510))
* sync lockfile version to 2.37.0 ([5588f68](https://github.com/vinayakkulkarni/tileserver-rs/commit/5588f6846ae06955b914f7992c6944a51d681f6e))

## [2.37.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.36.2...v2.37.0) (2026-08-14)


### Features

* **deps:** upgrade to maplibre-gl 6 ([2229404](https://github.com/vinayakkulkarni/tileserver-rs/commit/2229404a96ef855156cecf68cd3f997ed156a8b2))

## [2.36.2](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.36.1...v2.36.2) (2026-08-14)


### Miscellaneous

* **deps:** bump remaining catalogs to latest ([fc9dad4](https://github.com/vinayakkulkarni/tileserver-rs/commit/fc9dad42e600b1fafd9fc2b31af95a44a0d0000f))

## [2.36.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.36.0...v2.36.1) (2026-08-13)


### Bug Fixes

* **deps:** bump @comark/nuxt from 0.5.0 to 0.5.1 ([#1296](https://github.com/vinayakkulkarni/tileserver-rs/issues/1296)) ([caf69dd](https://github.com/vinayakkulkarni/tileserver-rs/commit/caf69dd9c8c84b7f3d0a7ce6e2abd8fec503f25a))
* **deps:** bump @commitlint/cli from 21.2.0 to 21.2.1 ([#1275](https://github.com/vinayakkulkarni/tileserver-rs/issues/1275)) ([ab23cf4](https://github.com/vinayakkulkarni/tileserver-rs/commit/ab23cf4300826de69875f808a2aa86f25f1e2314))
* **deps:** bump @iconify-json/simple-icons from 1.2.88 to 1.2.89 ([#1258](https://github.com/vinayakkulkarni/tileserver-rs/issues/1258)) ([f77b5a5](https://github.com/vinayakkulkarni/tileserver-rs/commit/f77b5a514023c524343b2117c2c8d35418942ffb))
* **deps:** bump @iconify-json/simple-icons from 1.2.89 to 1.2.90 ([#1293](https://github.com/vinayakkulkarni/tileserver-rs/issues/1293)) ([e874c83](https://github.com/vinayakkulkarni/tileserver-rs/commit/e874c8320f3353bc69d56768b4012de99c2fc406))
* **deps:** bump @iconify-json/simple-icons from 1.2.91 to 1.2.92 ([#1341](https://github.com/vinayakkulkarni/tileserver-rs/issues/1341)) ([ee49190](https://github.com/vinayakkulkarni/tileserver-rs/commit/ee491908121db86a78379ad7d01df01826d8bd81))
* **deps:** bump @lucide/vue from 1.23.0 to 1.24.0 ([#1287](https://github.com/vinayakkulkarni/tileserver-rs/issues/1287)) ([1df7dc0](https://github.com/vinayakkulkarni/tileserver-rs/commit/1df7dc045d0696a4aa1336f3b589c302975c6eb3))
* **deps:** bump @lucide/vue from 1.25.0 to 1.26.0 ([#1332](https://github.com/vinayakkulkarni/tileserver-rs/issues/1332)) ([9093b4b](https://github.com/vinayakkulkarni/tileserver-rs/commit/9093b4b86c433a445e806dab3e0029584d4856f7))
* **deps:** bump @lucide/vue from 1.26.0 to 1.27.0 ([#1352](https://github.com/vinayakkulkarni/tileserver-rs/issues/1352)) ([69b078a](https://github.com/vinayakkulkarni/tileserver-rs/commit/69b078aba659cbe78b25b568c7385ea2492aed42))
* **deps:** bump @nuxt/content from 3.15.1 to 3.15.2 ([#1335](https://github.com/vinayakkulkarni/tileserver-rs/issues/1335)) ([799cf85](https://github.com/vinayakkulkarni/tileserver-rs/commit/799cf85ab168a2f1d79a783f0c310e20e02c103f))
* **deps:** bump @tailwindcss/vite from 4.3.2 to 4.3.3 ([#1304](https://github.com/vinayakkulkarni/tileserver-rs/issues/1304)) ([25fd208](https://github.com/vinayakkulkarni/tileserver-rs/commit/25fd208a1efb3e0c7ad0aa46c8cf8546d6866814))
* **deps:** bump @tanstack/ai from 0.39.0 to 0.39.1 ([#1259](https://github.com/vinayakkulkarni/tileserver-rs/issues/1259)) ([c7e22c2](https://github.com/vinayakkulkarni/tileserver-rs/commit/c7e22c233e35fff86ebbeb8ee1e9fd77dff547b6))
* **deps:** bump @tanstack/ai from 0.39.1 to 0.40.0 ([#1267](https://github.com/vinayakkulkarni/tileserver-rs/issues/1267)) ([bf70a20](https://github.com/vinayakkulkarni/tileserver-rs/commit/bf70a20a965ec02392a2739b04ec0aa8848d9146))
* **deps:** bump @tanstack/ai from 0.40.0 to 0.41.0 ([#1310](https://github.com/vinayakkulkarni/tileserver-rs/issues/1310)) ([1a93345](https://github.com/vinayakkulkarni/tileserver-rs/commit/1a933456d32d41da857e4b7aa6583b8fa284e259))
* **deps:** bump @tanstack/ai-vue from 0.14.1 to 0.14.2 ([#1262](https://github.com/vinayakkulkarni/tileserver-rs/issues/1262)) ([f72f9a7](https://github.com/vinayakkulkarni/tileserver-rs/commit/f72f9a7daf1b13e6adca989ce209d31ab97d85a3))
* **deps:** bump @tanstack/ai-vue from 0.14.2 to 0.14.3 ([#1266](https://github.com/vinayakkulkarni/tileserver-rs/issues/1266)) ([947d4b8](https://github.com/vinayakkulkarni/tileserver-rs/commit/947d4b80cc1df614d4c2c84baba45c7d351118af))
* **deps:** bump @tanstack/ai-vue from 0.14.3 to 0.14.4 ([#1311](https://github.com/vinayakkulkarni/tileserver-rs/issues/1311)) ([c97a388](https://github.com/vinayakkulkarni/tileserver-rs/commit/c97a3885eefbff743c531d9ad33ea770b7e60b46))
* **deps:** bump @tanstack/query-db-collection from 1.0.46 to 1.0.47 ([#1280](https://github.com/vinayakkulkarni/tileserver-rs/issues/1280)) ([bd665dc](https://github.com/vinayakkulkarni/tileserver-rs/commit/bd665dc8d84ac34708c47b79c952db8c5b88171a))
* **deps:** bump @tanstack/query-db-collection from 1.0.47 to 1.1.0 ([#1305](https://github.com/vinayakkulkarni/tileserver-rs/issues/1305)) ([9a8b6ff](https://github.com/vinayakkulkarni/tileserver-rs/commit/9a8b6ff0cfc4d78d2298444de9c80195ed0a9c41))
* **deps:** bump @tanstack/query-db-collection from 1.1.0 to 1.2.0 ([#1325](https://github.com/vinayakkulkarni/tileserver-rs/issues/1325)) ([8ef7734](https://github.com/vinayakkulkarni/tileserver-rs/commit/8ef7734e9253b69f87dbb651175d11574eecb5c2))
* **deps:** bump @tanstack/query-db-collection from 1.2.0 to 1.2.1 ([#1348](https://github.com/vinayakkulkarni/tileserver-rs/issues/1348)) ([e355083](https://github.com/vinayakkulkarni/tileserver-rs/commit/e355083d99e39028a4029bbb9ae259ae02ae4037))
* **deps:** bump @tanstack/vue-db from 0.0.125 to 0.0.127 ([#1308](https://github.com/vinayakkulkarni/tileserver-rs/issues/1308)) ([fae182d](https://github.com/vinayakkulkarni/tileserver-rs/commit/fae182d78d9a2821970f48b0d0220bc9944648ea))
* **deps:** bump @types/node from 26.1.0 to 26.1.1 ([#1281](https://github.com/vinayakkulkarni/tileserver-rs/issues/1281)) ([1213509](https://github.com/vinayakkulkarni/tileserver-rs/commit/1213509c3dc6cd21994794428148d05d5911660d))
* **deps:** bump base64 from 0.22.1 to 0.23.0 ([#1336](https://github.com/vinayakkulkarni/tileserver-rs/issues/1336)) ([7ae4c63](https://github.com/vinayakkulkarni/tileserver-rs/commit/7ae4c63d18d2d36366af350acc61131f64b533b3))
* **deps:** bump base64 from 0.23.0 to 0.23.1 ([#1370](https://github.com/vinayakkulkarni/tileserver-rs/issues/1370)) ([bc75208](https://github.com/vinayakkulkarni/tileserver-rs/commit/bc75208041aa01fcc4451b8e0881c0925f21ae9a))
* **deps:** bump bytes from 1.12.0 to 1.12.1 ([#1283](https://github.com/vinayakkulkarni/tileserver-rs/issues/1283)) ([8c1fb44](https://github.com/vinayakkulkarni/tileserver-rs/commit/8c1fb4417202667873f1b44cdbbe512aac6cf294))
* **deps:** bump cc from 1.2.65 to 1.2.66 ([#1263](https://github.com/vinayakkulkarni/tileserver-rs/issues/1263)) ([80e7758](https://github.com/vinayakkulkarni/tileserver-rs/commit/80e775816d6d99e945880da54edec6f57d75b729))
* **deps:** bump cc from 1.2.66 to 1.2.67 ([#1290](https://github.com/vinayakkulkarni/tileserver-rs/issues/1290)) ([518950f](https://github.com/vinayakkulkarni/tileserver-rs/commit/518950f328cee58e0bb55876b9fd0281e4fa905e))
* **deps:** bump cc from 1.3.0 to 1.4.0 ([#1342](https://github.com/vinayakkulkarni/tileserver-rs/issues/1342)) ([2109473](https://github.com/vinayakkulkarni/tileserver-rs/commit/210947346c77dc60bc86cdc90c6b62add1948d0a))
* **deps:** bump cc from 1.4.0 to 1.4.1 ([#1373](https://github.com/vinayakkulkarni/tileserver-rs/issues/1373)) ([0282080](https://github.com/vinayakkulkarni/tileserver-rs/commit/0282080c50555b78d6e1b6ac520a2ce38783e69f))
* **deps:** bump clap from 4.6.1 to 4.6.2 ([#1299](https://github.com/vinayakkulkarni/tileserver-rs/issues/1299)) ([c6fb265](https://github.com/vinayakkulkarni/tileserver-rs/commit/c6fb26578df54ad6f0f806a38dc0b2277a98acd5))
* **deps:** bump clap from 4.6.3 to 4.6.4 ([#1326](https://github.com/vinayakkulkarni/tileserver-rs/issues/1326)) ([291b3e6](https://github.com/vinayakkulkarni/tileserver-rs/commit/291b3e6cfe32ca70326e8b90ed1586168a43d925))
* **deps:** bump clap from 4.6.4 to 4.6.5 ([#1365](https://github.com/vinayakkulkarni/tileserver-rs/issues/1365)) ([7a3ac08](https://github.com/vinayakkulkarni/tileserver-rs/commit/7a3ac08d2408d3c89d533807425cace28e820631))
* **deps:** bump cql2 from 0.5.6 to 0.5.7 ([#1354](https://github.com/vinayakkulkarni/tileserver-rs/issues/1354)) ([14c9265](https://github.com/vinayakkulkarni/tileserver-rs/commit/14c926584676cbf5055df98a25177a2c7a36b105))
* **deps:** bump crossbeam-channel from 0.5.15 to 0.5.16 ([#1269](https://github.com/vinayakkulkarni/tileserver-rs/issues/1269)) ([252ff8e](https://github.com/vinayakkulkarni/tileserver-rs/commit/252ff8e4be51c38121f6eb353a2e30c424164095))
* **deps:** bump duckdb from 1.10504.0 to 1.10505.0 ([#1329](https://github.com/vinayakkulkarni/tileserver-rs/issues/1329)) ([3c7ec2c](https://github.com/vinayakkulkarni/tileserver-rs/commit/3c7ec2cbb5129afe59352ce0a1a755ee254c0b59))
* **deps:** bump eslint from 10.6.0 to 10.7.0 ([#1289](https://github.com/vinayakkulkarni/tileserver-rs/issues/1289)) ([f7c784a](https://github.com/vinayakkulkarni/tileserver-rs/commit/f7c784af3166ac0e6a44bc4c2b543cc15a70cd72))
* **deps:** bump eslint from 10.7.0 to 10.8.0 ([#1347](https://github.com/vinayakkulkarni/tileserver-rs/issues/1347)) ([bd901df](https://github.com/vinayakkulkarni/tileserver-rs/commit/bd901df8d7716bf45971c551cd0a831e24e82924))
* **deps:** bump eslint-plugin-better-tailwindcss from 4.6.0 to 4.6.1 ([#1264](https://github.com/vinayakkulkarni/tileserver-rs/issues/1264)) ([490dcce](https://github.com/vinayakkulkarni/tileserver-rs/commit/490dcce9b516e597a5c7d5e9e29ace6bfdf6af5c))
* **deps:** bump eslint-plugin-oxlint from 1.72.0 to 1.73.0 ([#1274](https://github.com/vinayakkulkarni/tileserver-rs/issues/1274)) ([5706608](https://github.com/vinayakkulkarni/tileserver-rs/commit/57066080edc0679ee24d835edfcb9b181cae3241))
* **deps:** bump eslint-plugin-oxlint from 1.73.0 to 1.75.0 ([#1323](https://github.com/vinayakkulkarni/tileserver-rs/issues/1323)) ([6da7ced](https://github.com/vinayakkulkarni/tileserver-rs/commit/6da7ced4ea3a5d912270ac7d1b5294556ae526ef))
* **deps:** bump eslint-plugin-oxlint from 1.75.0 to 1.76.0 ([#1346](https://github.com/vinayakkulkarni/tileserver-rs/issues/1346)) ([25eb295](https://github.com/vinayakkulkarni/tileserver-rs/commit/25eb295fff9c8dae961b29212c77fd224266e198))
* **deps:** bump geo-types from 0.7.19 to 0.7.20 ([#1367](https://github.com/vinayakkulkarni/tileserver-rs/issues/1367)) ([15dc806](https://github.com/vinayakkulkarni/tileserver-rs/commit/15dc806d5027b15d024748abecc824f42305f081))
* **deps:** bump libc from 0.2.188 to 0.2.189 ([#1328](https://github.com/vinayakkulkarni/tileserver-rs/issues/1328)) ([aaaaade](https://github.com/vinayakkulkarni/tileserver-rs/commit/aaaaade6a4c3093d3e65065f294b90d1f5df3b43))
* **deps:** bump lint-staged from 17.1.0 to 17.2.0 ([#1333](https://github.com/vinayakkulkarni/tileserver-rs/issues/1333)) ([4b46d5d](https://github.com/vinayakkulkarni/tileserver-rs/commit/4b46d5d421ad79df4ae379030c6484b21e2d579f))
* **deps:** bump nuxt from 4.5.0 to 4.5.1 ([#1343](https://github.com/vinayakkulkarni/tileserver-rs/issues/1343)) ([e1a04d8](https://github.com/vinayakkulkarni/tileserver-rs/commit/e1a04d8b806146ea9d1b6971d8a52714c5e65971))
* **deps:** bump object_store from 0.14.0 to 0.14.1 ([#1301](https://github.com/vinayakkulkarni/tileserver-rs/issues/1301)) ([483117b](https://github.com/vinayakkulkarni/tileserver-rs/commit/483117b427d2f1c81ea18240928f0c0fa1601c6c))
* **deps:** bump oxfmt from 0.57.0 to 0.58.0 ([#1271](https://github.com/vinayakkulkarni/tileserver-rs/issues/1271)) ([26af8ae](https://github.com/vinayakkulkarni/tileserver-rs/commit/26af8aef6a230ee6d5964182250760943840ea1e))
* **deps:** bump oxfmt from 0.58.0 to 0.59.0 ([#1295](https://github.com/vinayakkulkarni/tileserver-rs/issues/1295)) ([d4e5adf](https://github.com/vinayakkulkarni/tileserver-rs/commit/d4e5adf3ec311b120c2dd6b11bd3316e25c1ab36))
* **deps:** bump oxfmt from 0.59.0 to 0.60.0 ([#1324](https://github.com/vinayakkulkarni/tileserver-rs/issues/1324)) ([dc74ca2](https://github.com/vinayakkulkarni/tileserver-rs/commit/dc74ca24cafab20958842f8d85133848478c0662))
* **deps:** bump oxfmt from 0.60.0 to 0.61.0 ([#1344](https://github.com/vinayakkulkarni/tileserver-rs/issues/1344)) ([e3abdea](https://github.com/vinayakkulkarni/tileserver-rs/commit/e3abdea1b90329af77f547396e04227f3982476b))
* **deps:** bump oxlint from 1.72.0 to 1.73.0 ([#1272](https://github.com/vinayakkulkarni/tileserver-rs/issues/1272)) ([616ce69](https://github.com/vinayakkulkarni/tileserver-rs/commit/616ce690d20527ddd06758f335e40a8e0a8f31a2))
* **deps:** bump oxlint from 1.74.0 to 1.75.0 ([#1331](https://github.com/vinayakkulkarni/tileserver-rs/issues/1331)) ([c8d87ff](https://github.com/vinayakkulkarni/tileserver-rs/commit/c8d87ff678209ee1d18e659483adffb907ddaa93))
* **deps:** bump oxlint from 1.75.0 to 1.76.0 ([#1357](https://github.com/vinayakkulkarni/tileserver-rs/issues/1357)) ([723f3bc](https://github.com/vinayakkulkarni/tileserver-rs/commit/723f3bc0efb1e32640f5578c767d9e8b3741ae49))
* **deps:** bump parquet from 59.0.0 to 59.1.0 in the arrow group ([#1277](https://github.com/vinayakkulkarni/tileserver-rs/issues/1277)) ([0e4a2d7](https://github.com/vinayakkulkarni/tileserver-rs/commit/0e4a2d790472eff166613efc19b3d18580c48b47))
* **deps:** bump pmtiles from 0.23.0 to 0.23.1 ([#1291](https://github.com/vinayakkulkarni/tileserver-rs/issues/1291)) ([5ffec9c](https://github.com/vinayakkulkarni/tileserver-rs/commit/5ffec9c67c63c7315955a05718ae0bafe32ef7bb))
* **deps:** bump regex from 1.12.4 to 1.13.0 ([#1286](https://github.com/vinayakkulkarni/tileserver-rs/issues/1286)) ([2d32a8a](https://github.com/vinayakkulkarni/tileserver-rs/commit/2d32a8a33607725c5f3e5ead7cd436f792971eb7))
* **deps:** bump regex from 1.13.0 to 1.13.1 ([#1302](https://github.com/vinayakkulkarni/tileserver-rs/issues/1302)) ([60b9cee](https://github.com/vinayakkulkarni/tileserver-rs/commit/60b9ceed5ae1caf4ab6848b537a7f703352aee6a))
* **deps:** bump rmcp from 2.1.0 to 2.2.0 ([#1282](https://github.com/vinayakkulkarni/tileserver-rs/issues/1282)) ([56479da](https://github.com/vinayakkulkarni/tileserver-rs/commit/56479dab28cf413528777d1903d2ed0cfe1d032b))
* **deps:** bump russh from 0.61.2 to 0.62.2 ([#1268](https://github.com/vinayakkulkarni/tileserver-rs/issues/1268)) ([b2010ec](https://github.com/vinayakkulkarni/tileserver-rs/commit/b2010ec4aaaf58a501d53e2d8343a5fd41846d6b))
* **deps:** bump russh from 0.62.3 to 0.62.4 ([#1330](https://github.com/vinayakkulkarni/tileserver-rs/issues/1330)) ([bb95383](https://github.com/vinayakkulkarni/tileserver-rs/commit/bb9538356ada98d614374dcc222decf6f6cc5bef))
* **deps:** bump russh from 0.62.4 to 0.62.5 ([#1361](https://github.com/vinayakkulkarni/tileserver-rs/issues/1361)) ([2c1868b](https://github.com/vinayakkulkarni/tileserver-rs/commit/2c1868beaccf70063616961bf6110ee3b2a1d5c9))
* **deps:** bump russh-sftp from 2.3.0 to 2.4.0 ([#1368](https://github.com/vinayakkulkarni/tileserver-rs/issues/1368)) ([59dbbef](https://github.com/vinayakkulkarni/tileserver-rs/commit/59dbbefff2354a653e9953805280c914a190cdd7))
* **deps:** bump rust-embed from 8.11.0 to 8.12.0 ([#1279](https://github.com/vinayakkulkarni/tileserver-rs/issues/1279)) ([cf92911](https://github.com/vinayakkulkarni/tileserver-rs/commit/cf9291116aa1b0733798cedb84ee846ba469bd00))
* **deps:** bump schemars from 1.2.1 to 1.2.2 ([#1345](https://github.com/vinayakkulkarni/tileserver-rs/issues/1345)) ([31cbff5](https://github.com/vinayakkulkarni/tileserver-rs/commit/31cbff5b60e9ef2c1e19eedee7cac75ecf9c58ae))
* **deps:** bump shadcn-nuxt from 2.7.4 to 2.8.0 ([#1298](https://github.com/vinayakkulkarni/tileserver-rs/issues/1298)) ([c575af2](https://github.com/vinayakkulkarni/tileserver-rs/commit/c575af243fc7587ad8c76b7b23812fd0259cb99d))
* **deps:** bump stac from 0.17.2 to 0.17.3 ([#1363](https://github.com/vinayakkulkarni/tileserver-rs/issues/1363)) ([42b1fb1](https://github.com/vinayakkulkarni/tileserver-rs/commit/42b1fb11456595a945b1c3b4897973c63da1413a))
* **deps:** bump stac from 0.17.3 to 0.17.4 ([#1375](https://github.com/vinayakkulkarni/tileserver-rs/issues/1375)) ([6e645a4](https://github.com/vinayakkulkarni/tileserver-rs/commit/6e645a46c9d729f65dd5d7770bb53535d33787b0))
* **deps:** bump tailwindcss from 4.3.2 to 4.3.3 ([#1309](https://github.com/vinayakkulkarni/tileserver-rs/issues/1309)) ([0a02bbb](https://github.com/vinayakkulkarni/tileserver-rs/commit/0a02bbbe53707df806cc9eb849fde649288d7a33))
* **deps:** bump the arrow group with 2 updates ([#1369](https://github.com/vinayakkulkarni/tileserver-rs/issues/1369)) ([5af8681](https://github.com/vinayakkulkarni/tileserver-rs/commit/5af86815f7af5128c039625ba918cabc66b2c6cb))
* **deps:** bump the arrow group with 3 updates ([#1273](https://github.com/vinayakkulkarni/tileserver-rs/issues/1273)) ([f31858b](https://github.com/vinayakkulkarni/tileserver-rs/commit/f31858b2dda42f16526cf261c513711e4d34b596))
* **deps:** bump thiserror from 2.0.19 to 2.0.20 ([#1376](https://github.com/vinayakkulkarni/tileserver-rs/issues/1376)) ([2563caa](https://github.com/vinayakkulkarni/tileserver-rs/commit/2563caa666aa67bfe95895020fa949fd1a615968))
* **deps:** bump tokio from 1.52.3 to 1.52.4 ([#1306](https://github.com/vinayakkulkarni/tileserver-rs/issues/1306)) ([d38018e](https://github.com/vinayakkulkarni/tileserver-rs/commit/d38018ee446c8285533cf4b131ae5e5e690843e0))
* **deps:** bump toml from 1.1.2+spec-1.1.0 to 1.1.3+spec-1.1.0 ([#1297](https://github.com/vinayakkulkarni/tileserver-rs/issues/1297)) ([8967758](https://github.com/vinayakkulkarni/tileserver-rs/commit/8967758710dd2cd2f4913da474042fef0de142b3))
* **deps:** bump toml from 1.1.3+spec-1.1.0 to 1.1.4+spec-1.1.0 ([#1349](https://github.com/vinayakkulkarni/tileserver-rs/issues/1349)) ([8ed5c33](https://github.com/vinayakkulkarni/tileserver-rs/commit/8ed5c3318c9cb41418295adfc79c1e75e78a144b))
* **deps:** bump uuid from 1.23.4 to 1.23.5 ([#1292](https://github.com/vinayakkulkarni/tileserver-rs/issues/1292)) ([10176b5](https://github.com/vinayakkulkarni/tileserver-rs/commit/10176b52fbea6e37d2dd6fcd1e9fb7bf51bc5283))
* **deps:** bump uuid from 1.23.5 to 1.24.0 ([#1303](https://github.com/vinayakkulkarni/tileserver-rs/issues/1303)) ([58fb826](https://github.com/vinayakkulkarni/tileserver-rs/commit/58fb826b93b7f0cadae1f5c4363d0db082e36d74))
* **deps:** bump vite from 8.1.3 to 8.1.4 ([#1285](https://github.com/vinayakkulkarni/tileserver-rs/issues/1285)) ([cc876ee](https://github.com/vinayakkulkarni/tileserver-rs/commit/cc876ee65d52a896242f5d6d93e23ef7fc66c1e5))
* **deps:** bump vue from 3.5.39 to 3.5.40 ([#1307](https://github.com/vinayakkulkarni/tileserver-rs/issues/1307)) ([f6d24e7](https://github.com/vinayakkulkarni/tileserver-rs/commit/f6d24e768ac16fe331fad9f2bcae2e4dbac3e977))
* **deps:** bump vue-tsc from 3.3.6 to 3.3.7 ([#1278](https://github.com/vinayakkulkarni/tileserver-rs/issues/1278)) ([a927907](https://github.com/vinayakkulkarni/tileserver-rs/commit/a927907790a5f30a33d0996f7e39aa04bb8a6368))
* **deps:** bump vue-tsc from 3.3.7 to 3.3.8 ([#1327](https://github.com/vinayakkulkarni/tileserver-rs/issues/1327)) ([41049df](https://github.com/vinayakkulkarni/tileserver-rs/commit/41049dfeb7cf024e768a404eb2ea8f9764496fff))
* **deps:** bump wrangler from 4.107.0 to 4.108.0 ([#1270](https://github.com/vinayakkulkarni/tileserver-rs/issues/1270)) ([027c04f](https://github.com/vinayakkulkarni/tileserver-rs/commit/027c04f7db296a0dd7d88e07fffbadff618bca44))
* **deps:** bump wrangler from 4.108.0 to 4.110.0 ([#1284](https://github.com/vinayakkulkarni/tileserver-rs/issues/1284)) ([829376a](https://github.com/vinayakkulkarni/tileserver-rs/commit/829376a97a20dfbc4de97698687b60ea01ccd328))
* **deps:** bump wrangler from 4.110.0 to 4.111.0 ([#1300](https://github.com/vinayakkulkarni/tileserver-rs/issues/1300)) ([7392035](https://github.com/vinayakkulkarni/tileserver-rs/commit/7392035181e03b565901d18b306f5a1fcd61b28a))
* **deps:** bump wrangler from 4.112.0 to 4.113.0 ([#1317](https://github.com/vinayakkulkarni/tileserver-rs/issues/1317)) ([cce40d1](https://github.com/vinayakkulkarni/tileserver-rs/commit/cce40d18021eb2b0fd79e9873eba70a6640d3290))
* **deps:** bump wrangler from 4.113.0 to 4.114.0 ([#1339](https://github.com/vinayakkulkarni/tileserver-rs/issues/1339)) ([8e82ba7](https://github.com/vinayakkulkarni/tileserver-rs/commit/8e82ba78e5fe8055b33c01b862c1da2d30877d04))
* **deps:** bump wrangler from 4.114.0 to 4.115.0 ([#1355](https://github.com/vinayakkulkarni/tileserver-rs/issues/1355)) ([882d8b1](https://github.com/vinayakkulkarni/tileserver-rs/commit/882d8b13e0dfdd666d05c243b084fb67144b4e1b))
* **doctor:** silence false-positive design & dead-code warnings ([761f8ac](https://github.com/vinayakkulkarni/tileserver-rs/commit/761f8acbd6087fd4c25e377f8b9c98ec38a6af09))
* **mcp:** migrate handler return types for rmcp 3.1.2 ([8e078c7](https://github.com/vinayakkulkarni/tileserver-rs/commit/8e078c724a80c327b08efec5a7ab14ab0652f5d4))


### Documentation

* add updated vue/nuxt skills ([b2d4831](https://github.com/vinayakkulkarni/tileserver-rs/commit/b2d4831704119d823cdce5a5c271de2012d86114))


### Miscellaneous

* bump npm package dependencies ✨ ([0482dc5](https://github.com/vinayakkulkarni/tileserver-rs/commit/0482dc5765431a9ee453b4efe587cdb06dddfb21))
* **deps:** bump cargo dependencies to latest registry versions ([a533998](https://github.com/vinayakkulkarni/tileserver-rs/commit/a533998beb86924ccbcf3980bfbbad0c23049a5d))
* **deps:** bump cargo dependencies to latest registry versions ([5171818](https://github.com/vinayakkulkarni/tileserver-rs/commit/5171818a74a2c2590f44501c77e085d0a0ab7eb1))
* **deps:** bump npm catalog + workflow actions to latest ([be62eeb](https://github.com/vinayakkulkarni/tileserver-rs/commit/be62eeb46ac7060f88f0355ac7f8f0828cbe019d))
* **deps:** bump pnpm to 11.15.1 ([dc749f3](https://github.com/vinayakkulkarni/tileserver-rs/commit/dc749f3e47be92df678a11e5ed62f0c5206b1db7))
* **deps:** upgrade nuxt to 4.5.0 ([2cb08c2](https://github.com/vinayakkulkarni/tileserver-rs/commit/2cb08c2c99d2cf938b95d184103659a685cd1021))
* **deps:** upgrade nuxt to 4.5.0 ([6d09de7](https://github.com/vinayakkulkarni/tileserver-rs/commit/6d09de7e4c9ed503663be480e4a8c02a23eb4701))
* ignore .agents directory in doctor.config ([564dbf4](https://github.com/vinayakkulkarni/tileserver-rs/commit/564dbf4ec03762a9179826aaac6b5542a1e47936))
* ignore .cortexkit local index cache ([edc8460](https://github.com/vinayakkulkarni/tileserver-rs/commit/edc8460234cf233c97e9664dba45d4daed401caf))
* ignore wrangler pages local state dirs ([62e1214](https://github.com/vinayakkulkarni/tileserver-rs/commit/62e12141e5923c875ac1a5637beea9c65fbd7a66))
* remove deprecated packages ([3fc9d1f](https://github.com/vinayakkulkarni/tileserver-rs/commit/3fc9d1f3ca62a132ebef741940033096d2fa5625))

## [2.36.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.35.0...v2.36.0) (2026-07-04)


### Features

* **mcp:** wire [mcp.oauth].store_path to the SQLite persistence store ([#1255](https://github.com/vinayakkulkarni/tileserver-rs/issues/1255)) ([e15eece](https://github.com/vinayakkulkarni/tileserver-rs/commit/e15eecec16132b63ffe822162236ec2292f1e763))

## [2.35.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.34.1...v2.35.0) (2026-07-04)


### Features

* auto-generated styles for vector sources + composite tile endpoint ([#1244](https://github.com/vinayakkulkarni/tileserver-rs/issues/1244)) ([8235b40](https://github.com/vinayakkulkarni/tileserver-rs/commit/8235b40cd6f011c6b91a471523cfdd3485f745d4))
* **embed:** embeddable iframe maps and opengraph image endpoints ([#1242](https://github.com/vinayakkulkarni/tileserver-rs/issues/1242)) ([b38188a](https://github.com/vinayakkulkarni/tileserver-rs/commit/b38188add278a8608e1219c38b6f22f92ab83561))
* **sources:** sftp pmtiles source backend via russh-sftp ([#1243](https://github.com/vinayakkulkarni/tileserver-rs/issues/1243)) ([c218f5e](https://github.com/vinayakkulkarni/tileserver-rs/commit/c218f5edc11d9c73e41b03a031b8cf20882d0bb6))


### Bug Fixes

* **deps:** bump @comark/nuxt from 0.4.0 to 0.5.0 ([#1251](https://github.com/vinayakkulkarni/tileserver-rs/issues/1251)) ([c8c0805](https://github.com/vinayakkulkarni/tileserver-rs/commit/c8c08051c0928b7c8b3462c242adef98423e1928))
* **deps:** bump @lucide/vue from 1.22.0 to 1.23.0 ([#1239](https://github.com/vinayakkulkarni/tileserver-rs/issues/1239)) ([5177a9e](https://github.com/vinayakkulkarni/tileserver-rs/commit/5177a9e56e358cc0a4efaafe12ad749846a211ed))
* **deps:** bump @nuxt/content from 3.14.0 to 3.15.0 ([#1245](https://github.com/vinayakkulkarni/tileserver-rs/issues/1245)) ([1142fab](https://github.com/vinayakkulkarni/tileserver-rs/commit/1142faba297485e3d887ad490761fa3753ff195c))
* **deps:** bump @nuxt/icon from 2.2.5 to 2.3.1 ([#1252](https://github.com/vinayakkulkarni/tileserver-rs/issues/1252)) ([09bf381](https://github.com/vinayakkulkarni/tileserver-rs/commit/09bf381d9948844ce51b767f0597a817b8f4f1af))
* **deps:** bump @tanstack/ai-vue from 0.14.0 to 0.14.1 ([#1241](https://github.com/vinayakkulkarni/tileserver-rs/issues/1241)) ([4d9da97](https://github.com/vinayakkulkarni/tileserver-rs/commit/4d9da97c908ebe772d9aa7e14c303d5970b0b37e))
* **deps:** bump @tanstack/query-db-collection from 1.0.45 to 1.0.46 ([#1249](https://github.com/vinayakkulkarni/tileserver-rs/issues/1249)) ([90124dc](https://github.com/vinayakkulkarni/tileserver-rs/commit/90124dccd64b87eb9b2b156fb7e2963414ff3307))
* **deps:** bump @tanstack/vue-db from 0.0.124 to 0.0.125 ([#1248](https://github.com/vinayakkulkarni/tileserver-rs/issues/1248)) ([c5df58e](https://github.com/vinayakkulkarni/tileserver-rs/commit/c5df58efa4411045038de2193e8bfaeb7d146c18))
* **deps:** bump @types/node from 26.0.1 to 26.1.0 ([#1235](https://github.com/vinayakkulkarni/tileserver-rs/issues/1235)) ([8e13a93](https://github.com/vinayakkulkarni/tileserver-rs/commit/8e13a937438333d32a6e349a02108d41532ea634))
* **deps:** bump mlt-core from 0.12.2 to 0.12.3 ([#1237](https://github.com/vinayakkulkarni/tileserver-rs/issues/1237)) ([feb87c3](https://github.com/vinayakkulkarni/tileserver-rs/commit/feb87c3ce4f8c591272225fd69dc80789b60b812))
* **deps:** bump rmcp from 2.0.0 to 2.1.0 ([#1246](https://github.com/vinayakkulkarni/tileserver-rs/issues/1246)) ([1c5bf1e](https://github.com/vinayakkulkarni/tileserver-rs/commit/1c5bf1e9b91800d2125532cba57ffb2c98799eec))
* **deps:** bump vite from 8.1.2 to 8.1.3 ([#1247](https://github.com/vinayakkulkarni/tileserver-rs/issues/1247)) ([1d893dd](https://github.com/vinayakkulkarni/tileserver-rs/commit/1d893dd0a90349d9caab026745c47c4fd6d37a9d))
* **deps:** bump vue-tsc from 3.3.5 to 3.3.6 ([#1236](https://github.com/vinayakkulkarni/tileserver-rs/issues/1236)) ([d03640c](https://github.com/vinayakkulkarni/tileserver-rs/commit/d03640ca3a22ff65af8bfa3d3006dad7998037cb))
* **deps:** bump wrangler from 4.105.0 to 4.106.0 ([#1240](https://github.com/vinayakkulkarni/tileserver-rs/issues/1240)) ([3fa3411](https://github.com/vinayakkulkarni/tileserver-rs/commit/3fa3411b8791bf3ac94a1b29fc836248a377eec1))
* **deps:** bump wrangler from 4.106.0 to 4.107.0 ([#1250](https://github.com/vinayakkulkarni/tileserver-rs/issues/1250)) ([b860e72](https://github.com/vinayakkulkarni/tileserver-rs/commit/b860e72f46cc371e9091bdd65ad515463d47dd44))


### Documentation

* complete coverage for sftp, embed/og, composite + style-autogen features ([40825eb](https://github.com/vinayakkulkarni/tileserver-rs/commit/40825ebfa8167450c3487c55e03f52659f98ceb5))

## [2.34.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.34.0...v2.34.1) (2026-07-01)


### Bug Fixes

* **client:** condense desktop hero band to reclaim viewport ([#1232](https://github.com/vinayakkulkarni/tileserver-rs/issues/1232)) ([0d3c8b1](https://github.com/vinayakkulkarni/tileserver-rs/commit/0d3c8b1d806769806e7eef9aa6b4c1d6f8b194bd))

## [2.34.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.33.5...v2.34.0) (2026-07-01)


### Features

* **dem:** add DEM tile encoding with Terrarium and Mapbox-RGB — closes [#1008](https://github.com/vinayakkulkarni/tileserver-rs/issues/1008) ([#1220](https://github.com/vinayakkulkarni/tileserver-rs/issues/1220)) ([9e032d2](https://github.com/vinayakkulkarni/tileserver-rs/commit/9e032d2a96d9540caca829b6f764a5544d8910db))
* **dem:** add SourceType::Dem + DemEncoding enum + SourceConfig fields for DEM sources ([4592311](https://github.com/vinayakkulkarni/tileserver-rs/commit/4592311faafd25453369164bff92d9b666b086bf))
* **dem:** add SourceType::Dem + DemEncoding enum + SourceConfig fields for DEM sources ([35b16b2](https://github.com/vinayakkulkarni/tileserver-rs/commit/35b16b24c7312bcc006f5827aa6f20fd6887d007))
* **dem:** implement DemSource with Terrarium + Mapbox-RGB encoders ([aa0114c](https://github.com/vinayakkulkarni/tileserver-rs/commit/aa0114c10d0ff6a01fd719e40226ac08f574ce81))
* **dem:** register DEM in config_schema (source types + field metadata) ([3e14e3c](https://github.com/vinayakkulkarni/tileserver-rs/commit/3e14e3c44d1728036d5923a6ccfd73844b54e595))


### Bug Fixes

* **dem:** extend SourceConfig initializers with new dem cfg-gated fields ([cfc6326](https://github.com/vinayakkulkarni/tileserver-rs/commit/cfc6326af88126a740cd161500e236db191c91df))
* **deps:** bump @commitlint/cli from 21.1.0 to 21.2.0 ([#1229](https://github.com/vinayakkulkarni/tileserver-rs/issues/1229)) ([97ebf5b](https://github.com/vinayakkulkarni/tileserver-rs/commit/97ebf5b19cdf2548e363209349b9f46fb77014d6))
* **deps:** bump @commitlint/config-conventional from 21.1.0 to 21.2.0 ([#1228](https://github.com/vinayakkulkarni/tileserver-rs/issues/1228)) ([68b50c5](https://github.com/vinayakkulkarni/tileserver-rs/commit/68b50c58fba6258271995991f7cfdd2059dc02f6))
* **deps:** bump @iconify-json/simple-icons from 1.2.87 to 1.2.88 ([#1218](https://github.com/vinayakkulkarni/tileserver-rs/issues/1218)) ([c19ab6c](https://github.com/vinayakkulkarni/tileserver-rs/commit/c19ab6c3c4cc9f0eb016686fc5b8b139da144954))
* **deps:** bump @lucide/vue from 1.21.0 to 1.22.0 ([#1219](https://github.com/vinayakkulkarni/tileserver-rs/issues/1219)) ([80aaeb2](https://github.com/vinayakkulkarni/tileserver-rs/commit/80aaeb2aebe58d0473caad29e9423329f6b99237))
* **deps:** bump @nuxt/icon from 2.2.3 to 2.2.4 ([#1207](https://github.com/vinayakkulkarni/tileserver-rs/issues/1207)) ([4bf0ddb](https://github.com/vinayakkulkarni/tileserver-rs/commit/4bf0ddb3813097c038d4009f31a4f03a05fb8249))
* **deps:** bump @nuxt/icon from 2.2.4 to 2.2.5 ([#1216](https://github.com/vinayakkulkarni/tileserver-rs/issues/1216)) ([9e127df](https://github.com/vinayakkulkarni/tileserver-rs/commit/9e127df2617097600c90700525a01963d148a20c))
* **deps:** bump @tailwindcss/vite from 4.3.1 to 4.3.2 ([#1217](https://github.com/vinayakkulkarni/tileserver-rs/issues/1217)) ([4096bef](https://github.com/vinayakkulkarni/tileserver-rs/commit/4096beff242da8af1a4334d7c0aee764fa466778))
* **deps:** bump @tanstack/ai from 0.34.0 to 0.38.0 ([#1210](https://github.com/vinayakkulkarni/tileserver-rs/issues/1210)) ([75fd691](https://github.com/vinayakkulkarni/tileserver-rs/commit/75fd691872ac44f4b3340b474dca9176e03643b7))
* **deps:** bump @tanstack/ai from 0.38.0 to 0.39.0 ([#1224](https://github.com/vinayakkulkarni/tileserver-rs/issues/1224)) ([2e84532](https://github.com/vinayakkulkarni/tileserver-rs/commit/2e84532b1ecf38753bde50d4e0fb5265a244820d))
* **deps:** bump @tanstack/ai-vue from 0.13.11 to 0.14.0 ([#1215](https://github.com/vinayakkulkarni/tileserver-rs/issues/1215)) ([c53a5f6](https://github.com/vinayakkulkarni/tileserver-rs/commit/c53a5f6285abd09b7c88b3ea348d74d0ba3094ca))
* **deps:** bump @tanstack/query-db-collection from 1.0.41 to 1.0.44 ([#1204](https://github.com/vinayakkulkarni/tileserver-rs/issues/1204)) ([d521764](https://github.com/vinayakkulkarni/tileserver-rs/commit/d52176498ca94dc780cd4e0e1f2a99892562c4cc))
* **deps:** bump @tanstack/query-db-collection from 1.0.44 to 1.0.45 ([#1223](https://github.com/vinayakkulkarni/tileserver-rs/issues/1223)) ([6c62952](https://github.com/vinayakkulkarni/tileserver-rs/commit/6c62952e2d579dabcd84e85bf03a6681e77b2120))
* **deps:** bump @tanstack/vue-db from 0.0.120 to 0.0.123 ([#1202](https://github.com/vinayakkulkarni/tileserver-rs/issues/1202)) ([5701468](https://github.com/vinayakkulkarni/tileserver-rs/commit/57014683c92a8fe8f371fbb1dae8649e5159230d))
* **deps:** bump @tanstack/vue-db from 0.0.123 to 0.0.124 ([#1225](https://github.com/vinayakkulkarni/tileserver-rs/issues/1225)) ([adcd479](https://github.com/vinayakkulkarni/tileserver-rs/commit/adcd479047a971b4213a51800b06f01e73dc0705))
* **deps:** bump @tanstack/vue-query from 5.101.1 to 5.101.2 ([#1201](https://github.com/vinayakkulkarni/tileserver-rs/issues/1201)) ([13f29ca](https://github.com/vinayakkulkarni/tileserver-rs/commit/13f29ca6b2081db3f98fd0a3784a25d2c43cb974))
* **deps:** bump @types/node from 26.0.0 to 26.0.1 ([#1205](https://github.com/vinayakkulkarni/tileserver-rs/issues/1205)) ([d99e761](https://github.com/vinayakkulkarni/tileserver-rs/commit/d99e761e23c39b92c4e42f649a5628ed801d4d6f))
* **deps:** bump anyhow from 1.0.102 to 1.0.103 ([#1196](https://github.com/vinayakkulkarni/tileserver-rs/issues/1196)) ([3aca72b](https://github.com/vinayakkulkarni/tileserver-rs/commit/3aca72b44526999a803db88151c9523d409ca4cf))
* **deps:** bump arc-swap from 1.9.1 to 1.9.2 ([#1206](https://github.com/vinayakkulkarni/tileserver-rs/issues/1206)) ([8d7f132](https://github.com/vinayakkulkarni/tileserver-rs/commit/8d7f132b372b32f3ffff1e6b930cd3d29d44b4f2))
* **deps:** bump axum-test from 20.1.0 to 21.0.0 ([#1199](https://github.com/vinayakkulkarni/tileserver-rs/issues/1199)) ([367cc16](https://github.com/vinayakkulkarni/tileserver-rs/commit/367cc168282d8373642d4de581eb80aed30eaaee))
* **deps:** bump eslint from 10.5.0 to 10.6.0 ([#1208](https://github.com/vinayakkulkarni/tileserver-rs/issues/1208)) ([969f8e4](https://github.com/vinayakkulkarni/tileserver-rs/commit/969f8e461543ff2fb57c99443423a6681ca60fcc))
* **deps:** bump eslint-plugin-oxlint from 1.71.0 to 1.72.0 ([#1227](https://github.com/vinayakkulkarni/tileserver-rs/issues/1227)) ([ac7e700](https://github.com/vinayakkulkarni/tileserver-rs/commit/ac7e700c025388fb7882ebe39ffc1d12a3d3ea50))
* **deps:** bump mlt-core from 0.12.1 to 0.12.2 ([#1211](https://github.com/vinayakkulkarni/tileserver-rs/issues/1211)) ([62369e4](https://github.com/vinayakkulkarni/tileserver-rs/commit/62369e48060d2a18400fe8bf94ba0172567cd6e4))
* **deps:** bump opentelemetry-semantic-conventions ([#1203](https://github.com/vinayakkulkarni/tileserver-rs/issues/1203)) ([b237ad5](https://github.com/vinayakkulkarni/tileserver-rs/commit/b237ad5be1b7f9525b28e1f02e1b785c1c358d95))
* **deps:** bump oxfmt from 0.56.0 to 0.57.0 ([#1221](https://github.com/vinayakkulkarni/tileserver-rs/issues/1221)) ([9128c15](https://github.com/vinayakkulkarni/tileserver-rs/commit/9128c15c75859ba0a96c301c487d6b2ea441e658))
* **deps:** bump oxlint from 1.71.0 to 1.72.0 ([#1226](https://github.com/vinayakkulkarni/tileserver-rs/issues/1226)) ([1b48f58](https://github.com/vinayakkulkarni/tileserver-rs/commit/1b48f58da25cb3ede2a1917913b4c7abec09ba23))
* **deps:** bump reka-ui from 2.10.0 to 2.10.1 ([#1200](https://github.com/vinayakkulkarni/tileserver-rs/issues/1200)) ([09b45ad](https://github.com/vinayakkulkarni/tileserver-rs/commit/09b45ad26a9e4f24ba16f22eb2d8de9ee2de1e10))
* **deps:** bump stac from 0.17.1 to 0.17.2 ([#1197](https://github.com/vinayakkulkarni/tileserver-rs/issues/1197)) ([3ff49fe](https://github.com/vinayakkulkarni/tileserver-rs/commit/3ff49fe6b264acc932be9054669403931684bf29))
* **deps:** bump tailwindcss from 4.3.1 to 4.3.2 ([#1214](https://github.com/vinayakkulkarni/tileserver-rs/issues/1214)) ([a21b5a6](https://github.com/vinayakkulkarni/tileserver-rs/commit/a21b5a68b6be7cea293ccdfec6961e29ebf0a172))
* **deps:** bump uuid from 1.23.3 to 1.23.4 ([#1194](https://github.com/vinayakkulkarni/tileserver-rs/issues/1194)) ([4b1a51c](https://github.com/vinayakkulkarni/tileserver-rs/commit/4b1a51c1f862196f31cc04337c1ad9b9a6726da8))
* **deps:** bump vite from 8.1.0 to 8.1.2 ([#1222](https://github.com/vinayakkulkarni/tileserver-rs/issues/1222)) ([a744d79](https://github.com/vinayakkulkarni/tileserver-rs/commit/a744d79738c77f367fa45adaaf6af6d448fb10e2))
* **deps:** bump vue from 3.5.38 to 3.5.39 ([#1209](https://github.com/vinayakkulkarni/tileserver-rs/issues/1209)) ([95d9576](https://github.com/vinayakkulkarni/tileserver-rs/commit/95d95768db3630496590830496c77c18c2bd3767))
* **deps:** bump wrangler from 4.104.0 to 4.105.0 ([#1212](https://github.com/vinayakkulkarni/tileserver-rs/issues/1212)) ([7f5b1d5](https://github.com/vinayakkulkarni/tileserver-rs/commit/7f5b1d59f4aed8f3c6629eb8b74bead60ed6f0fb))


### Miscellaneous

* **dem:** add placeholder benches/dem.rs so cargo resolves the dem bench manifest entry ([b6f6ae8](https://github.com/vinayakkulkarni/tileserver-rs/commit/b6f6ae8fc9b22931d0a0302df01712ee4dbbd5ab))
* **deps:** bump rmcp to 2.0 + migrate MCP to 2.0 API ([#1231](https://github.com/vinayakkulkarni/tileserver-rs/issues/1231)) ([2a7548c](https://github.com/vinayakkulkarni/tileserver-rs/commit/2a7548c0bd50a8b94fc13861854a97b0b7e4f01b))

## [2.33.5](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.33.4...v2.33.5) (2026-06-24)


### Bug Fixes

* **client:** condense mobile/tablet hero into tap-to-expand disclosure ([26b0bf0](https://github.com/vinayakkulkarni/tileserver-rs/commit/26b0bf0911f8cb442aa245218a141de942001572))
* **client:** condense mobile/tablet hero into tap-to-expand disclosure ([737a611](https://github.com/vinayakkulkarni/tileserver-rs/commit/737a611cfa671bb4d75f3ce353797599e970da89))
* **client:** condense mobile/tablet toolbar chips behind a Filters toggle ([7234538](https://github.com/vinayakkulkarni/tileserver-rs/commit/7234538ba73b9630d68a54478b08fe34a20a7f3e))

## [2.33.4](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.33.3...v2.33.4) (2026-06-24)


### Bug Fixes

* **deps:** build against object_store 0.14 and upgrade all dependencies ([#1187](https://github.com/vinayakkulkarni/tileserver-rs/issues/1187)) ([063536a](https://github.com/vinayakkulkarni/tileserver-rs/commit/063536a04670aa2a773aeef25a3c9c3bd2a7b35c))
* **deps:** bump object_store from 0.13.2 to 0.14.0 ([#1185](https://github.com/vinayakkulkarni/tileserver-rs/issues/1185)) ([574af74](https://github.com/vinayakkulkarni/tileserver-rs/commit/574af744555928a1b3fe60af6aff996f0af70e5c))
* **deps:** bump rmcp from 1.7.0 to 1.8.0 ([#1189](https://github.com/vinayakkulkarni/tileserver-rs/issues/1189)) ([fe20002](https://github.com/vinayakkulkarni/tileserver-rs/commit/fe20002a5670c286db035c3c6ec54befbd53fd58))

## [2.33.3](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.33.2...v2.33.3) (2026-06-22)


### Bug Fixes

* **deps:** bump @maplibre/mlt from 1.1.11 to 1.1.12 ([#1175](https://github.com/vinayakkulkarni/tileserver-rs/issues/1175)) ([0a5fec9](https://github.com/vinayakkulkarni/tileserver-rs/commit/0a5fec9cbd7cbad3f71d4be9258ab6a15e6edd19))
* **deps:** bump cc from 1.2.64 to 1.2.65 ([#1181](https://github.com/vinayakkulkarni/tileserver-rs/issues/1181)) ([0dad140](https://github.com/vinayakkulkarni/tileserver-rs/commit/0dad14098674d7d0fa3a777dd64b647b803e90da))
* **deps:** bump lint-staged from 17.0.7 to 17.0.8 ([#1176](https://github.com/vinayakkulkarni/tileserver-rs/issues/1176)) ([c754027](https://github.com/vinayakkulkarni/tileserver-rs/commit/c754027c8027425aeb4dd17d7ae6c59849c9f43e))
* **deps:** bump mlt-core from 0.11.0 to 0.12.1 ([#1178](https://github.com/vinayakkulkarni/tileserver-rs/issues/1178)) ([3c4df0f](https://github.com/vinayakkulkarni/tileserver-rs/commit/3c4df0f3692802d181dc30d5133a5f8bea96a077))
* **deps:** bump papaparse from 5.5.3 to 5.5.4 ([#1180](https://github.com/vinayakkulkarni/tileserver-rs/issues/1180)) ([cfef192](https://github.com/vinayakkulkarni/tileserver-rs/commit/cfef192fe3b3a3e2699f2b81099397cc11bdb517))
* **deps:** bump reka-ui from 2.9.10 to 2.10.0 ([#1183](https://github.com/vinayakkulkarni/tileserver-rs/issues/1183)) ([5c78920](https://github.com/vinayakkulkarni/tileserver-rs/commit/5c78920419ad7a2b3adf5df9c5c90e6f871e864c))
* **deps:** bump wrangler from 4.102.0 to 4.103.0 ([#1182](https://github.com/vinayakkulkarni/tileserver-rs/issues/1182)) ([261e5c2](https://github.com/vinayakkulkarni/tileserver-rs/commit/261e5c259808b5314d10c2d19cb0bc979eddcd4b))
* **mlt:** make transcoded MLT render in the browser viewer ([1a4aec4](https://github.com/vinayakkulkarni/tileserver-rs/commit/1a4aec4693f75a05f84b8d490ac44372460c0a6d))
* **mlt:** render viewer MLT styles via pbf transcode ([e402aac](https://github.com/vinayakkulkarni/tileserver-rs/commit/e402aacfbd176e68d0cd0944682896b848baad47))
* **mlt:** serve MLT natively + render viewer MLT styles via pbf transcode ([#1184](https://github.com/vinayakkulkarni/tileserver-rs/issues/1184)) ([3d1ea97](https://github.com/vinayakkulkarni/tileserver-rs/commit/3d1ea9752e936831934e7917a2c79d81b0e3d29a))


### Miscellaneous

* pnpm dependencies updated ✨ ([4d4067b](https://github.com/vinayakkulkarni/tileserver-rs/commit/4d4067be216086560b85a68cf6ae0f34bdf95bac))

## [2.33.2](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.33.1...v2.33.2) (2026-06-21)


### Bug Fixes

* **deps:** bump duckdb from 1.10503.1 to 1.10504.0 ([#1155](https://github.com/vinayakkulkarni/tileserver-rs/issues/1155)) ([2333a53](https://github.com/vinayakkulkarni/tileserver-rs/commit/2333a53c8e86c1f953de977faa82a8d0b8094922))
* **routing:** preserve trailing slash on SPA viewer routes ([#1173](https://github.com/vinayakkulkarni/tileserver-rs/issues/1173)) ([7d69014](https://github.com/vinayakkulkarni/tileserver-rs/commit/7d690141ae22c5bbae21d597a9d145d12d4d8b70))

## [2.33.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.33.0...v2.33.1) (2026-06-19)


### Bug Fixes

* **deps:** bump @lucide/vue from 1.20.0 to 1.21.0 ([#1172](https://github.com/vinayakkulkarni/tileserver-rs/issues/1172)) ([7ced15f](https://github.com/vinayakkulkarni/tileserver-rs/commit/7ced15f50a3e4d8ebf7478ad61a1718eaf499f22))
* **deps:** bump @tanstack/ai from 0.31.0 to 0.32.0 ([#1171](https://github.com/vinayakkulkarni/tileserver-rs/issues/1171)) ([63f7893](https://github.com/vinayakkulkarni/tileserver-rs/commit/63f7893d490f251560acc2f03a5f4b87c3b7275f))
* **deps:** bump @tanstack/ai-vue from 0.13.5 to 0.13.8 ([#1154](https://github.com/vinayakkulkarni/tileserver-rs/issues/1154)) ([a44ef74](https://github.com/vinayakkulkarni/tileserver-rs/commit/a44ef745a9bb39a79b2ac50dbb6a0db929961338))
* **deps:** bump @tanstack/ai-vue from 0.13.8 to 0.13.9 ([#1170](https://github.com/vinayakkulkarni/tileserver-rs/issues/1170)) ([5d692ce](https://github.com/vinayakkulkarni/tileserver-rs/commit/5d692cefb4ce5bdeefd978bacd79878b0dfdcaef))
* **deps:** bump @tanstack/query-db-collection from 1.0.40 to 1.0.41 ([#1167](https://github.com/vinayakkulkarni/tileserver-rs/issues/1167)) ([ffbc578](https://github.com/vinayakkulkarni/tileserver-rs/commit/ffbc578ce39e4baf85e0275778a5be003b798f03))
* **deps:** bump @tanstack/vue-db from 0.0.119 to 0.0.120 ([#1165](https://github.com/vinayakkulkarni/tileserver-rs/issues/1165)) ([7d2f327](https://github.com/vinayakkulkarni/tileserver-rs/commit/7d2f327745a8b12d80acd88bdff1ed88c765f588))
* **deps:** bump bytes from 1.11.1 to 1.12.0 ([#1166](https://github.com/vinayakkulkarni/tileserver-rs/issues/1166)) ([bf6a31f](https://github.com/vinayakkulkarni/tileserver-rs/commit/bf6a31f18f77a6ab2d122ceb24e8ff23e7e6a76f))
* **deps:** bump stac from 0.17.0 to 0.17.1 ([#1156](https://github.com/vinayakkulkarni/tileserver-rs/issues/1156)) ([d523587](https://github.com/vinayakkulkarni/tileserver-rs/commit/d52358786c2a47e697a812d81d946e280602e64d))
* **deps:** bump wrangler from 4.101.0 to 4.102.0 ([#1168](https://github.com/vinayakkulkarni/tileserver-rs/issues/1168)) ([d7916b7](https://github.com/vinayakkulkarni/tileserver-rs/commit/d7916b7346dec20c8ac3af2a8468eb369e9741ca))
* **styles:** render MLT-backed styles via transcoded MVT for native renderer ([#1158](https://github.com/vinayakkulkarni/tileserver-rs/issues/1158)) ([d7cf776](https://github.com/vinayakkulkarni/tileserver-rs/commit/d7cf776e90cb6815f355edcbe734ea6c5b7bac8e))


### Miscellaneous

* **main:** release mbgl-sys 0.1.7 ([9b2679f](https://github.com/vinayakkulkarni/tileserver-rs/commit/9b2679f39de155478c58bb754e1c4ad55328b149))
* **main:** release mbgl-sys 0.1.7 ([#1161](https://github.com/vinayakkulkarni/tileserver-rs/issues/1161)) ([19008c7](https://github.com/vinayakkulkarni/tileserver-rs/commit/19008c7bca042f8f5b8a2be075f3eab30bbe3585))

## [2.33.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.32.0...v2.33.0) (2026-06-17)


### Bug Fixes

* **deps:** bump [@deck](https://github.com/deck).gl/aggregation-layers from 9.3.2 to 9.3.3 ([#1083](https://github.com/vinayakkulkarni/tileserver-rs/issues/1083)) ([579585e](https://github.com/vinayakkulkarni/tileserver-rs/commit/579585e7a561e018b9c5effbc16042143067a07c))
* **deps:** bump [@deck](https://github.com/deck).gl/aggregation-layers from 9.3.3 to 9.3.4 ([#1119](https://github.com/vinayakkulkarni/tileserver-rs/issues/1119)) ([10a10a7](https://github.com/vinayakkulkarni/tileserver-rs/commit/10a10a7cbd4a2589851ad77873c8514058553dc8))
* **deps:** bump [@deck](https://github.com/deck).gl/core from 9.3.3 to 9.3.4 ([#1120](https://github.com/vinayakkulkarni/tileserver-rs/issues/1120)) ([71e63f8](https://github.com/vinayakkulkarni/tileserver-rs/commit/71e63f8f5f039ad5d561399eb52757c0e92e99c6))
* **deps:** bump [@deck](https://github.com/deck).gl/geo-layers from 9.3.3 to 9.3.4 ([#1124](https://github.com/vinayakkulkarni/tileserver-rs/issues/1124)) ([66e008d](https://github.com/vinayakkulkarni/tileserver-rs/commit/66e008d0b3fb38fecf11a3084987910b5646a332))
* **deps:** bump [@deck](https://github.com/deck).gl/layers from 9.3.2 to 9.3.3 ([#1085](https://github.com/vinayakkulkarni/tileserver-rs/issues/1085)) ([50500ff](https://github.com/vinayakkulkarni/tileserver-rs/commit/50500ffabec1236391b4b9270de02eb11a5bb333))
* **deps:** bump [@deck](https://github.com/deck).gl/mapbox from 9.3.2 to 9.3.3 ([#1088](https://github.com/vinayakkulkarni/tileserver-rs/issues/1088)) ([0677bd7](https://github.com/vinayakkulkarni/tileserver-rs/commit/0677bd7f42604487a9505cbe8042418fe07268b1))
* **deps:** bump [@deck](https://github.com/deck).gl/mesh-layers from 9.3.3 to 9.3.4 ([#1121](https://github.com/vinayakkulkarni/tileserver-rs/issues/1121)) ([5b12809](https://github.com/vinayakkulkarni/tileserver-rs/commit/5b128092ed49ddd44bc1682457e797c9124e9563))
* **deps:** bump @comark/nuxt from 0.3.1 to 0.4.0 ([#1090](https://github.com/vinayakkulkarni/tileserver-rs/issues/1090)) ([51217da](https://github.com/vinayakkulkarni/tileserver-rs/commit/51217daa7972038787ad20ee84be27dd321b3ea1))
* **deps:** bump @iconify-json/simple-icons from 1.2.85 to 1.2.86 ([#1105](https://github.com/vinayakkulkarni/tileserver-rs/issues/1105)) ([1fba685](https://github.com/vinayakkulkarni/tileserver-rs/commit/1fba685d925d452de4e84eb38e976c2851a6ccb3))
* **deps:** bump @lucide/vue from 1.17.0 to 1.18.0 ([#1127](https://github.com/vinayakkulkarni/tileserver-rs/issues/1127)) ([c0399f7](https://github.com/vinayakkulkarni/tileserver-rs/commit/c0399f71c6d5788b89725f95b1bdaa8e1955f658))
* **deps:** bump @nuxt/eslint from 1.15.2 to 1.16.0 ([#1114](https://github.com/vinayakkulkarni/tileserver-rs/issues/1114)) ([7a702aa](https://github.com/vinayakkulkarni/tileserver-rs/commit/7a702aaab6a9189996c039f0b05d6f3ceb4b1014))
* **deps:** bump @nuxt/eslint-config from 1.15.2 to 1.16.0 ([#1113](https://github.com/vinayakkulkarni/tileserver-rs/issues/1113)) ([0b4fe88](https://github.com/vinayakkulkarni/tileserver-rs/commit/0b4fe882a4786502d28b4d977269557f145220a6))
* **deps:** bump @nuxtjs/color-mode from 4.0.0 to 4.0.1 ([#1106](https://github.com/vinayakkulkarni/tileserver-rs/issues/1106)) ([91817a1](https://github.com/vinayakkulkarni/tileserver-rs/commit/91817a104be85b13a755b49d6a15a17bb1b4fa05))
* **deps:** bump @tailwindcss/vite from 4.3.0 to 4.3.1 ([#1126](https://github.com/vinayakkulkarni/tileserver-rs/issues/1126)) ([520ffbb](https://github.com/vinayakkulkarni/tileserver-rs/commit/520ffbb849be18ff8b1aa79115e70963a0579097))
* **deps:** bump @tanstack/ai from 0.23.1 to 0.27.0 ([#1087](https://github.com/vinayakkulkarni/tileserver-rs/issues/1087)) ([ed16aad](https://github.com/vinayakkulkarni/tileserver-rs/commit/ed16aad16c1412a75acb019d145d94d1b33dbd63))
* **deps:** bump @tanstack/ai from 0.27.0 to 0.28.0 ([#1093](https://github.com/vinayakkulkarni/tileserver-rs/issues/1093)) ([742c092](https://github.com/vinayakkulkarni/tileserver-rs/commit/742c092ec34ee18979e40a351118dc457c3b5059))
* **deps:** bump @tanstack/ai from 0.29.0 to 0.31.0 ([#1142](https://github.com/vinayakkulkarni/tileserver-rs/issues/1142)) ([726b0e4](https://github.com/vinayakkulkarni/tileserver-rs/commit/726b0e44f00d11b711d08282326c5553991302fd))
* **deps:** bump @tanstack/ai-vue from 0.13.3 to 0.13.4 ([#1097](https://github.com/vinayakkulkarni/tileserver-rs/issues/1097)) ([ccdc112](https://github.com/vinayakkulkarni/tileserver-rs/commit/ccdc112f175eb054f37d769edc928e6e8a66b50b))
* **deps:** bump @tanstack/ai-vue from 0.13.4 to 0.13.5 ([#1141](https://github.com/vinayakkulkarni/tileserver-rs/issues/1141)) ([47f8dec](https://github.com/vinayakkulkarni/tileserver-rs/commit/47f8decef7967254737c890445428387a3deadf8))
* **deps:** bump @tanstack/query-db-collection from 1.0.38 to 1.0.39 ([#1092](https://github.com/vinayakkulkarni/tileserver-rs/issues/1092)) ([be624d3](https://github.com/vinayakkulkarni/tileserver-rs/commit/be624d38bd38a8e9e7bb0046715a6523236092d8))
* **deps:** bump @tanstack/query-db-collection from 1.0.39 to 1.0.40 ([#1109](https://github.com/vinayakkulkarni/tileserver-rs/issues/1109)) ([ec5caa4](https://github.com/vinayakkulkarni/tileserver-rs/commit/ec5caa4c443e53700e98705e476813fb5bcf4e2e))
* **deps:** bump @tanstack/vue-db from 0.0.118 to 0.0.119 ([#1095](https://github.com/vinayakkulkarni/tileserver-rs/issues/1095)) ([7d9b190](https://github.com/vinayakkulkarni/tileserver-rs/commit/7d9b190b3b09bf7b9ba9814a212f606ff030d288))
* **deps:** bump @types/node from 24.12.2 to 25.9.2 ([#1098](https://github.com/vinayakkulkarni/tileserver-rs/issues/1098)) ([9f3aff2](https://github.com/vinayakkulkarni/tileserver-rs/commit/9f3aff28c788139e22e1b62c2e44bc87780c0200))
* **deps:** bump better-sqlite3 from 12.10.0 to 12.10.1 ([#1132](https://github.com/vinayakkulkarni/tileserver-rs/issues/1132)) ([d4ac4f3](https://github.com/vinayakkulkarni/tileserver-rs/commit/d4ac4f3d9768790e9195bc03d4e1bd06949e511e))
* **deps:** bump brotli from 8.0.3 to 8.0.4 ([#1130](https://github.com/vinayakkulkarni/tileserver-rs/issues/1130)) ([d020c78](https://github.com/vinayakkulkarni/tileserver-rs/commit/d020c789e6ee58bacc2f606c7403ff1e74f3ec92))
* **deps:** bump cc from 1.2.63 to 1.2.64 ([#1128](https://github.com/vinayakkulkarni/tileserver-rs/issues/1128)) ([660676c](https://github.com/vinayakkulkarni/tileserver-rs/commit/660676c22e8219d5e5caa1efddd67a93d2a1f95b))
* **deps:** bump eslint-plugin-better-tailwindcss from 4.5.0 to 4.6.0 ([#1116](https://github.com/vinayakkulkarni/tileserver-rs/issues/1116)) ([3b2880f](https://github.com/vinayakkulkarni/tileserver-rs/commit/3b2880fb007c1296be1f421d826d40f9b459e1ee))
* **deps:** bump eslint-plugin-oxlint from 1.68.0 to 1.69.0 ([#1101](https://github.com/vinayakkulkarni/tileserver-rs/issues/1101)) ([b5004da](https://github.com/vinayakkulkarni/tileserver-rs/commit/b5004dac4587f260e8f08c12998ced931076d948))
* **deps:** bump eslint-plugin-oxlint from 1.69.0 to 1.70.0 ([#1140](https://github.com/vinayakkulkarni/tileserver-rs/issues/1140)) ([80f3457](https://github.com/vinayakkulkarni/tileserver-rs/commit/80f34573ace1237ba84007b137f83ef4893b1281))
* **deps:** bump insta from 1.47.2 to 1.48.0 ([#1122](https://github.com/vinayakkulkarni/tileserver-rs/issues/1122)) ([fe921e8](https://github.com/vinayakkulkarni/tileserver-rs/commit/fe921e80ca75008141cbbb4fae3f18a4f99018e1))
* **deps:** bump mlt-core from 0.10.0 to 0.10.1 ([#1133](https://github.com/vinayakkulkarni/tileserver-rs/issues/1133)) ([eb3c022](https://github.com/vinayakkulkarni/tileserver-rs/commit/eb3c022e7ee3d668212f0a90820d8d38c5b94cf1))
* **deps:** bump mlt-core from 0.10.1 to 0.11.0 ([#1148](https://github.com/vinayakkulkarni/tileserver-rs/issues/1148)) ([33e7720](https://github.com/vinayakkulkarni/tileserver-rs/commit/33e772041e285d91a39fb24c093e402c27468880))
* **deps:** bump mlt-core from 0.9.3 to 0.10.0 ([#1110](https://github.com/vinayakkulkarni/tileserver-rs/issues/1110)) ([731c257](https://github.com/vinayakkulkarni/tileserver-rs/commit/731c257405095be0c90cf81791afc8879befccd2))
* **deps:** bump motion-v from 2.2.1 to 2.3.0 ([#1103](https://github.com/vinayakkulkarni/tileserver-rs/issues/1103)) ([f977053](https://github.com/vinayakkulkarni/tileserver-rs/commit/f9770534d9ef7c8374396066233293f0b8bee404))
* **deps:** bump nuxt from 4.4.7 to 4.4.8 ([#1100](https://github.com/vinayakkulkarni/tileserver-rs/issues/1100)) ([30233e8](https://github.com/vinayakkulkarni/tileserver-rs/commit/30233e85d2fa6359642ec8e0beb00e0b5ab5591a))
* **deps:** bump oxfmt from 0.52.0 to 0.53.0 ([#1084](https://github.com/vinayakkulkarni/tileserver-rs/issues/1084)) ([47a357b](https://github.com/vinayakkulkarni/tileserver-rs/commit/47a357bd049ae3683384b011e39b793aa50b30cc))
* **deps:** bump oxfmt from 0.53.0 to 0.54.0 ([#1102](https://github.com/vinayakkulkarni/tileserver-rs/issues/1102)) ([5a03eca](https://github.com/vinayakkulkarni/tileserver-rs/commit/5a03ecafedd5e566aa89c999364ea90c22e67632))
* **deps:** bump oxlint from 1.68.0 to 1.69.0 ([#1104](https://github.com/vinayakkulkarni/tileserver-rs/issues/1104)) ([cdabe99](https://github.com/vinayakkulkarni/tileserver-rs/commit/cdabe99189e42670080c1d98c4b68612e4883c69))
* **deps:** bump postgres-types from 0.2.13 to 0.2.14 ([#1134](https://github.com/vinayakkulkarni/tileserver-rs/issues/1134)) ([13876ed](https://github.com/vinayakkulkarni/tileserver-rs/commit/13876ed09358c6fbf09d5b56d3ac4a0a006fb580))
* **deps:** bump prost from 0.14.3 to 0.14.4 ([#1096](https://github.com/vinayakkulkarni/tileserver-rs/issues/1096)) ([fb58fdf](https://github.com/vinayakkulkarni/tileserver-rs/commit/fb58fdfa2897b1a5cf3c54df99e2ee0014455bca))
* **deps:** bump regex from 1.12.3 to 1.12.4 ([#1112](https://github.com/vinayakkulkarni/tileserver-rs/issues/1112)) ([4766569](https://github.com/vinayakkulkarni/tileserver-rs/commit/47665697038f6e36d527623c7b76c089357eeaaa))
* **deps:** bump reka-ui from 2.9.9 to 2.9.10 ([#1117](https://github.com/vinayakkulkarni/tileserver-rs/issues/1117)) ([f96e41c](https://github.com/vinayakkulkarni/tileserver-rs/commit/f96e41c370b20ac31fce474caf8eb6c063afbc6d))
* **deps:** bump rusqlite from 0.40.0 to 0.40.1 ([#1094](https://github.com/vinayakkulkarni/tileserver-rs/issues/1094)) ([1b43adb](https://github.com/vinayakkulkarni/tileserver-rs/commit/1b43adb08ff83fd8f3be707bcc26277c543a8770))
* **deps:** bump tailwindcss from 4.3.0 to 4.3.1 ([#1139](https://github.com/vinayakkulkarni/tileserver-rs/issues/1139)) ([df08949](https://github.com/vinayakkulkarni/tileserver-rs/commit/df08949a90541e130d810bc236052cae3f0be1fc))
* **deps:** bump tokio-postgres from 0.7.17 to 0.7.18 ([#1149](https://github.com/vinayakkulkarni/tileserver-rs/issues/1149)) ([4e1e7de](https://github.com/vinayakkulkarni/tileserver-rs/commit/4e1e7de4c25a3fbbbf6da4183a7423290715429f))
* **deps:** bump tower-http from 0.6.11 to 0.7.0 ([#1146](https://github.com/vinayakkulkarni/tileserver-rs/issues/1146)) ([f0a5b53](https://github.com/vinayakkulkarni/tileserver-rs/commit/f0a5b53b4f8f6c99a217c8bc12371d7261f6c0a9))
* **deps:** bump vue from 3.5.35 to 3.5.38 ([#1125](https://github.com/vinayakkulkarni/tileserver-rs/issues/1125)) ([6308b5b](https://github.com/vinayakkulkarni/tileserver-rs/commit/6308b5b111e73885bb028a549ce4e51ac269b76e))
* **deps:** bump vue-tsc from 3.3.3 to 3.3.4 ([#1099](https://github.com/vinayakkulkarni/tileserver-rs/issues/1099)) ([4e3de4f](https://github.com/vinayakkulkarni/tileserver-rs/commit/4e3de4fe8926b49b3363e32f13cd40874aba977b))
* **deps:** bump wrangler from 4.97.0 to 4.98.0 ([#1089](https://github.com/vinayakkulkarni/tileserver-rs/issues/1089)) ([453e496](https://github.com/vinayakkulkarni/tileserver-rs/commit/453e49613de5966bf236acb03ed7a54bfe586027))
* **deps:** bump wrangler from 4.98.0 to 4.99.0 ([#1107](https://github.com/vinayakkulkarni/tileserver-rs/issues/1107)) ([33094b5](https://github.com/vinayakkulkarni/tileserver-rs/commit/33094b5269563dcc42727f05db749773c28bd498))
* **deps:** bump wrangler from 4.99.0 to 4.100.0 ([#1123](https://github.com/vinayakkulkarni/tileserver-rs/issues/1123)) ([cda3ca4](https://github.com/vinayakkulkarni/tileserver-rs/commit/cda3ca4db031b354db70a8905fcd59dc3ca86e25))
* **transcode:** drop redundant to_vec in mvt_to_feature_collection call ([#1137](https://github.com/vinayakkulkarni/tileserver-rs/issues/1137)) ([f49d969](https://github.com/vinayakkulkarni/tileserver-rs/commit/f49d969107ea3127db8aad10c4b3e9edc58f9674))


### Performance Improvements

* **transcode:** record native mlt-core MVT→MLT reader speedup ([2b5482a](https://github.com/vinayakkulkarni/tileserver-rs/commit/2b5482ae772b70e6298765b8b83b591269d90eb9))


### Miscellaneous

* dependency upgrade, native mlt-core MVT transcode, and CRAP cleanup ([#1138](https://github.com/vinayakkulkarni/tileserver-rs/issues/1138)) ([3931253](https://github.com/vinayakkulkarni/tileserver-rs/commit/39312530f0e9e7caaabf90ebe67b62e6bfd6c81d))
* **deps:** bump dependencies ✨ ([f07878b](https://github.com/vinayakkulkarni/tileserver-rs/commit/f07878b1469a07b64d810db01ce954b52e5cd679))
* **deps:** bump pnpm packages ([7b052bc](https://github.com/vinayakkulkarni/tileserver-rs/commit/7b052bcda234ecbf4c545552f355d9ad131826c6))
* **deps:** migrate to @geoql/v-maplibre v2.0.1, drop unused deck.gl peers ([#1136](https://github.com/vinayakkulkarni/tileserver-rs/issues/1136)) ([885e4a9](https://github.com/vinayakkulkarni/tileserver-rs/commit/885e4a9c6c190f1d2a3ac44aff206915fe2906b3))


### Code Refactoring

* **transcode:** adopt mlt-core 0.11 native MVT reader and finish for_static coverage ([ef18f24](https://github.com/vinayakkulkarni/tileserver-rs/commit/ef18f24f2d4599066e6ec64b2500a19adfb903ac))
* **transcode:** use mlt-core native MLT to MVT writer ([5446a7a](https://github.com/vinayakkulkarni/tileserver-rs/commit/5446a7a4c1fb8c03a3016e83623bdb6a62dbdd13))

## [2.32.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.31.0...v2.32.0) (2026-06-03)


### Features

* **admin:** expose server capabilities on /ping and surface in client ([d1e0e74](https://github.com/vinayakkulkarni/tileserver-rs/commit/d1e0e74f5048351e5e6912d470ffa03084eafa72))
* expose server capabilities on /ping and surface in client ([4d4eb7d](https://github.com/vinayakkulkarni/tileserver-rs/commit/4d4eb7d7aa4ca844406ff0e44ff9038e4817793c))
* **server:** brotli + zstd tile compression with accept-encoding negotiation ([0677518](https://github.com/vinayakkulkarni/tileserver-rs/commit/0677518fc74f6a0ca5d3e16ae0a47abdbb5e78b9))
* **server:** brotli + zstd tile compression with accept-encoding negotiation ([3b0cd20](https://github.com/vinayakkulkarni/tileserver-rs/commit/3b0cd201daf971daf61696f6097631c5504ad4bc))
* **sources:** add directory-of-tiles and tar archive source types ([#1050](https://github.com/vinayakkulkarni/tileserver-rs/issues/1050)) ([0566724](https://github.com/vinayakkulkarni/tileserver-rs/commit/0566724eb6d708b506cf517de621c5d2d6bd9497))


### Bug Fixes

* **deps:** bump [@deck](https://github.com/deck).gl/core from 9.3.2 to 9.3.3 ([#1072](https://github.com/vinayakkulkarni/tileserver-rs/issues/1072)) ([aa83099](https://github.com/vinayakkulkarni/tileserver-rs/commit/aa83099679210aa66eabf4eec28ec3cce9002b99))
* **deps:** bump [@deck](https://github.com/deck).gl/geo-layers from 9.3.2 to 9.3.3 ([#1075](https://github.com/vinayakkulkarni/tileserver-rs/issues/1075)) ([d7ff3c1](https://github.com/vinayakkulkarni/tileserver-rs/commit/d7ff3c189a29709cf1d873d2869b73051c071955))
* **deps:** bump [@deck](https://github.com/deck).gl/mesh-layers from 9.3.2 to 9.3.3 ([#1076](https://github.com/vinayakkulkarni/tileserver-rs/issues/1076)) ([70d2b65](https://github.com/vinayakkulkarni/tileserver-rs/commit/70d2b65667b75f3c11eddbb0ef63fc9c73fae45f))
* **deps:** bump @commitlint/cli from 21.0.1 to 21.0.2 ([#1057](https://github.com/vinayakkulkarni/tileserver-rs/issues/1057)) ([05b0672](https://github.com/vinayakkulkarni/tileserver-rs/commit/05b0672c8eee2cc7a3fbd9df71e1eb1249d1ba99))
* **deps:** bump @commitlint/config-conventional from 21.0.1 to 21.0.2 ([#1054](https://github.com/vinayakkulkarni/tileserver-rs/issues/1054)) ([ee037bc](https://github.com/vinayakkulkarni/tileserver-rs/commit/ee037bcc679f75dea7ace650b466884aaf60dac2))
* **deps:** bump @geoql/v-maplibre from 1.10.0 to 1.11.0 ([#1066](https://github.com/vinayakkulkarni/tileserver-rs/issues/1066)) ([1dd1940](https://github.com/vinayakkulkarni/tileserver-rs/commit/1dd1940067550d184047c14c609db70a8e2525a4))
* **deps:** bump @iconify-json/simple-icons from 1.2.84 to 1.2.85 ([#1074](https://github.com/vinayakkulkarni/tileserver-rs/issues/1074)) ([f09e30b](https://github.com/vinayakkulkarni/tileserver-rs/commit/f09e30b090476af346c002de07a5582ff5463d5e))
* **deps:** bump @nuxt/icon from 2.2.2 to 2.2.3 ([#1078](https://github.com/vinayakkulkarni/tileserver-rs/issues/1078)) ([b48025b](https://github.com/vinayakkulkarni/tileserver-rs/commit/b48025b81b09f3c1ae0ae73e8050e0e45c70516e))
* **deps:** bump @tanstack/ai from 0.22.1 to 0.23.1 ([#1064](https://github.com/vinayakkulkarni/tileserver-rs/issues/1064)) ([fa8473b](https://github.com/vinayakkulkarni/tileserver-rs/commit/fa8473b5305924a859d73d52609d704286ffcba3))
* **deps:** bump @tanstack/ai-vue from 0.10.11 to 0.11.1 ([#1055](https://github.com/vinayakkulkarni/tileserver-rs/issues/1055)) ([6fe9507](https://github.com/vinayakkulkarni/tileserver-rs/commit/6fe95078d0128e524eaa2733b1f298407b84836c))
* **deps:** bump @tanstack/ai-vue from 0.11.1 to 0.13.3 ([#1069](https://github.com/vinayakkulkarni/tileserver-rs/issues/1069)) ([036421e](https://github.com/vinayakkulkarni/tileserver-rs/commit/036421e203e3de4810d78775fee08520dd26846a))
* **deps:** bump @tanstack/vue-query from 5.100.14 to 5.101.0 ([#1070](https://github.com/vinayakkulkarni/tileserver-rs/issues/1070)) ([3159e44](https://github.com/vinayakkulkarni/tileserver-rs/commit/3159e44476339a058df372f0cfd1c986ad8e30ab))
* **deps:** bump brotli from 8.0.2 to 8.0.3 ([#1056](https://github.com/vinayakkulkarni/tileserver-rs/issues/1056)) ([974a695](https://github.com/vinayakkulkarni/tileserver-rs/commit/974a695717bb6af84682a705b172ca895a7a3b1c))
* **deps:** bump cc from 1.2.62 to 1.2.63 ([#1061](https://github.com/vinayakkulkarni/tileserver-rs/issues/1061)) ([1e679df](https://github.com/vinayakkulkarni/tileserver-rs/commit/1e679dfac559a593c2fa0de9561e7990237e131d))
* **deps:** bump commander from 2.20.3 to 15.0.0 ([#1063](https://github.com/vinayakkulkarni/tileserver-rs/issues/1063)) ([6dad5cb](https://github.com/vinayakkulkarni/tileserver-rs/commit/6dad5cbcb391fbc3b1374a596e5de7da21109c28))
* **deps:** bump eslint from 10.4.0 to 10.4.1 ([#1062](https://github.com/vinayakkulkarni/tileserver-rs/issues/1062)) ([15bc438](https://github.com/vinayakkulkarni/tileserver-rs/commit/15bc43863907546e2c473cfa25db09ac2c1e400e))
* **deps:** bump eslint-plugin-oxlint from 1.67.0 to 1.68.0 ([#1077](https://github.com/vinayakkulkarni/tileserver-rs/issues/1077)) ([4de05ad](https://github.com/vinayakkulkarni/tileserver-rs/commit/4de05ad3a034ae6485e22290e664668247f16265))
* **deps:** bump lint-staged from 17.0.5 to 17.0.7 ([#1059](https://github.com/vinayakkulkarni/tileserver-rs/issues/1059)) ([206a938](https://github.com/vinayakkulkarni/tileserver-rs/commit/206a938d56dcccf29ef6a152797df53dcb3fa3b5))
* **deps:** bump nuxt from 4.4.6 to 4.4.7 ([#1073](https://github.com/vinayakkulkarni/tileserver-rs/issues/1073)) ([793a5fd](https://github.com/vinayakkulkarni/tileserver-rs/commit/793a5fd3805a0e055a85b9a594dfe6ec9600127c))
* **deps:** bump oxlint from 1.67.0 to 1.68.0 ([#1081](https://github.com/vinayakkulkarni/tileserver-rs/issues/1081)) ([0df31f5](https://github.com/vinayakkulkarni/tileserver-rs/commit/0df31f57b9bf48c80b30ac2bd4518546dff3d23d))
* **deps:** bump reka-ui from 2.9.8 to 2.9.9 ([#1068](https://github.com/vinayakkulkarni/tileserver-rs/issues/1068)) ([f7ffa97](https://github.com/vinayakkulkarni/tileserver-rs/commit/f7ffa979dcca7b182d0fc34213d5f490c1fff741))
* **deps:** bump shadcn-nuxt from 2.7.3 to 2.7.4 ([#1071](https://github.com/vinayakkulkarni/tileserver-rs/issues/1071)) ([0a6e67b](https://github.com/vinayakkulkarni/tileserver-rs/commit/0a6e67b66030a9ee3cc7ed09d2549470caa5b09c))
* **deps:** bump uuid from 1.23.1 to 1.23.2 ([#1058](https://github.com/vinayakkulkarni/tileserver-rs/issues/1058)) ([a74c1bd](https://github.com/vinayakkulkarni/tileserver-rs/commit/a74c1bdbfedc8985b31a4cbdb46bf28da0484af3))
* **deps:** bump vite from 8.0.14 to 8.0.16 ([#1080](https://github.com/vinayakkulkarni/tileserver-rs/issues/1080)) ([2136527](https://github.com/vinayakkulkarni/tileserver-rs/commit/2136527f69854c38cf9cdd731b1e3a8d539ca4f3))
* **deps:** bump vue-tsc from 3.3.2 to 3.3.3 ([#1065](https://github.com/vinayakkulkarni/tileserver-rs/issues/1065)) ([0ad5bce](https://github.com/vinayakkulkarni/tileserver-rs/commit/0ad5bceda5815e29b6cdd52d1c7201ddcc5e7e6d))
* **deps:** bump wrangler from 4.95.0 to 4.97.0 ([#1079](https://github.com/vinayakkulkarni/tileserver-rs/issues/1079)) ([b9c411d](https://github.com/vinayakkulkarni/tileserver-rs/commit/b9c411d2acfd19be940d11ad27b8b011ef8dcccd))
* normalize trailing slashes so /_openapi/ no longer 404s ([5749c14](https://github.com/vinayakkulkarni/tileserver-rs/commit/5749c1491aadc14850158899cb120f1a3cd546c3))
* trailing-slash normalization + compression coverage tests ([c49df27](https://github.com/vinayakkulkarni/tileserver-rs/commit/c49df273d2d1202757f82774330b773e352e4784))


### Miscellaneous

* sync Cargo.lock self-version to 2.31.0 ([c502b7f](https://github.com/vinayakkulkarni/tileserver-rs/commit/c502b7fa41b7ced7864b12a088fc3f9bcd5a3ff7))

## [2.31.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.30.1...v2.31.0) (2026-05-29)


### Features

* **config:** bundle a — yaml configs, extra headers, cors patterns, --cache-dir, disable_render/ogc ([#1040](https://github.com/vinayakkulkarni/tileserver-rs/issues/1040)) ([2f5ca42](https://github.com/vinayakkulkarni/tileserver-rs/commit/2f5ca420a027022dd2a0f4c20cefb40713d7be0c))


### Bug Fixes

* **deps:** bump @lucide/vue from 1.16.0 to 1.17.0 ([#1041](https://github.com/vinayakkulkarni/tileserver-rs/issues/1041)) ([06eece9](https://github.com/vinayakkulkarni/tileserver-rs/commit/06eece9390b8046d001cc8200430f0023f73a5b5))


### Miscellaneous

* ignore omo agents artefacts ([4cca134](https://github.com/vinayakkulkarni/tileserver-rs/commit/4cca13444e6f1971324f5658ee3afcefb1ea688b))

## [2.30.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.30.0...v2.30.1) (2026-05-28)


### Bug Fixes

* **deps:** bump @maplibre/mlt from 1.1.9 to 1.1.11 ([#1032](https://github.com/vinayakkulkarni/tileserver-rs/issues/1032)) ([ffd759e](https://github.com/vinayakkulkarni/tileserver-rs/commit/ffd759e31a7f3e3b3346562d8742e9fc36e641e8))
* **deps:** bump @mlc-ai/web-llm from 0.2.83 to 0.2.84 ([#1033](https://github.com/vinayakkulkarni/tileserver-rs/issues/1033)) ([28ce6f6](https://github.com/vinayakkulkarni/tileserver-rs/commit/28ce6f67124949618d5548863d38371153c8c3ff))
* **deps:** bump @tanstack/ai from 0.22.0 to 0.22.1 ([#1036](https://github.com/vinayakkulkarni/tileserver-rs/issues/1036)) ([c1221ca](https://github.com/vinayakkulkarni/tileserver-rs/commit/c1221ca3525b343a294d63c83d9f8a5b7e7629b3))
* **deps:** bump @tanstack/ai-vue from 0.10.10 to 0.10.11 ([#1037](https://github.com/vinayakkulkarni/tileserver-rs/issues/1037)) ([829f2c4](https://github.com/vinayakkulkarni/tileserver-rs/commit/829f2c433f2ac311891bf49d94963865a01e9074))
* **deps:** bump vue from 3.5.34 to 3.5.35 ([#1034](https://github.com/vinayakkulkarni/tileserver-rs/issues/1034)) ([119ba27](https://github.com/vinayakkulkarni/tileserver-rs/commit/119ba271b5810345105409a07a531e7a1b76de5c))

## [2.30.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.29.0...v2.30.0) (2026-05-27)


### Features

* **client:** make admin dashboard + config responsive ([be4273b](https://github.com/vinayakkulkarni/tileserver-rs/commit/be4273b2ba380090518a4cc20a76d86b3cb7920d))
* **client:** mobile-responsive /admin layout ([d73c4d0](https://github.com/vinayakkulkarni/tileserver-rs/commit/d73c4d00fef7d00e3b4592e62dcb316ff253afec))
* **client:** mobile-responsive admin layout with drawer ([5ded7cf](https://github.com/vinayakkulkarni/tileserver-rs/commit/5ded7cfe51035474bb8e8226bcae8ff73be1a05b))
* **client:** rebuild home page to A2 operator-list pattern ([656c13c](https://github.com/vinayakkulkarni/tileserver-rs/commit/656c13cfabe727ec1ce83be2dc57ee51f25c32c8))


### Bug Fixes

* **client:** proxy openapi endpoints in nuxt dev server ([b6f131c](https://github.com/vinayakkulkarni/tileserver-rs/commit/b6f131c29d2d32eeea04a9ecb9128966c2ca51cc))
* **client:** scope MCP table overflow within the section on mobile ([77b9cb4](https://github.com/vinayakkulkarni/tileserver-rs/commit/77b9cb4bd44db323127fa09ba17cf877e0f60942))
* **client:** use tailwind utilities in skeleton component ([7e441e5](https://github.com/vinayakkulkarni/tileserver-rs/commit/7e441e5efae1ffab117caeb8b63749e06867ba31))
* **deps:** bump @geoql/v-maplibre from 1.9.0 to 1.10.0 ([#989](https://github.com/vinayakkulkarni/tileserver-rs/issues/989)) ([2065c88](https://github.com/vinayakkulkarni/tileserver-rs/commit/2065c8850d3121be1d1ba8d813c7a03aa36e0766))
* **deps:** bump @iconify-json/simple-icons from 1.2.83 to 1.2.84 ([#998](https://github.com/vinayakkulkarni/tileserver-rs/issues/998)) ([6fca4f8](https://github.com/vinayakkulkarni/tileserver-rs/commit/6fca4f8acd52f1263a159d8d1675c49c51a640c8))
* **deps:** bump @maplibre/mlt from 1.1.8 to 1.1.10 ([#986](https://github.com/vinayakkulkarni/tileserver-rs/issues/986)) ([2ec23bd](https://github.com/vinayakkulkarni/tileserver-rs/commit/2ec23bdad084369a36350da886f56bc5fcf96785))
* **deps:** bump @tanstack/ai from 0.21.1 to 0.21.3 ([#985](https://github.com/vinayakkulkarni/tileserver-rs/issues/985)) ([3ea63af](https://github.com/vinayakkulkarni/tileserver-rs/commit/3ea63af48ab7f1161d851817d4eb98fe5a7e9df5))
* **deps:** bump @tanstack/ai from 0.21.3 to 0.22.0 ([#992](https://github.com/vinayakkulkarni/tileserver-rs/issues/992)) ([77d6be7](https://github.com/vinayakkulkarni/tileserver-rs/commit/77d6be70c6c2cd4153faba405fb72055f6056eef))
* **deps:** bump @tanstack/ai-vue from 0.10.6 to 0.10.8 ([#990](https://github.com/vinayakkulkarni/tileserver-rs/issues/990)) ([bbecaf2](https://github.com/vinayakkulkarni/tileserver-rs/commit/bbecaf20a0e25e1ebb6e6bb4bdf3fdf85d5cc2db))
* **deps:** bump @tanstack/ai-vue from 0.10.8 to 0.10.9 ([#993](https://github.com/vinayakkulkarni/tileserver-rs/issues/993)) ([a9decfd](https://github.com/vinayakkulkarni/tileserver-rs/commit/a9decfd2d2f799c9c4bdd21eb7592311d19218e0))
* **deps:** bump @tanstack/ai-vue from 0.10.9 to 0.10.10 ([#1016](https://github.com/vinayakkulkarni/tileserver-rs/issues/1016)) ([50085e1](https://github.com/vinayakkulkarni/tileserver-rs/commit/50085e13d24c02a6f6b4173d490493d848300f96))
* **deps:** bump @tanstack/query-db-collection from 1.0.37 to 1.0.38 ([#983](https://github.com/vinayakkulkarni/tileserver-rs/issues/983)) ([76c0fe3](https://github.com/vinayakkulkarni/tileserver-rs/commit/76c0fe3cdde62df4b18b0b4620afc2231f30eb52))
* **deps:** bump @tanstack/vue-db from 0.0.117 to 0.0.118 ([#978](https://github.com/vinayakkulkarni/tileserver-rs/issues/978)) ([3c08c86](https://github.com/vinayakkulkarni/tileserver-rs/commit/3c08c8653734b671ef8ab2cf2d86298d3dbb8d4d))
* **deps:** bump @tanstack/vue-query from 5.100.11 to 5.100.14 ([#987](https://github.com/vinayakkulkarni/tileserver-rs/issues/987)) ([80a20f4](https://github.com/vinayakkulkarni/tileserver-rs/commit/80a20f4da73727a68bcb90101e1ef89a66a26cc7))
* **deps:** bump askama from 0.15.6 to 0.16.0 ([#979](https://github.com/vinayakkulkarni/tileserver-rs/issues/979)) ([5ce4b25](https://github.com/vinayakkulkarni/tileserver-rs/commit/5ce4b251cfc066f3736f32c6c105161146ac7e9e))
* **deps:** bump axum-test from 20.0.0 to 20.1.0 ([#1018](https://github.com/vinayakkulkarni/tileserver-rs/issues/1018)) ([e2a06cc](https://github.com/vinayakkulkarni/tileserver-rs/commit/e2a06ccf492fe84028fb1985862d96cdf8435049))
* **deps:** bump duckdb from 1.10503.0 to 1.10503.1 ([#982](https://github.com/vinayakkulkarni/tileserver-rs/issues/982)) ([73deeda](https://github.com/vinayakkulkarni/tileserver-rs/commit/73deedaf8c37ef9b5577e178a3d8e646f8f5f550))
* **deps:** bump eslint-plugin-oxlint from 1.66.0 to 1.67.0 ([#1015](https://github.com/vinayakkulkarni/tileserver-rs/issues/1015)) ([6bd6e3a](https://github.com/vinayakkulkarni/tileserver-rs/commit/6bd6e3ae94734a59ca2889f3719591914838befd))
* **deps:** bump exmex from 0.20.5 to 0.21.0 ([#981](https://github.com/vinayakkulkarni/tileserver-rs/issues/981)) ([57b3336](https://github.com/vinayakkulkarni/tileserver-rs/commit/57b3336ddc89e3f190a1c1d27dd3696d13cd3e89))
* **deps:** bump oxfmt from 0.51.0 to 0.52.0 ([#1014](https://github.com/vinayakkulkarni/tileserver-rs/issues/1014)) ([521f42e](https://github.com/vinayakkulkarni/tileserver-rs/commit/521f42e7764de71cca545982721f8d6bb3ca2cb0))
* **deps:** bump oxlint from 1.66.0 to 1.67.0 ([#1019](https://github.com/vinayakkulkarni/tileserver-rs/issues/1019)) ([3856675](https://github.com/vinayakkulkarni/tileserver-rs/commit/385667541830c92ea6a8111ea882dd4c09623502))
* **deps:** bump reka-ui from 2.9.7 to 2.9.8 ([#988](https://github.com/vinayakkulkarni/tileserver-rs/issues/988)) ([17df058](https://github.com/vinayakkulkarni/tileserver-rs/commit/17df05814d8207ef25cb3a7009cdc53f173c79c5))
* **deps:** bump reqwest from 0.13.3 to 0.13.4 ([#996](https://github.com/vinayakkulkarni/tileserver-rs/issues/996)) ([4c3a00e](https://github.com/vinayakkulkarni/tileserver-rs/commit/4c3a00e7a9d982cf07090ac4a4d7cab1d86773fa))
* **deps:** bump rusqlite from 0.39.0 to 0.40.0 ([#994](https://github.com/vinayakkulkarni/tileserver-rs/issues/994)) ([126e288](https://github.com/vinayakkulkarni/tileserver-rs/commit/126e28851712b81ac445d42fab2a10c7faba1a95))
* **deps:** bump vue-tsc from 3.3.1 to 3.3.2 ([#997](https://github.com/vinayakkulkarni/tileserver-rs/issues/997)) ([55eef84](https://github.com/vinayakkulkarni/tileserver-rs/commit/55eef84b1683f8460c9cdc76314f7dbfb1b3cf82))
* **deps:** bump wrangler from 4.93.1 to 4.94.0 ([#980](https://github.com/vinayakkulkarni/tileserver-rs/issues/980)) ([40b8264](https://github.com/vinayakkulkarni/tileserver-rs/commit/40b826415df609a9263b159bfd453708535ebca1))
* **deps:** bump wrangler from 4.94.0 to 4.95.0 ([#1020](https://github.com/vinayakkulkarni/tileserver-rs/issues/1020)) ([8f7457b](https://github.com/vinayakkulkarni/tileserver-rs/commit/8f7457bde01a357a43d6ddd2dc56085b30dd5196))
* **release:** drop version-file to stop overwriting cargo.toml ([#1030](https://github.com/vinayakkulkarni/tileserver-rs/issues/1030)) ([e8053e2](https://github.com/vinayakkulkarni/tileserver-rs/commit/e8053e2274b0358e096c227543aded78750498ee))
* **release:** scan entire repo for tileserver-rs changelog ([#1027](https://github.com/vinayakkulkarni/tileserver-rs/issues/1027)) ([fff242b](https://github.com/vinayakkulkarni/tileserver-rs/commit/fff242b573ecf96e4b08a7a8f86bf22bdcb92ec4))
* **release:** use simple release-type for root pkg to skip workspace sync ([#1028](https://github.com/vinayakkulkarni/tileserver-rs/issues/1028)) ([b661450](https://github.com/vinayakkulkarni/tileserver-rs/commit/b66145096ab71a540a496b602f4b2d9bc6749215))


### Documentation

* **claude:** codify A2 operator-list pattern as rule [#20](https://github.com/vinayakkulkarni/tileserver-rs/issues/20) ([cc84571](https://github.com/vinayakkulkarni/tileserver-rs/commit/cc84571a7f73764a91292dea3bc1738c312d79dd))


### Miscellaneous

* **deps:** bump pnpm 11.1.2 -&gt; 11.3.0 in packageManager ([ec4693c](https://github.com/vinayakkulkarni/tileserver-rs/commit/ec4693cd2136926160486aa916f530a1cab6f710))
* **deps:** bump Rust + pnpm packageManager to latest ([12d9a20](https://github.com/vinayakkulkarni/tileserver-rs/commit/12d9a20858e8253c9149894b46723964106c9e58))
* **deps:** bump tracing-opentelemetry 0.32.1 -&gt; 0.33.0 and drop git patch ([0ff4e2e](https://github.com/vinayakkulkarni/tileserver-rs/commit/0ff4e2e5b592e7aa0e9814b17a6d37f0badf0b8e))
* **release:** include apps/client in release notes + relax minimumReleaseAge ([#1025](https://github.com/vinayakkulkarni/tileserver-rs/issues/1025)) ([d25d2de](https://github.com/vinayakkulkarni/tileserver-rs/commit/d25d2de3ddb8d7af4edd07202c6997323faac0ed))

## [2.29.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.28.0...v2.29.0) (2026-05-22)


### Features

* **admin:** expose loaded config as TOML via GET /__admin/config ([de2798d](https://github.com/vinayakkulkarni/tileserver-rs/commit/de2798d1453d5b7eedf37235e693fa226bb76966))
* **config:** move config schema catalog into rust + drift detection ([77de215](https://github.com/vinayakkulkarni/tileserver-rs/commit/77de21589f16ddb54fe8a83141d9772b12f00b73))
* **mcp:** add Model Context Protocol server with stdio and HTTP transports ([842eb5a](https://github.com/vinayakkulkarni/tileserver-rs/commit/842eb5a67f8fecebc1c3f2b7c40c3991d28de321))
* **mcp:** add Model Context Protocol server with stdio and HTTP transports ([#943](https://github.com/vinayakkulkarni/tileserver-rs/issues/943)) ([4f21e1a](https://github.com/vinayakkulkarni/tileserver-rs/commit/4f21e1acba77e548512c87644cf1788e64aa90e7))
* **mcp:** admin REST endpoints + OpenAPI Admin tag for OAuth store ([5979fd5](https://github.com/vinayakkulkarni/tileserver-rs/commit/5979fd50a8c86e4891ca53b75826283259111f02)), closes [#943](https://github.com/vinayakkulkarni/tileserver-rs/issues/943)
* **mcp:** hand-rolled OAuth 2.0 DCR for claude.ai connectors ([74a3a80](https://github.com/vinayakkulkarni/tileserver-rs/commit/74a3a808299fa843371a78405fc9f5f72995e566))
* **mcp:** pluggable OAuth store with optional SQLite persistence ([9516932](https://github.com/vinayakkulkarni/tileserver-rs/commit/951693267d18f60d3c592e2837245fbf8803993a))
* **mcp:** strict CORS, prompt templates, and coverage CI inclusion ([dce6a35](https://github.com/vinayakkulkarni/tileserver-rs/commit/dce6a3505f2ec400234b9741400e36310684100f))


### Bug Fixes

* **deps:** complete otel 0.32 family — swap text-exporter for official opentelemetry-prometheus ([#925](https://github.com/vinayakkulkarni/tileserver-rs/issues/925)) ([0c52d30](https://github.com/vinayakkulkarni/tileserver-rs/commit/0c52d30760d1f764eb0269b10193b02dee87dab6))
* **mcp:** gate postgres/stac absence tests on feature off ([94ec637](https://github.com/vinayakkulkarni/tileserver-rs/commit/94ec637ca43d10f53068ac3cd429e3ba86a6e2b5))
* **mcp:** suppress dead_code on Cli.command without runtime placeholder ([ef3a2fd](https://github.com/vinayakkulkarni/tileserver-rs/commit/ef3a2fd66d3bec1de9fad0a0b50dea10f5dfd6d2))
* **mcp:** tighten oauth + bearer flows per oracle review ([c7b7113](https://github.com/vinayakkulkarni/tileserver-rs/commit/c7b7113faae02e5a8f6e3b980fac139609421854))


### Miscellaneous

* **changelog:** consolidate legacy root into crates/tileserver-rs and add redirect ([#880](https://github.com/vinayakkulkarni/tileserver-rs/issues/880)) ([1673bb5](https://github.com/vinayakkulkarni/tileserver-rs/commit/1673bb56564673d30c34413ebbad2dd4b6dc490b))
* **deps:** upgrade vite to 8, mlt-core to 0.9, cql2 to 0.5.6 ([#916](https://github.com/vinayakkulkarni/tileserver-rs/issues/916)) ([74a4b68](https://github.com/vinayakkulkarni/tileserver-rs/commit/74a4b680e77cd4dcef1ca34082e6dcb92a3a2ffc))


### Code Refactoring

* **mcp:** move startup wiring into lib for testability + coverage ([27f63c5](https://github.com/vinayakkulkarni/tileserver-rs/commit/27f63c57a329c600b5547310a9d2bfaab9e4281d))

## [2.28.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.27.0...v2.28.0) (2026-05-06)


### Features

* **telemetry:** add Prometheus /metrics endpoint via OpenTelemetry bridge ([#870](https://github.com/vinayakkulkarni/tileserver-rs/issues/870)) ([d9bc2a8](https://github.com/vinayakkulkarni/tileserver-rs/commit/d9bc2a89e548385a5610ee2d71d0dbafe744c166))

## [2.27.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.26.4...v2.27.0) (2026-04-26)


### Features

* **benchmarks:** real-world grid mode + deploy/ split + bench refresh ([243c3e7](https://github.com/vinayakkulkarni/tileserver-rs/commit/243c3e73d131edaa464f4843a007bff007531d8c))


### Bug Fixes

* **sources:** make raster feature compile standalone without postgres ([114b7e9](https://github.com/vinayakkulkarni/tileserver-rs/commit/114b7e99d589be1b16d05b8a145c3907bd789cac))


### Performance Improvements

* **bench:** add benches for stac, cog, postgres, frontend, duckdb, geoparquet features ([67ade59](https://github.com/vinayakkulkarni/tileserver-rs/commit/67ade59cca68497f73e9e10eb71e9265e0609c3e))
* **benches:** add style-rewrite bench + audit cache/mlt/raster ([c675857](https://github.com/vinayakkulkarni/tileserver-rs/commit/c675857a459820ba297c964de5cf142ee4b25930))

## [2.26.4](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.26.3...v2.26.4) (2026-04-23)


### Bug Fixes

* **deps:** bump vue from 3.5.32 to 3.5.33 ([424abe8](https://github.com/vinayakkulkarni/tileserver-rs/commit/424abe8))


### Code Refactoring

* **client:** swap markstream-vue for @comark/nuxt ([78e19fc](https://github.com/vinayakkulkarni/tileserver-rs/commit/78e19fc))


### Miscellaneous

* **deps:** bump workspace catalogs + align lockfiles ([9323f70](https://github.com/vinayakkulkarni/tileserver-rs/commit/9323f70))

## [2.26.3](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.26.2...v2.26.3) (2026-04-22)


### Bug Fixes

* **tests:** resolve data/ paths relative to workspace root after crate move ([84c9743](https://github.com/vinayakkulkarni/tileserver-rs/commit/84c9743539f8e647f30bb602e7016f27b8f65515))


### Code Refactoring

* **workspace:** move tileserver-rs crate to crates/tileserver-rs/ ([11c3afb](https://github.com/vinayakkulkarni/tileserver-rs/commit/11c3afb4200bae564505865a71d14c43dc92dd50))

## [2.26.2](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.26.1...v2.26.2) (2026-04-21)


### Bug Fixes

* **deps:** bump ndarray from 0.16.1 to 0.17.2 ([1513b79](https://github.com/vinayakkulkarni/tileserver-rs/commit/1513b79b18b566016a3ec637c73e154684616d36))
* **deps:** bump ndarray from 0.16.1 to 0.17.2 ([039aef1](https://github.com/vinayakkulkarni/tileserver-rs/commit/039aef114986a1b929df88f7ce008b1fdfc22c13))
* **deps:** bump pmtiles from 0.21.0 to 0.23.0 ([dfb145d](https://github.com/vinayakkulkarni/tileserver-rs/commit/dfb145dcf39f937eea234d51e4afcc92062f804d))
* **deps:** bump pmtiles from 0.21.0 to 0.23.0 ([f759bd4](https://github.com/vinayakkulkarni/tileserver-rs/commit/f759bd4167ec6f09677ba842c7cf8d8db189a664))


### Documentation

* **deps:** document why geo stays at 0.32 (blocked by cql2 transitive) ([236864b](https://github.com/vinayakkulkarni/tileserver-rs/commit/236864b21dc226f6d04460d8fffc911949849f13))
* **deps:** link to upstream cql2-rs issue [#199](https://github.com/vinayakkulkarni/tileserver-rs/issues/199) in geo constraint comment ([94c1708](https://github.com/vinayakkulkarni/tileserver-rs/commit/94c1708b10978c8761393d5771d07d5d257b8eb3))


### Miscellaneous

* **ci:** switch dependabot to bun ecosystem + sync lockfiles ([a94afb7](https://github.com/vinayakkulkarni/tileserver-rs/commit/a94afb70e3fec3a4765598ff445db7617f175ac8))
* **deps-dev:** bump @tailwindcss/postcss from 4.2.2 to 4.2.3 ([c964392](https://github.com/vinayakkulkarni/tileserver-rs/commit/c9643923a519c09562572be716ac3b6df1b10070))
* **deps-dev:** bump @tailwindcss/postcss from 4.2.2 to 4.2.3 ([ec6a0dc](https://github.com/vinayakkulkarni/tileserver-rs/commit/ec6a0dc1cbea22aa710e326af29c00c5edf16150))
* **deps-dev:** bump eslint-plugin-oxlint from 1.60.0 to 1.61.0 ([79d1321](https://github.com/vinayakkulkarni/tileserver-rs/commit/79d1321412cad412f5bb91e1bfc48cbf412bec79))
* **deps-dev:** bump eslint-plugin-oxlint from 1.60.0 to 1.61.0 ([e1120c1](https://github.com/vinayakkulkarni/tileserver-rs/commit/e1120c137922b2bb55a9a1f9ebf8843a9f319d52))
* **deps-dev:** bump oxlint from 1.60.0 to 1.61.0 ([453b747](https://github.com/vinayakkulkarni/tileserver-rs/commit/453b747749815709a2d63a3a538405f4e1fad80f))
* **deps-dev:** bump oxlint from 1.60.0 to 1.61.0 ([208e4bb](https://github.com/vinayakkulkarni/tileserver-rs/commit/208e4bb9c5861d9fa48043477e75bdb134fc6f51))
* **deps-dev:** bump tailwindcss from 4.2.2 to 4.2.3 ([0c43f5e](https://github.com/vinayakkulkarni/tileserver-rs/commit/0c43f5e7e90e7e23e7a8e5c8e18625d09081ffc4))
* **deps-dev:** bump tailwindcss from 4.2.2 to 4.2.3 ([f050509](https://github.com/vinayakkulkarni/tileserver-rs/commit/f050509e48964e4350d409aca78a06522de5b549))
* **deps:** sync compatible Cargo.lock bumps + bun catalog bumps ([064dfa3](https://github.com/vinayakkulkarni/tileserver-rs/commit/064dfa369226e284b22dce087156d190bb8cea4a))
* **homebrew:** update formula to v2.26.1 ([18d3916](https://github.com/vinayakkulkarni/tileserver-rs/commit/18d391613726fe0bcdf87293be336839edab79b6))

## [2.26.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.26.0...v2.26.1) (2026-04-21)


### Bug Fixes

* **ci:** remove double -fast suffix in merge-fast Inspect image step ([778dbc4](https://github.com/vinayakkulkarni/tileserver-rs/commit/778dbc414902635306f0d08275ed794d35027289))
* **deps:** bump dependabot/fetch-metadata from 3.0.0 to 3.1.0 ([2491ce9](https://github.com/vinayakkulkarni/tileserver-rs/commit/2491ce91c4fd868589c84c235e9ad15bfbd0a1bc))
* **deps:** bump dependabot/fetch-metadata from 3.0.0 to 3.1.0 ([f0736b8](https://github.com/vinayakkulkarni/tileserver-rs/commit/f0736b81570d4265e3a1964ac84de42f53d556e5))
* **ogc:** strip whitespace in CQL2 round-trip canonicaliser ([e3e1a7d](https://github.com/vinayakkulkarni/tileserver-rs/commit/e3e1a7d7a3b702822749c2a7669abebcba2e4eeb))


### Miscellaneous

* **deps-dev:** update @tailwindcss/postcss requirement ([cf414b8](https://github.com/vinayakkulkarni/tileserver-rs/commit/cf414b84a2570d0089253cd21e3836dcd8c5e962))
* **deps-dev:** update @tailwindcss/postcss requirement from ^4.2.2 to ^4.2.3 ([4b6d9a9](https://github.com/vinayakkulkarni/tileserver-rs/commit/4b6d9a9e0e3b40e5a9667affd4b72172b5d7c1f1))
* **deps-dev:** update eslint-plugin-oxlint requirement ([fbffc89](https://github.com/vinayakkulkarni/tileserver-rs/commit/fbffc898b75392cd42e5038b6bc40e6a2220c438))
* **deps-dev:** update eslint-plugin-oxlint requirement from ^1.60.0 to ^1.61.0 ([7142ee5](https://github.com/vinayakkulkarni/tileserver-rs/commit/7142ee5f922eac0a9162cc35f21c2ff01eba448e))
* **deps-dev:** update tailwindcss requirement from ^4.2.2 to ^4.2.3 ([a645c4f](https://github.com/vinayakkulkarni/tileserver-rs/commit/a645c4f3cfddd4db0225890d88b9466d7472a1f7))
* **deps-dev:** update tailwindcss requirement from ^4.2.2 to ^4.2.3 ([5b79b33](https://github.com/vinayakkulkarni/tileserver-rs/commit/5b79b338f7e4c1456ced891f5f998b9555e08950))
* **homebrew:** update formula to v2.26.0 ([ba5ea80](https://github.com/vinayakkulkarni/tileserver-rs/commit/ba5ea803260c79057ce7b7aeca5b2ea478b91099))

## [2.26.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.25.1...v2.26.0) (2026-04-20)


### Features

* **raster:** add 8 pixel-selection methods + STAC metadata preservation ([689852a](https://github.com/vinayakkulkarni/tileserver-rs/commit/689852a84df65ef20285a388a1ca8f9b13ca8d40))
* **raster:** band math via ?expression=... on raster tiles ([9f85baf](https://github.com/vinayakkulkarni/tileserver-rs/commit/9f85baff14577e7286e7fcada14352c37140471b))
* **raster:** introduce RasterImage type for array-backed pipeline ([e87405f](https://github.com/vinayakkulkarni/tileserver-rs/commit/e87405fbaf68985699ab50886d7967ce12a79cd6))
* **raster:** moka-cached GDAL Dataset handles across mosaic calls ([66ed174](https://github.com/vinayakkulkarni/tileserver-rs/commit/66ed174fb0448bc9dcde8edc4f188f47f0edd446))


### Bug Fixes

* **ci:** restore mbgl-sys as independent release-please package ([4d04e14](https://github.com/vinayakkulkarni/tileserver-rs/commit/4d04e14798fd327836cabbd337a2ccd7b8b95928))
* **stac:** remove useless .into_iter() call flagged by Rust 1.95 clippy ([0ed31a3](https://github.com/vinayakkulkarni/tileserver-rs/commit/0ed31a38b3827a3efe36ef495257f7f164479766))


### Performance Improvements

* **cog:** select pre-computed overview level to match tile resolution ([3852ff7](https://github.com/vinayakkulkarni/tileserver-rs/commit/3852ff7adfd416270e6a0245243dc2d5a343dcc8))
* **stac:** parallelise mosaic asset rendering with futures::join_all ([b3e3eac](https://github.com/vinayakkulkarni/tileserver-rs/commit/b3e3eacf4392340dfdfa5d6f6961c4e2f740f02b))


### Documentation

* **benchmarks:** add end-to-end COG comparison vs titiler (post-commit-9) ([f043e50](https://github.com/vinayakkulkarni/tileserver-rs/commit/f043e50f0d04f674f0febc472ab49b2c53a57a66))
* **raster:** document resampling + pixel selection; rustdoc every variant ([be551a1](https://github.com/vinayakkulkarni/tileserver-rs/commit/be551a1849cff8ca7977e32a879ab10dee810d5c))


### Miscellaneous

* **homebrew:** update formula to v2.25.1 ([c3019cc](https://github.com/vinayakkulkarni/tileserver-rs/commit/c3019cc8d24a82248d300dca7fbfe80062bfb656))

## [2.25.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.25.0...v2.25.1) - 2026-04-19

### Fixed

- *(ci)* supply mbgl-sys binaries to release-plz so verify succeeds

### Other

- *(release-plz)* use semantic chore/release-plz- branch prefix
- *(lint-branch)* allow release-plz automated branches
- Merge pull request #791 from vinayakkulkarni/feat/include-stac-in-default-docker-builds
- *(marketing)* run bun lint:fix + format on agent-generated code
- Merge pull request #790 from vinayakkulkarni/feat/mlt-core-0-7
- *(homebrew)* update formula to v2.25.0

## [2.25.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.24.0...v2.25.0) (2026-04-18)


### Features

* **ogc:** add OGC API Features for PostGIS sources ([#781](https://github.com/vinayakkulkarni/tileserver-rs/pull/781)) — full Core read API, CRS transforms, CQL2 filtering, transactions (CRUD), and schema introspection via `/ogc/collections/*` routes. Compatible with QGIS, ArcGIS, FME, and any OGC-compliant client. Security: two-layer SQL injection defence (property allow-list + round-trip canonicalisation gate). All writes opt-in per table via `writable = true`. Specification: OGC API – Features Parts 1–5.
* **sources:** add STAC catalog-driven COG discovery ([#782](https://github.com/vinayakkulkarni/tileserver-rs/pull/782)) — three operational modes: static discovery (ingests STAC items at startup), dynamic per-tile discovery (fresh bbox search per tile), and multi-asset mosaic compositing (overlay multiple items per tile). Supports Element84, Microsoft Planetary Computer, and any STAC-compliant API. Typed parsing via the `stac` crate.
* **benchmarks:** add OGC + STAC benchmark suites and titiler competitor — 30s warmup + 60s measurement at z8–z14. Protocol support matrix (✓/✗/◐) at top of every run showing how tileserver-rs compares to martin, tileserver-gl, pg_tileserv, and titiler across 8 tile types.
* **marketing:** reposition as swiss-army-knife for geospatial data — 20 features now grouped into 5 categories (Data formats / Rendering / Developer experience / Deployment / Intelligence) with a new comparison table.


### Bug Fixes

* **ogc:** correct CQL2 filter + transaction property binding bugs — transactions now bind numeric JSON values with `($N::text::numeric)` cast so Postgres infers target column type; integer-looking JSON Numbers bound as `i64` for `bigint` columns, `f64` for `double precision`.
* **stac:** anchor discovery bbox + wrap remote COG hrefs with `/vsicurl/` — new `stac_bbox` SourceConfig field prevents Element84's default index-order ranking from anchoring discovery to wrong region (was Hudson Bay by default). GDAL COG paths now prefixed with `/vsicurl/` for HTTP(S) or `/vsis3/` for S3 so Dataset::open range-reads instead of full-download.
* **stac:** composite_mosaic actually composites per documented priority — Phase 3 mosaic now reverse-iterates assets so first (highest priority) ends up painted on top.
* **postgres:** dedup POINT features at tile boundaries — `build_tile_query()` branches WHERE envelope on geometry type: POINT/MULTIPOINT use unbuffered envelope (each point in exactly one tile), lines/polygons use buffered envelope (seamless across seams).
* **mbtiles:** collapse nested if into match guard (Rust 1.95 clippy `collapsible_match`).
* **routes:** box `IndexEntry::Data` variant to fix `large_enum_variant` clippy lint.
* **client:** update API link description from Swagger UI to Scalar.
* **ci:** state mbgl-sys version explicitly on leaf import — workaround for cargo edge case where `{ workspace = true }` alone doesn't always carry version through manifest verification (cargo#13691).
* **ci:** unblock release-plz for binary crate — add `publish = false` + `git_only = true` for tileserver-rs so `cargo package` baseline comparison works.


### Documentation

* **ogc:** add OGC API Features guide + README + marketing entry — includes conformance classes, CRS transforms, CQL2 filtering, transactions, schemas, security notes, and example curl commands.
* **stac:** add STAC guide + README + marketing entry — documents static discovery, dynamic per-tile, and multi-asset mosaic modes.
* **all:** de-jargon OGC/STAC/MLT guides — replace internal Phase/Part terminology with user-facing feature names (Core/CRS/Filter/Transactions/Schemas for OGC; Static discovery/Dynamic per-tile discovery/Multi-asset mosaic for STAC). Official OGC spec references preserved in "Specifications" tables.


### Miscellaneous

* **deps:** bump compatible Rust dependency ranges + JS workspace catalogs to latest minor/patch versions.
* **deps:** add `stac` crate v0.17 for typed catalog parsing.
* **ci:** migrate from release-please to release-plz for versioning automation.
* **dev:** add postgres-dev docker compose + seeded OGC test data (12 cities, 9 countries from Natural Earth, 3 roads, 250 buildings) for local development.
* **homebrew:** update formula to v2.24.0.


## [2.24.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.23.0...v2.24.0) (2026-04-08)


### Features

* **api:** replace Swagger UI with Scalar API Reference ([#769](https://github.com/vinayakkulkarni/tileserver-rs/issues/769)) ([a220716](https://github.com/vinayakkulkarni/tileserver-rs/commit/a220716fc9e49df8115d3dde3f1268c222407dcc))
* **sources:** add cloud object storage support (S3/Azure/GCS) ([#766](https://github.com/vinayakkulkarni/tileserver-rs/issues/766)) ([fac2924](https://github.com/vinayakkulkarni/tileserver-rs/commit/fac2924e40e75a50869bb2a6483dd9c44f889c68))


### Bug Fixes

* **ci:** change mbgl-sys release-type from rust to simple ([056873c](https://github.com/vinayakkulkarni/tileserver-rs/commit/056873c54e2a40326aefdbf9879afde36c26bc6f))
* **ci:** disable cargo-workspace plugin merge to allow independent mbgl-sys versioning ([85093e0](https://github.com/vinayakkulkarni/tileserver-rs/commit/85093e08897bb8c0b52dfba8f920c28e9cda270e))
* **ci:** read mbgl-sys version from manifest, revert to 0.1.3 ([2db6ada](https://github.com/vinayakkulkarni/tileserver-rs/commit/2db6ada8a9d2de269e741512f58fe58d7282a832))
* **ci:** remove cargo-workspace plugin entirely to prevent mbgl-sys version collision ([6c4360f](https://github.com/vinayakkulkarni/tileserver-rs/commit/6c4360f581008e93f0950880f4c1170695895f99))
* **ci:** remove mbgl-sys from release-please to prevent version collision ([e01ce92](https://github.com/vinayakkulkarni/tileserver-rs/commit/e01ce920baa0ed3b02d606e04bd635c8f5a5de11))


### Miscellaneous

* **deps:** bump reka-ui ^2.9.5, eslint-plugin-oxlint ^1.59.0, vite ^8.0.7 ([58c6b3b](https://github.com/vinayakkulkarni/tileserver-rs/commit/58c6b3b3da016eb1ca3232eb9df42323ef01e0ac))
* **homebrew:** update formula to v2.23.0 ([ac4b769](https://github.com/vinayakkulkarni/tileserver-rs/commit/ac4b769e18e0d676454e95ff9a84c2901d450902))

## [2.23.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.22.0...v2.23.0) (2026-04-07)


### Features

* **cache:** add [cache] config section and wire into SourceManager + admin ([a735f3a](https://github.com/vinayakkulkarni/tileserver-rs/commit/a735f3ada2c7276476b7ba216200619716c14a55))
* **cache:** extract TileCache to src/cache.rs as always-available global cache ([8297359](https://github.com/vinayakkulkarni/tileserver-rs/commit/829735907e4d93ad39929e36237c44cafdac1f25))
* **render,cache:** polygon fill, GeoJSON overlays, and global tile cache ([#749](https://github.com/vinayakkulkarni/tileserver-rs/issues/749)) ([c83897c](https://github.com/vinayakkulkarni/tileserver-rs/commit/c83897c717e44d694d1b965d43fe087ef88cda4f))


### Bug Fixes

* **ci:** add --no-default-features to coverage workflow ([2f34527](https://github.com/vinayakkulkarni/tileserver-rs/commit/2f345272e691d5bd7f609df21bedc3bdfd3f7aea))
* **ci:** add setup-node@v4 with Node 24 for ESLint 10.2 compatibility ([e56a1d5](https://github.com/vinayakkulkarni/tileserver-rs/commit/e56a1d5bcb6a8103af6361b448146a9e9e4e0797))
* **ci:** eliminate race condition in release workflows ([#742](https://github.com/vinayakkulkarni/tileserver-rs/issues/742)) ([98697e0](https://github.com/vinayakkulkarni/tileserver-rs/commit/98697e08ebfba96c6a6a098d561d230cd1a36909))
* **ci:** remove nonexistent http feature and fix --ignore-filename-regex ([62ed0cf](https://github.com/vinayakkulkarni/tileserver-rs/commit/62ed0cf89671b8c4af2490b08c8621774407ae2e))
* **ci:** run coverage across all feature combinations ([4d99da9](https://github.com/vinayakkulkarni/tileserver-rs/commit/4d99da925226b23a35e61cce04936565edabfb6c))
* **client:** all issues from vue and nuxt skills resolved ([38f38d9](https://github.com/vinayakkulkarni/tileserver-rs/commit/38f38d90de79c9c6c156d3d369b77af563cd6700))
* **client:** externalize optional v-maplibre peer deps in rollup ([adec207](https://github.com/vinayakkulkarni/tileserver-rs/commit/adec207d5078d44159b138a55f9375dfd660040a))
* **deps:** pin [@luma](https://github.com/luma).gl/engine to ~9.2.6 (tilde) to match deck.gl peer ([8f2ac2b](https://github.com/vinayakkulkarni/tileserver-rs/commit/8f2ac2b3d990a3d97600fa4f292cba283f74d07b))
* **deps:** revert [@luma](https://github.com/luma).gl/engine to ^9.2.6 to match deck.gl peer dep ([cc604d9](https://github.com/vinayakkulkarni/tileserver-rs/commit/cc604d950ac1211dfa9974d1a8f4e6e2aefdab4a))
* **duckdb:** support all WKB geometry types, not just points ([c095bd0](https://github.com/vinayakkulkarni/tileserver-rs/commit/c095bd09a83c2b6b0314666454c1662dbf1f924c)), closes [#736](https://github.com/vinayakkulkarni/tileserver-rs/issues/736)
* resolve 13 code review issues + duckdb geometry support ([#759](https://github.com/vinayakkulkarni/tileserver-rs/issues/759)) ([f74a545](https://github.com/vinayakkulkarni/tileserver-rs/commit/f74a5451a17f6268b582a219e6ac980d76d1b80b))
* **sources:** handle TileType::Mlt from pmtiles 0.21.0, bump deps ([a77d8e1](https://github.com/vinayakkulkarni/tileserver-rs/commit/a77d8e173d87760dc61fdc04ac060c07e111f085))
* **test:** remove needless borrow in cli test (clippy) ([e6ce338](https://github.com/vinayakkulkarni/tileserver-rs/commit/e6ce3385c3f59a71f93ccc019921bde3cc942d2f))
* **test:** update error display tests to match lowercased messages ([4695f01](https://github.com/vinayakkulkarni/tileserver-rs/commit/4695f010fa28df830703d627d21cabdf338563af))


### Miscellaneous

* bump dependencies ✨ ([4f34b30](https://github.com/vinayakkulkarni/tileserver-rs/commit/4f34b30959ac43c1dcb4ad4569c1b192f2872a9e))
* **deps:** bump actions/setup-node from v4 to v6 ([65b00a5](https://github.com/vinayakkulkarni/tileserver-rs/commit/65b00a549432cbe58d00c875d112c8115cf9aed7))
* **deps:** bump oxlint ^1.59.0, oxfmt ^0.44.0, shadcn-nuxt ^2.5.3 ([3751370](https://github.com/vinayakkulkarni/tileserver-rs/commit/3751370dbded1770ccbd760a6e6ae5a47c0d39bb))
* **deps:** update docs lockfile ([997ce55](https://github.com/vinayakkulkarni/tileserver-rs/commit/997ce55ec0e212b285397aa38bac500e459bbeff))
* **docs:** bump dependencies ✨ ([dd6649d](https://github.com/vinayakkulkarni/tileserver-rs/commit/dd6649d3bbca0e88377c46bfffa5928cfc0ebe6b))
* remove unused catalog section from root package.json ([34ba91e](https://github.com/vinayakkulkarni/tileserver-rs/commit/34ba91e4c55987e4ddc1dfd55528452f7168e3d5))


### Code Refactoring

* fix 13 Oracle code review issues across src/ ([019cb60](https://github.com/vinayakkulkarni/tileserver-rs/commit/019cb60076fb41105a165ed4a999fd44435f78dc))
* **render,sources:** remove stale #[allow(dead_code)] annotations ([9587bfa](https://github.com/vinayakkulkarni/tileserver-rs/commit/9587bfa6f0fa6f31f215fc9fd217f048cb2405b8))

## [2.22.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.21.1...v2.22.0) (2026-04-03)


### Features

* **docker:** enable geoparquet feature in Docker builds ([f6c7688](https://github.com/vinayakkulkarni/tileserver-rs/commit/f6c7688325974b065d4c17d11b585e3958e41f6e))


### Miscellaneous

* **docker:** remove redundant default features from FEATURES arg ([fd7593d](https://github.com/vinayakkulkarni/tileserver-rs/commit/fd7593dc48f54105257c4c7d51f1e6c2a1afb776))
* **homebrew:** update formula to v2.21.1 ([678090b](https://github.com/vinayakkulkarni/tileserver-rs/commit/678090b51576d45c1c8f4acc12119bcd9b0c60c7))

## [2.21.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.21.0...v2.21.1) (2026-04-03)


### Bug Fixes

* **ci:** auto-build native libs on mbgl-sys tag and add download retries ([182ae29](https://github.com/vinayakkulkarni/tileserver-rs/commit/182ae291ecf4710cd4dec82ec49046c97d7c1385))
* **geoparquet:** correct polygon rendering at low zoom levels ([#738](https://github.com/vinayakkulkarni/tileserver-rs/issues/738)) ([b594685](https://github.com/vinayakkulkarni/tileserver-rs/commit/b594685f03a3e4997525fe120257add146317b23)), closes [#736](https://github.com/vinayakkulkarni/tileserver-rs/issues/736)


### Documentation

* **ai-chat:** update available models from Hermes to Qwen3 ([5e0b48f](https://github.com/vinayakkulkarni/tileserver-rs/commit/5e0b48f8bd82795a89fbe4cf09e6ac447c8366c4))

## [2.21.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.20.1...v2.21.0) (2026-04-01)


### Features

* **client:** make AI chat panel draggable with minimize/close ([a103299](https://github.com/vinayakkulkarni/tileserver-rs/commit/a103299fe6e89dabcac43b6d320b232ba2550528))
* **docs:** add Hot Reload, PostGIS, and GeoParquet features to landing page ([a405696](https://github.com/vinayakkulkarni/tileserver-rs/commit/a4056964aeb26131f8564c5a5a80692684a4a04f))
* **marketing:** add Configurable Caching to features grid ([a3d5503](https://github.com/vinayakkulkarni/tileserver-rs/commit/a3d5503e42aafbd3c7ce44f063ed4bdea21b4f21))


### Bug Fixes

* **ci:** add workflow_dispatch to release-please for manual mbgl-sys publish ([9ea2424](https://github.com/vinayakkulkarni/tileserver-rs/commit/9ea2424fe609b5d76ec51695ff1953c3d9e19e64))
* **ci:** allow publish-mbgl-sys to run when release-please fails ([274fe9f](https://github.com/vinayakkulkarni/tileserver-rs/commit/274fe9fd6f9c2e931f4c60bc055f43f428e6260e))
* **ci:** use official crates-io-auth-action for trusted publishing ([65d03bd](https://github.com/vinayakkulkarni/tileserver-rs/commit/65d03bde56dc88958bd16c5e1c276ba3fc63a0bd))
* **ci:** use POST with JSON body for crates.io OIDC token exchange ([c37eb11](https://github.com/vinayakkulkarni/tileserver-rs/commit/c37eb11cef591ad8d595326c2f95f4559b51fdad))
* **docs:** update lockfile after dependency upgrades ([2ee54d6](https://github.com/vinayakkulkarni/tileserver-rs/commit/2ee54d60e3743799a2ddce70cb37fbd2da5c0170))


### Documentation

* eslint-plugin-oxlint/oxlint ^1.58.0, reka-ui ^2.9.3, wrangler ^4.79.0 ([928235b](https://github.com/vinayakkulkarni/tileserver-rs/commit/928235b792200166ecde56619efaba2f292b376b))


### Miscellaneous

* **deps:** update Rust and frontend dependencies ([928235b](https://github.com/vinayakkulkarni/tileserver-rs/commit/928235b792200166ecde56619efaba2f292b376b))

## [2.20.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.20.0...v2.20.1) (2026-03-30)


### Bug Fixes

* **ci:** make build-mbgl-native workflow idempotent for re-runs ([41b0df2](https://github.com/vinayakkulkarni/tileserver-rs/commit/41b0df28254640e3e42c547ccf4310ace11020af))
* **ci:** use OIDC token exchange for crates.io trusted publishing ([def0bfb](https://github.com/vinayakkulkarni/tileserver-rs/commit/def0bfb65f2fd62ef2fd2e99180a184c102028f0))
* **deps:** bump dependabot/fetch-metadata from 2.5.0 to 3.0.0 ([5552388](https://github.com/vinayakkulkarni/tileserver-rs/commit/5552388b4810123250496e1e24b1d7bd3e8e81b4))
* **deps:** bump dependabot/fetch-metadata from 2.5.0 to 3.0.0 ([#725](https://github.com/vinayakkulkarni/tileserver-rs/issues/725)) ([5552388](https://github.com/vinayakkulkarni/tileserver-rs/commit/5552388b4810123250496e1e24b1d7bd3e8e81b4))

## [2.20.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.19.0...v2.20.0) (2026-03-30)


### Features

* **client:** replace Hermes models with Qwen3 lineup for LLM chat ([8defec7](https://github.com/vinayakkulkarni/tileserver-rs/commit/8defec760e6368b40663b9ff438d7c598ae8df64))
* **mbgl-sys:** add prebuilt feature and CI workflow for native library distribution ([6c0472d](https://github.com/vinayakkulkarni/tileserver-rs/commit/6c0472d698abc785b4383a5794b817be952183f6))
* **mlt:** upgrade mlt-core 0.4→0.6 with full API migration ([07206b6](https://github.com/vinayakkulkarni/tileserver-rs/commit/07206b68bdd8034e2a6a8aede6d1b5f15f375b62))


### Bug Fixes

* **ci:** add MapLibre link-time dependencies to Rust CI ([0d51bd7](https://github.com/vinayakkulkarni/tileserver-rs/commit/0d51bd766ed14461bf6aafbba74930f772581f2c))
* **ci:** increase Rust CI timeout to 90min to prevent test cancellation ([9ceedb8](https://github.com/vinayakkulkarni/tileserver-rs/commit/9ceedb8eefa2ecb6ca345b34a65c7a153a112f4e))
* **ci:** normalize YAML indentation in release workflows ([7108613](https://github.com/vinayakkulkarni/tileserver-rs/commit/710861309e5d4c0f0033eec71865181347fe0a77))
* **ci:** use per-package include-component-in-tag for release-please ([8b12b6a](https://github.com/vinayakkulkarni/tileserver-rs/commit/8b12b6a1cc0825a6e68ecb9b44bb1501905ac738))
* **sources:** update duckdb import path after module rename ([0ae937a](https://github.com/vinayakkulkarni/tileserver-rs/commit/0ae937a4af5ffe857fa32233cbaf3878c0969ce9))


### Performance Improvements

* **ci:** remove redundant cargo check and release build from CI ([9087e43](https://github.com/vinayakkulkarni/tileserver-rs/commit/9087e4323b073ed40c68c94616d38bb57b8db3ab))
* **ci:** use pre-built MapLibre Native libs instead of rebuilding ([27055b1](https://github.com/vinayakkulkarni/tileserver-rs/commit/27055b1240f2358f04d52702c4cea359e37abaa6))
* use Vec::with_capacity on hot allocation paths ([e853443](https://github.com/vinayakkulkarni/tileserver-rs/commit/e85344374fcf8c4875e4e0bf774b920af968783c))


### Documentation

* add crates.io badges and prebuilt feature docs to READMEs ([54c9b10](https://github.com/vinayakkulkarni/tileserver-rs/commit/54c9b107f39c1634992a56da454aa3bcd898d236))
* add module-level documentation to source files ([d8a91f1](https://github.com/vinayakkulkarni/tileserver-rs/commit/d8a91f1c97162cad8e6268c24fcde9954fff981f))
* update documentation for project restructure ([7e799ff](https://github.com/vinayakkulkarni/tileserver-rs/commit/7e799ff1929433b157c72cbbecc6ea5f0f433377))


### Miscellaneous

* **deps:** update all dependency versions ([908f12a](https://github.com/vinayakkulkarni/tileserver-rs/commit/908f12ae3057bd9b5daa36b891e87ad3bcec243a))
* **deps:** update all dependency versions ([7c699a1](https://github.com/vinayakkulkarni/tileserver-rs/commit/7c699a15e3cb937c01753635b0dba1efe61fdc69))
* **deps:** update all dependency versions in source files ([273f639](https://github.com/vinayakkulkarni/tileserver-rs/commit/273f639a8e56ec8ca3cc06f96b1cafe49d89bb16))
* **homebrew:** update formula to v2.19.0 ([f9bb9b5](https://github.com/vinayakkulkarni/tileserver-rs/commit/f9bb9b551ac5252dac779bc47064108e41488e3e))


### Code Refactoring

* add #[must_use] on public pure functions ([f939663](https://github.com/vinayakkulkarni/tileserver-rs/commit/f939663fac3add4b2cc3f9c2351e8a4654553e62))
* add #[non_exhaustive] on public enums ([f722303](https://github.com/vinayakkulkarni/tileserver-rs/commit/f722303d860a824661d568e844355a101df3af2f))
* **client:** fix Vue/Nuxt anti-patterns — cleanup timers, API layer, types ([8a184f2](https://github.com/vinayakkulkarni/tileserver-rs/commit/8a184f246231ebce807d77791d7d2eafa8ad376a))
* fix Rust anti-patterns — eliminate clones, add with_capacity, must_use ([e59f742](https://github.com/vinayakkulkarni/tileserver-rs/commit/e59f742bb474c1deb32b2dffc23f3f9ef7b720fa))
* rename crate to mbgl-sys and restructure project layout ([4d292a6](https://github.com/vinayakkulkarni/tileserver-rs/commit/4d292a63b256912c6f834a06de6e1f29cb399a4f))
* replace index loop with windows(2) in draw_path ([d82b0b3](https://github.com/vinayakkulkarni/tileserver-rs/commit/d82b0b3013b8de64f2f7e4dc5dc1ce5735c6bcc4))
* replace unwrap with expect for better panic messages ([495c85f](https://github.com/vinayakkulkarni/tileserver-rs/commit/495c85f1b0e17c0a9739f49edf71da0d487d47b4))
* **routes:** extract route handlers from main.rs into modules ([6b3f8cb](https://github.com/vinayakkulkarni/tileserver-rs/commit/6b3f8cbb6200aaaa587fb762b7feb3c7e0b55dcb))

## [2.19.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.18.0...v2.19.0) (2026-03-19)


### Features

* **geoparquet:** support directory of parquet files + duckdb bbox vars ([f1642b3](https://github.com/vinayakkulkarni/tileserver-rs/commit/f1642b3dca3ad31c3ac320b830eb03129f167273)), closes [#711](https://github.com/vinayakkulkarni/tileserver-rs/issues/711)


### Bug Fixes

* **configs:** use relative paths instead of absolute paths ([d06f275](https://github.com/vinayakkulkarni/tileserver-rs/commit/d06f275083ebb2c5b1fff98d66efcadf48afa5ef))
* **deps:** bump actions/setup-node from 4 to 6 ([#697](https://github.com/vinayakkulkarni/tileserver-rs/issues/697)) ([a98875e](https://github.com/vinayakkulkarni/tileserver-rs/commit/a98875ef46e61ef75a7c9767883e6893a0710f94))
* **deps:** bump marocchino/sticky-pull-request-comment from 2 to 3 ([#698](https://github.com/vinayakkulkarni/tileserver-rs/issues/698)) ([6c76753](https://github.com/vinayakkulkarni/tileserver-rs/commit/6c76753b949473d3846ca988dbccc5e7dbf8d67b))
* **deps:** update better-sqlite3 requirement from ^12.6.2 to ^12.8.0 ([#701](https://github.com/vinayakkulkarni/tileserver-rs/issues/701)) ([0726308](https://github.com/vinayakkulkarni/tileserver-rs/commit/0726308f73e21c8a040bc33731277d36f363c773))
* **duckdb:** read column names after query execution ([754c7bf](https://github.com/vinayakkulkarni/tileserver-rs/commit/754c7bf75db4cb77e6248590dae414f3ccf4a145))
* **marketing:** fix malformed DuckDB feature card from rebase ([aa46b9a](https://github.com/vinayakkulkarni/tileserver-rs/commit/aa46b9acfb1af2b9692ec2030ecdcbef087f1316))


### Miscellaneous

* add overture styles and fix geoparquet config ([366ac4b](https://github.com/vinayakkulkarni/tileserver-rs/commit/366ac4b0785522519dc1b4519a96001e19386d91))
* **configs:** add DuckDB test config with Overture data ([8e59515](https://github.com/vinayakkulkarni/tileserver-rs/commit/8e5951540dc81fc277cfb75fa775a4ede17b8b25))
* **docs:** bump doc dependencies ✨ ([4b1754c](https://github.com/vinayakkulkarni/tileserver-rs/commit/4b1754ceb3793c352c21f02e623fc75e2a0bd1ca))
* **homebrew:** update formula to v2.18.0 ([d1b631e](https://github.com/vinayakkulkarni/tileserver-rs/commit/d1b631e562319cb2ed32087c92929305b671b840))
* update docs lockfile ([540beda](https://github.com/vinayakkulkarni/tileserver-rs/commit/540bedae20c0090183a7e945d0f1c445a7b06e0a))
* update root lockfile ([db54797](https://github.com/vinayakkulkarni/tileserver-rs/commit/db5479714a2eb8b0ee826d6daadf53afc000bb75))


### Code Refactoring

* consolidate config files into configs/ directory ([028453b](https://github.com/vinayakkulkarni/tileserver-rs/commit/028453bb2047a06d9d05707782c2f38a051eb8e8))

## [2.18.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.17.3...v2.18.0) (2026-03-19)


### Features

* **sources:** add duckdb source for sql-driven tile generation ([#707](https://github.com/vinayakkulkarni/tileserver-rs/issues/707)) ([97b8997](https://github.com/vinayakkulkarni/tileserver-rs/commit/97b8997808d854f0ce6227ff95a724a80d3bfb16))
* **sources:** add geoparquet source for serving tiles from parquet files ([#706](https://github.com/vinayakkulkarni/tileserver-rs/issues/706)) ([7daa62d](https://github.com/vinayakkulkarni/tileserver-rs/commit/7daa62db73820540715ce8b5639fed254cd45f55))


### Bug Fixes

* allow payloadExtraction & clean up lockfile ([7170a7e](https://github.com/vinayakkulkarni/tileserver-rs/commit/7170a7e812384d4bcb5140a4a978f2bad273fac3))
* **ci:** use Node.js for nuxi generate to avoid JSC stack overflow ([95fbe68](https://github.com/vinayakkulkarni/tileserver-rs/commit/95fbe68fe21bc715ae663ce0e276216886bff42e))


### Performance Improvements

* **render:** use proper PNG compression and eliminate unnecessary buffer clones ([4b33776](https://github.com/vinayakkulkarni/tileserver-rs/commit/4b33776268963f994022ffa55ba9e535dd39da09))


### Documentation

* add render pool configuration section ([46b65c2](https://github.com/vinayakkulkarni/tileserver-rs/commit/46b65c2560c56036de33298ade63dee00300b3fc))


### Miscellaneous

* **benchmarks:** add raster tile benchmark infrastructure ([9b6d219](https://github.com/vinayakkulkarni/tileserver-rs/commit/9b6d219e39df295f40dde69493804daa483e45db))
* **deps:** update all dependencies ([3f4a3eb](https://github.com/vinayakkulkarni/tileserver-rs/commit/3f4a3eb252ed9a280e1bddd7e75a9fe3dbc72f10))
* **homebrew:** update formula to v2.17.3 ([fe6a5f7](https://github.com/vinayakkulkarni/tileserver-rs/commit/fe6a5f74d547a2aca1275237c473d7f828e5ddc4))

## [2.17.3](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.17.2...v2.17.3) (2026-03-13)


### Bug Fixes

* **render:** keep persistent NativeMap per worker to prevent EGL race condition ([8ccc184](https://github.com/vinayakkulkarni/tileserver-rs/commit/8ccc184c3a05c3a123e11a0ac82ae15cf8edc43e))

## [2.17.2](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.17.1...v2.17.2) (2026-03-13)


### Bug Fixes

* **ci:** fix ulimit subshell bug in release-linux and ci-rust workflows ([51201f3](https://github.com/vinayakkulkarni/tileserver-rs/commit/51201f3c4528b189deabc84a070db64d16e49c63))
* **ci:** resolve web-llm CJS resolver stack overflow in release builds ([89e1bd2](https://github.com/vinayakkulkarni/tileserver-rs/commit/89e1bd2fc93b2efc6a08f7a7aa341559bdf52a15))
* **render:** use per-thread RunLoop to fix concurrent rendering deadlock ([610bd1e](https://github.com/vinayakkulkarni/tileserver-rs/commit/610bd1e8ae0ac4ef416323519646ef9e6053c1fb)), closes [#692](https://github.com/vinayakkulkarni/tileserver-rs/issues/692)

## [2.17.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.17.0...v2.17.1) (2026-03-13)


### Bug Fixes

* **docs:** move public/ to root level and pre-bundle Vite deps ([9547ac8](https://github.com/vinayakkulkarni/tileserver-rs/commit/9547ac8ed841376e4c9a239ced76a4f8e309bd1b))
* **marketing:** mobile responsive layout and visual fixes ([08f7f7a](https://github.com/vinayakkulkarni/tileserver-rs/commit/08f7f7a4adc8870ffa46e9da462745d690909b1c))
* **render:** rewrite renderer pool with concurrent worker threads ([96ed510](https://github.com/vinayakkulkarni/tileserver-rs/commit/96ed5107edba128db053abfab649db6fb63b6d1e)), closes [#692](https://github.com/vinayakkulkarni/tileserver-rs/issues/692)


### Miscellaneous

* **deps:** update workspace catalog dependencies ([1687af3](https://github.com/vinayakkulkarni/tileserver-rs/commit/1687af312918045bf7f4ff8cf1fb995b0b8b3ed1))
* **docs:** update lockfile and dependency versions ([2c1b091](https://github.com/vinayakkulkarni/tileserver-rs/commit/2c1b091da2222fd6afdd0e79485f638a47186de1))

## [2.17.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.16.2...v2.17.0) (2026-03-13)


### Features

* **apps:** redesign marketing and docs with geometric grid layout ([856ec05](https://github.com/vinayakkulkarni/tileserver-rs/commit/856ec05397f14a93109e9b43f4852952bb3ce8bb))
* **marketing:** add geometric grid design to all sections ([ce724f1](https://github.com/vinayakkulkarni/tileserver-rs/commit/ce724f1daea51651f3cc08ea2f037a9b2f0a9a76))


### Bug Fixes

* add fade transition and fix left gutter sizing ([12f533a](https://github.com/vinayakkulkarni/tileserver-rs/commit/12f533a4319fa72b154f3944f11751c33619b797))
* **docs:** add trailing newlines ([f226add](https://github.com/vinayakkulkarni/tileserver-rs/commit/f226add3f5a571e576bf5341e2228af58a0561a4))
* pin oxfmt to 0.36.0 to avoid reformatting template strings ([d0b79fe](https://github.com/vinayakkulkarni/tileserver-rs/commit/d0b79fe2416823249a50d49d42d3f2cd11ebb12a))
* properly implement geometric design for docs and marketing ([bb8141f](https://github.com/vinayakkulkarni/tileserver-rs/commit/bb8141f75a1c3e9b7c5cee97150372c9f37b9f84))
* remove FadeContent wrappers from marketing sections ([9892043](https://github.com/vinayakkulkarni/tileserver-rs/commit/989204326d146655305b3601e0fe6815ea0cf039))
* **render:** resolve static rendering failures on GPU-less servers ([2986d5d](https://github.com/vinayakkulkarni/tileserver-rs/commit/2986d5d891de2ebdf72f09193e2931a6e2a02601))


### Miscellaneous

* pin oxfmt cause of the bug in oxfmt ([a341b03](https://github.com/vinayakkulkarni/tileserver-rs/commit/a341b03df30be48e03905da063107ae9850b8b4d))

## [2.16.2](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.16.1...v2.16.2) (2026-03-11)


### Miscellaneous

* add 7 marketing skills from coreyhaines31/marketingskills ([57c26c0](https://github.com/vinayakkulkarni/tileserver-rs/commit/57c26c001fe710224a19cf3ce93ccb8363e1e03e))

## [2.16.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.16.0...v2.16.1) (2026-03-11)


### Bug Fixes

* **ci:** add retry logic for web-llm stack overflow in release builds ([05b8ce4](https://github.com/vinayakkulkarni/tileserver-rs/commit/05b8ce44e47fb114c03a0a6f111912a437000b51))

## [2.16.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.15.1...v2.16.0) (2026-03-11)


### Features

* **docs:** add Galaxy WebGL starfield background to landing page ([47a781f](https://github.com/vinayakkulkarni/tileserver-rs/commit/47a781f9cd42e164b3edb34d80e5d352083a284b))
* **docs:** add SEO, rename composables, and update navigation ([ed9daa3](https://github.com/vinayakkulkarni/tileserver-rs/commit/ed9daa356c8d8cb9eb9015ca56972979346baa21))
* **marketing:** add ogl dependency for Galaxy starfield background ([545d3cb](https://github.com/vinayakkulkarni/tileserver-rs/commit/545d3cbb5ba71f3cc6e7c3fb28da466bdab57cf6))
* **marketing:** add SEO, AI section, and rename composables ([a19b124](https://github.com/vinayakkulkarni/tileserver-rs/commit/a19b1240bbcf4457b7513984e3e3125c7bf65279))
* **marketing:** highlight OpenAPI spec in API section with link to live docs ([e02bea3](https://github.com/vinayakkulkarni/tileserver-rs/commit/e02bea3f6c9d045a9521ee6cdffacda290f4cb49))
* **marketing:** replace Squares with Galaxy WebGL starfield ([d5fdd8c](https://github.com/vinayakkulkarni/tileserver-rs/commit/d5fdd8c716e54d9314153f149fdb0331fb50fcd9))


### Bug Fixes

* **ci:** allow Release Please and Dependabot branches in lint-branch ([919363d](https://github.com/vinayakkulkarni/tileserver-rs/commit/919363d65fab5020e1f73fa1e2a189482ddab15e))
* **ci:** wrap ulimit -s unlimited with error handling on macOS ([7a3e7a3](https://github.com/vinayakkulkarni/tileserver-rs/commit/7a3e7a392ac9ae5fd561c1c4ed147fce9b4eb8a7))
* **docs:** resolve 211 eslint errors from stricter rule enforcement ([f19663c](https://github.com/vinayakkulkarni/tileserver-rs/commit/f19663c7c32dfe0ff7d8aa1e5a83015153cdb091))
* **marketing:** prevent GlareHover from blocking button clicks ([952e10f](https://github.com/vinayakkulkarni/tileserver-rs/commit/952e10f5e2dcc2e2a033e94411b80055593f9f48))
* **marketing:** remove max-w-6xl from nav for full-width consistency ([ca44459](https://github.com/vinayakkulkarni/tileserver-rs/commit/ca444595acc27632a0233f7ebc61df0d2812a552))


### Documentation

* **guides:** add browser-local AI chat guide ([c55c6db](https://github.com/vinayakkulkarni/tileserver-rs/commit/c55c6db206f2659d5d7935d8d0c01a0a0dbed1cb))


### Miscellaneous

* add project skills for marketing, SEO, and Vue/Nuxt ([3946a4f](https://github.com/vinayakkulkarni/tileserver-rs/commit/3946a4f1c2a75e8f009a0c29d306196e3f334ad4))
* **deps:** update all dependencies to latest versions ([cb8af56](https://github.com/vinayakkulkarni/tileserver-rs/commit/cb8af56eb3e5f99731bc23935a550df053cdca30))

## [2.15.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.15.0...v2.15.1) (2026-03-10)


### Bug Fixes

* **ci:** use node --stack-size for Nuxt builds to fix @mlc-ai/web-llm CJS resolver stack overflow ([6da1aaa](https://github.com/vinayakkulkarni/tileserver-rs/commit/6da1aaa2998f2be1c9625cf166c808bde0b149a5))
* **ci:** use ulimit -s unlimited with bun run instead of node --stack-size hack ([1fca05a](https://github.com/vinayakkulkarni/tileserver-rs/commit/1fca05ab60505dcf8d886a488babbe1f7b8dfa98))
* **docs:** add deploy and file-drop guides to sidebar navigation ([d76376c](https://github.com/vinayakkulkarni/tileserver-rs/commit/d76376c69881ea27ce657385d6135783c19762e5))
* **tests:** update tag count assertion for new Upload and Spatial tags ([909ae12](https://github.com/vinayakkulkarni/tileserver-rs/commit/909ae1281bf861e9405c71aabbe541e040202bc2))


### Documentation

* update docs, marketing, and openapi for v2.15.1 ([a7e2e5f](https://github.com/vinayakkulkarni/tileserver-rs/commit/a7e2e5f5d04a7a279234481f7b5d5027bbbba379))


### Miscellaneous

* **deps:** update all Cargo.toml version specifiers to latest, upgrade mlt-core 0.3→0.4 ([19da5d3](https://github.com/vinayakkulkarni/tileserver-rs/commit/19da5d389e7675383daa071ca4f5cb853a0be4ac))
* **deps:** update cargo and bun dependencies ([89ef82d](https://github.com/vinayakkulkarni/tileserver-rs/commit/89ef82d76f77b22749c44c831623911e290e9d89))

## [2.15.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.14.1...v2.15.0) (2026-03-09)


### Features

* **client:** add get_overlays tool for Map AI overlay awareness ([0a113f5](https://github.com/vinayakkulkarni/tileserver-rs/commit/0a113f55877362e828eb60b3305549eb1872a5d3))

## [2.14.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.14.0...v2.14.1) (2026-03-09)


### Bug Fixes

* **client:** reject standalone .shp files with clear error message ([a70349f](https://github.com/vinayakkulkarni/tileserver-rs/commit/a70349f69c0b69c099f80e731aad62d203af3060))

## [2.14.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.13.2...v2.14.0) (2026-03-09)


### Features

* **client:** drag-and-drop file visualization in the built-in viewer ([#672](https://github.com/vinayakkulkarni/tileserver-rs/issues/672)) ([6756add](https://github.com/vinayakkulkarni/tileserver-rs/commit/6756add236b8bdf977a4195e4fbae794c48d1fcb))

## [2.13.2](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.13.1...v2.13.2) (2026-03-09)


### Bug Fixes

* **bench:** replace deprecated criterion::black_box with std::hint::black_box ([3829ba1](https://github.com/vinayakkulkarni/tileserver-rs/commit/3829ba108c934c07890da0472ab4799e3aecda4e))


### Miscellaneous

* **deps:** upgrade mlt-core 0.3, toml 1.0, criterion 0.8 and bump npm deps ([2775425](https://github.com/vinayakkulkarni/tileserver-rs/commit/2775425612454b8a9111635e580040ade03c428e))
* **docs:** bump dependencies ✨ ([4cd63e5](https://github.com/vinayakkulkarni/tileserver-rs/commit/4cd63e5adaa47d0fd17b705a0c2eb5601c81ce52))
* **docs:** bump eslint and install better-sqlite3 ✨ ([e253660](https://github.com/vinayakkulkarni/tileserver-rs/commit/e25366079138194f58417d15c54f520e8ebc608d))


### Code Refactoring

* **client:** replace @maplibre/maplibre-gl-inspect with maplibre-gl-inspect ([b9e238a](https://github.com/vinayakkulkarni/tileserver-rs/commit/b9e238ac446393d9a33894b42326b59a745bae37))

## [2.13.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.13.0...v2.13.1) (2026-03-06)


### Miscellaneous

* **deps:** regenerate lockfiles with latest compatible versions ([b9760ef](https://github.com/vinayakkulkarni/tileserver-rs/commit/b9760efb6a83939c5dae2a3e0de68ba8637fe3f6))
* **deps:** restructure bun workspace catalogs to named-only ([#669](https://github.com/vinayakkulkarni/tileserver-rs/issues/669)) ([32bad16](https://github.com/vinayakkulkarni/tileserver-rs/commit/32bad16432afc616670a2b35c41389d0a44c6fe3))
* **deps:** update cargo dependencies and refresh lockfiles ([91683b9](https://github.com/vinayakkulkarni/tileserver-rs/commit/91683b98a07663290d0d4542441097a7b4e5184d))

## [2.13.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.12.1...v2.13.0) (2026-03-06)


### Features

* one-click deploy buttons for cloud platforms ([9950e0d](https://github.com/vinayakkulkarni/tileserver-rs/commit/9950e0d6dddb2234dd65bc54f0b5a56ee60a4f47))
* one-click deploy with automatic sample data download ([1a649d5](https://github.com/vinayakkulkarni/tileserver-rs/commit/1a649d57ee5d30daa9ebe0c00dbda35be6d3b2b3)), closes [#603](https://github.com/vinayakkulkarni/tileserver-rs/issues/603)
* **readme:** add Railway deploy button with live template URL ([0b05ade](https://github.com/vinayakkulkarni/tileserver-rs/commit/0b05ade676c1a402932736d098c5ebff6b4230c9))


### Bug Fixes

* **deps:** bump docker/build-push-action from 6 to 7 ([#664](https://github.com/vinayakkulkarni/tileserver-rs/issues/664)) ([ba07d53](https://github.com/vinayakkulkarni/tileserver-rs/commit/ba07d53ed3f101fa8adcc37ee65f8012481796bf))
* **deps:** bump docker/metadata-action from 5 to 6 ([239614e](https://github.com/vinayakkulkarni/tileserver-rs/commit/239614eaff03307f022c531b9404b2e2fcc2019b))
* **deps:** bump docker/metadata-action from 5 to 6 ([#663](https://github.com/vinayakkulkarni/tileserver-rs/issues/663)) ([239614e](https://github.com/vinayakkulkarni/tileserver-rs/commit/239614eaff03307f022c531b9404b2e2fcc2019b))
* **deps:** bump docker/setup-buildx-action from 3 to 4 ([#662](https://github.com/vinayakkulkarni/tileserver-rs/issues/662)) ([0a2d9e0](https://github.com/vinayakkulkarni/tileserver-rs/commit/0a2d9e018770115fb17c24aabf09be42bc347cb3))

## [2.12.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.12.0...v2.12.1) (2026-03-05)


### Bug Fixes

* **deps:** bump docker/login-action from 3 to 4 ([1120c4b](https://github.com/vinayakkulkarni/tileserver-rs/commit/1120c4b4331af6a24364c72606c050ba614eccbd))
* **deps:** bump docker/login-action from 3 to 4 ([505adca](https://github.com/vinayakkulkarni/tileserver-rs/commit/505adca151db9aff6720f75ddcaf3f5b8aa1e451))
* **deps:** bump lucide-vue-next from 0.576.0 to 0.577.0 ([c930440](https://github.com/vinayakkulkarni/tileserver-rs/commit/c9304407794c9493ef601f6e5407d1cfdef1e3a0))
* **deps:** bump lucide-vue-next from 0.576.0 to 0.577.0 ([3027cba](https://github.com/vinayakkulkarni/tileserver-rs/commit/3027cbaa628c613a81b922b397b7d05b5c8153c2))
* **server:** graceful MVT fallback on transcode errors ([eb2be93](https://github.com/vinayakkulkarni/tileserver-rs/commit/eb2be935d40d95319114488bbf0d0cf067e77716))
* **transcode:** upgrade mlt-core to 0.2.0 and adapt encoding API ([c17de25](https://github.com/vinayakkulkarni/tileserver-rs/commit/c17de25de0ec0c3fbda6274153de50ca9bf05591))


### Miscellaneous

* **deps:** upgrade zod v3 to v4, update outdated packages ([efb863b](https://github.com/vinayakkulkarni/tileserver-rs/commit/efb863b2b41d68ed123d2adb5af9e24072dded2c))
* **docs:** bump dependencies ✨ ([0a96dac](https://github.com/vinayakkulkarni/tileserver-rs/commit/0a96dac18a24dc3416134c11ef6103d1d5e1f80c))
* **marketing:** bump dependencies ✨ ([aa33191](https://github.com/vinayakkulkarni/tileserver-rs/commit/aa33191a450d0fbea3c66af296839914d84946c7))

## [2.12.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.11.3...v2.12.0) (2026-03-04)


### Features

* **api:** add spatial API endpoints for LLM tool integration ([a4e080e](https://github.com/vinayakkulkarni/tileserver-rs/commit/a4e080ed73bc0ff9d51f2f56d6c62952894726a8))
* **client:** add command palette UI and robust tool intent parser ([639c974](https://github.com/vinayakkulkarni/tileserver-rs/commit/639c974fc6bc250d4a86abafa0f8e61b93c1bfcc))
* **client:** add landing page redesign + browser-local LLM chat panel ([b7c5f9a](https://github.com/vinayakkulkarni/tileserver-rs/commit/b7c5f9a135fff165009043a80cb8a6c92b7daf19))
* **client:** add proper tool calling with TanStack AI toolDefinition ([bf44ee2](https://github.com/vinayakkulkarni/tileserver-rs/commit/bf44ee2090839841d9cfa15adf48899b22eb100e))
* **client:** add server tools, chat persistence, and model selection ([962e508](https://github.com/vinayakkulkarni/tileserver-rs/commit/962e5083f9d96b634669709dc372b8cd26685e61))
* **client:** browser-local LLM chat panel for map viewer ([aa5b3f7](https://github.com/vinayakkulkarni/tileserver-rs/commit/aa5b3f76123f9bddf5f66fa7a2d321996a524d3a))


### Bug Fixes

* **client:** enable scroll in command palette messages area ([994d120](https://github.com/vinayakkulkarni/tileserver-rs/commit/994d120ec646f4d60754a9bb13e9f3a30d9f2cfe))
* **client:** inject real map state when tool calling fails ([f0c7f77](https://github.com/vinayakkulkarni/tileserver-rs/commit/f0c7f77fb391a59a22289e90e7ff52fafd5a1a4e))
* **client:** polish LLM chat panel UI and fix X button overlap + duplicate messages ([4b7fb61](https://github.com/vinayakkulkarni/tileserver-rs/commit/4b7fb61c4afffda676bb484c6dc4820e422150b4))
* **client:** remove backdrop blur from command palette scrim ([d91dce3](https://github.com/vinayakkulkarni/tileserver-rs/commit/d91dce3669ed3a5d3bb60081f94966e3eb5c2faa))
* **client:** remove max-w-5xl container constraint for full-width layout ([2853fdb](https://github.com/vinayakkulkarni/tileserver-rs/commit/2853fdb2347fa68271113adf25d82e1c303510eb))
* **client:** restore scroll position when reopening command palette ([5ff58c3](https://github.com/vinayakkulkarni/tileserver-rs/commit/5ff58c39bee994766777750dd9efad70936d514d))
* **client:** suppress internal WebLLM errors from end users ([449f1d0](https://github.com/vinayakkulkarni/tileserver-rs/commit/449f1d0e16a24f71756a350ca01f653e5324e4d7))
* **client:** use catalog for reka-ui instead of hardcoded ^2.8.2 ([e9768d2](https://github.com/vinayakkulkarni/tileserver-rs/commit/e9768d2478420c2acef3c9c239a8878265d54f22))
* **client:** use native scroll for command palette messages ([2440553](https://github.com/vinayakkulkarni/tileserver-rs/commit/24405538bf46bf5b49573f55fba67339696957e0))


### Miscellaneous

* **homebrew:** update formula to v2.11.3 ([3490329](https://github.com/vinayakkulkarni/tileserver-rs/commit/3490329312f00e8e18e927b41acb765db1b9c05a))

## [2.11.3](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.11.2...v2.11.3) (2026-03-04)


### Bug Fixes

* **transcode:** catch mlt-core panics during MVT→MLT encoding ([194a6d4](https://github.com/vinayakkulkarni/tileserver-rs/commit/194a6d4c03dda72115ae814538b03227d5bd2e47)), closes [#651](https://github.com/vinayakkulkarni/tileserver-rs/issues/651)


### Miscellaneous

* **homebrew:** update formula to v2.11.2 ([620c28d](https://github.com/vinayakkulkarni/tileserver-rs/commit/620c28d088c1b40eb9524e85bb6a3134a8a96b11))

## [2.11.2](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.11.1...v2.11.2) (2026-03-04)


### Bug Fixes

* **docker:** add cmake to rust-builder for mlt-core/fastpfor build ([319059a](https://github.com/vinayakkulkarni/tileserver-rs/commit/319059a5ae59ef54e204027e89dcd9241a249920))

## [2.11.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.11.0...v2.11.1) (2026-03-04)


### Bug Fixes

* **build:** enable mlt feature by default in Cargo.toml and Dockerfile ([#647](https://github.com/vinayakkulkarni/tileserver-rs/issues/647)) ([7044b7c](https://github.com/vinayakkulkarni/tileserver-rs/commit/7044b7cfeeef0724aa695999a2a4e31f10f36b98)), closes [#646](https://github.com/vinayakkulkarni/tileserver-rs/issues/646)

## [2.11.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.10.0...v2.11.0) (2026-03-04)


### Features

* **marketing:** add responsive hamburger menu for mobile navigation ([b302791](https://github.com/vinayakkulkarni/tileserver-rs/commit/b30279117cb08caa4d4c07b6ec6c855d1491fa10))
* **transcode:** implement MVT to MLT encoding via mlt-core ([1e7ec77](https://github.com/vinayakkulkarni/tileserver-rs/commit/1e7ec77716cb81383e0d97c1507e7d1389812fdd)), closes [#641](https://github.com/vinayakkulkarni/tileserver-rs/issues/641)
* **transcode:** implement MVT to MLT encoding via mlt-core ([#644](https://github.com/vinayakkulkarni/tileserver-rs/issues/644)) ([27277f7](https://github.com/vinayakkulkarni/tileserver-rs/commit/27277f7e1c7fe499dd6cc3bde1fa443fb41c5876))


### Bug Fixes

* **serve:** return error on transcode failure instead of wrong-format data ([6788fc4](https://github.com/vinayakkulkarni/tileserver-rs/commit/6788fc4ef7bb6105ef9e42c6db881b3d10c09e0d))
* **transcode:** resolve clippy approx_constant and useless_vec warnings ([91d7138](https://github.com/vinayakkulkarni/tileserver-rs/commit/91d7138c1b082aa9610f84a02a8ce47da2e6a05d))


### Miscellaneous

* **homebrew:** update formula to v2.10.0 ([207cefe](https://github.com/vinayakkulkarni/tileserver-rs/commit/207cefe6cf169cfe8abbabb94551f5a5b3674dc6))

## [2.10.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.9.1...v2.10.0) (2026-03-03)


### Features

* add dark/light mode toggle to marketing and docs ([696cf73](https://github.com/vinayakkulkarni/tileserver-rs/commit/696cf73160eb645e86fe7d89a7860724a3a47013))
* **client:** add @maplibre/mlt dependency ([44d5fb5](https://github.com/vinayakkulkarni/tileserver-rs/commit/44d5fb51cc3a10ea77c6c2a71a9899dc0d7e3038))
* **docs:** add copy-to-clipboard button for code blocks ([8ef4b1c](https://github.com/vinayakkulkarni/tileserver-rs/commit/8ef4b1cc665db580d9cb6f69cf456da0f9c775b5))
* **docs:** add edit/report buttons and improved prev/next navigation ([34f0ba4](https://github.com/vinayakkulkarni/tileserver-rs/commit/34f0ba4b048c8fb37fd0ac7f245fe9478edc13e3))
* **docs:** migrate from Docus to @nuxt/content ([8301847](https://github.com/vinayakkulkarni/tileserver-rs/commit/83018474063cefa36aa90f5e82f06c1eca213c45))
* **marketing:** add GlareHover to Live Demo button, remove GradientText ([4d840cb](https://github.com/vinayakkulkarni/tileserver-rs/commit/4d840cb7b635b85d48f46941873d5b2a7801dd8d))
* **marketing:** add ShinyText component for hero heading ([d2d53df](https://github.com/vinayakkulkarni/tileserver-rs/commit/d2d53df9d0d71b43abb6f209cf43aa4becc92625))
* **marketing:** replace static bg-grid with animated Squares component ([41aa1a4](https://github.com/vinayakkulkarni/tileserver-rs/commit/41aa1a4a8032377a0ec67053ff64ca15a67998bb))


### Bug Fixes

* **ci:** add build retry for flaky font provider fetches ([c2a413c](https://github.com/vinayakkulkarni/tileserver-rs/commit/c2a413ca2c091fdc6ebfc1aab497c0a71a0e9e95))
* **client:** sharp design for style viewer and data inspector ([1789536](https://github.com/vinayakkulkarni/tileserver-rs/commit/178953623b27e9aedeb7fcc5ac433dd80ddae2b8))
* **client:** use min-h-dvh for dynamic viewport height ([517bd8c](https://github.com/vinayakkulkarni/tileserver-rs/commit/517bd8c85c7a24f621f9df9a2a03b99701277b5e))
* **docs:** add missing closing div in homepage nav ([5396d7d](https://github.com/vinayakkulkarni/tileserver-rs/commit/5396d7ddef5079e9ffeaf96e8727106b26658529))
* **docs:** add theme toggle to homepage (layout: false bypass) ([e18dbe8](https://github.com/vinayakkulkarni/tileserver-rs/commit/e18dbe80df36c1766eec8803870f1ce41d3eec06))
* **docs:** full-width homepage nav and refined scrollbar styles ([a90ec46](https://github.com/vinayakkulkarni/tileserver-rs/commit/a90ec46c333d46ed1cae47493c97e4f597f8deb7))
* **docs:** remove duplicate border above edit/report buttons ([4bee9b0](https://github.com/vinayakkulkarni/tileserver-rs/commit/4bee9b0382b136b6c782f562e7ab4654a3f73cbe))
* **docs:** resolve eslint/oxfmt conflicts and lint warnings ([a98ae1f](https://github.com/vinayakkulkarni/tileserver-rs/commit/a98ae1f25441bb94636146f65aa26b606af8aa46))
* **docs:** use min-h-dvh and prevent horizontal overflow ([2ffe3d3](https://github.com/vinayakkulkarni/tileserver-rs/commit/2ffe3d34e70507180090238c9a6d984c6764d4ac))
* **marketing:** use min-h-dvh, prevent horizontal overflow, fix code block overflow ([742bd35](https://github.com/vinayakkulkarni/tileserver-rs/commit/742bd35c495f9577fb71b92208ee026a79a00c15))
* **marketing:** use theme-aware colors for light mode support ([885d87d](https://github.com/vinayakkulkarni/tileserver-rs/commit/885d87dfbc822b5faa0f2d152ddf0c394f686b26))


### Miscellaneous

* update lockfiles ([d30621e](https://github.com/vinayakkulkarni/tileserver-rs/commit/d30621e89b5079e17f58fb8f7cbd61528919f24b))
* update lockfiles and dependencies ([44d8d3e](https://github.com/vinayakkulkarni/tileserver-rs/commit/44d8d3e64cf8de9b7afa7a024f34c90f10efe820))


### Code Refactoring

* **client:** extract composables and home sub-components ([cff2a00](https://github.com/vinayakkulkarni/tileserver-rs/commit/cff2a00cbf67fc8b33c51aaf5877d08387bce52e))
* **marketing:** extract types, composables, and sub-components ([6d8bbf3](https://github.com/vinayakkulkarni/tileserver-rs/commit/6d8bbf3dfa11277dd1f248df5bf725509427db0b))

## [2.9.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.9.0...v2.9.1) (2026-03-03)


### Bug Fixes

* **ci:** dispatch release-linux.yml instead of nonexistent per-arch files ([8efe293](https://github.com/vinayakkulkarni/tileserver-rs/commit/8efe2938cbcc74926717edbf0a105c187988850c))
* **sources:** apply serve_as format override in source loading ([#637](https://github.com/vinayakkulkarni/tileserver-rs/issues/637)) ([df0ab70](https://github.com/vinayakkulkarni/tileserver-rs/commit/df0ab7009478b700f52a34a201cca4954974a582))


### Documentation

* add TiTiler benchmarks, demo link, and performance highlights ([e603011](https://github.com/vinayakkulkarni/tileserver-rs/commit/e60301198a3c2165af3c4bdd7ce20596721fa480))


### Miscellaneous

* **docs:** update agents dep ✨ ([7fb0d8e](https://github.com/vinayakkulkarni/tileserver-rs/commit/7fb0d8ed7464fa6dcd289c54a0e6cc6450be9363))

## [2.9.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.8.0...v2.9.0) (2026-03-03)


### Features

* **marketing:** add MLT transcoding feature card and config example ([c679913](https://github.com/vinayakkulkarni/tileserver-rs/commit/c679913fa895fde3dbdf75a4abca66fbf607f9bd))
* **mlt:** add MLT transcoding error types ([75a091c](https://github.com/vinayakkulkarni/tileserver-rs/commit/75a091caf9a46f70a63ad77fd8589c8c4f6279cb))
* **mlt:** add MLT-to-MVT transcoding module ([b26782e](https://github.com/vinayakkulkarni/tileserver-rs/commit/b26782ec4dc92002c2c43c69b7eb6e8d4efd79dc))
* **mlt:** add serve_as config field for format transcoding ([02cdbc2](https://github.com/vinayakkulkarni/tileserver-rs/commit/02cdbc287123f9dd5635f118c39876ec0fbbc521))
* **mlt:** wire transcoding into lib exports and tile handler ([00ae7df](https://github.com/vinayakkulkarni/tileserver-rs/commit/00ae7df1be8cc8df427daddf791ff4196a2fff98))
* **styles:** inject MLT encoding hint in rewritten styles ([e57557f](https://github.com/vinayakkulkarni/tileserver-rs/commit/e57557f48e58465f4b50eea29ae3babe74f03912))


### Bug Fixes

* **ci:** prevent headless manifest from overwriting :latest tag ([#621](https://github.com/vinayakkulkarni/tileserver-rs/issues/621)) ([3603d25](https://github.com/vinayakkulkarni/tileserver-rs/commit/3603d25c7c82009d55424e8b97cd39791c809b14)), closes [#620](https://github.com/vinayakkulkarni/tileserver-rs/issues/620)
* **deps:** bump actions/download-artifact from 7 to 8 ([bcf45d8](https://github.com/vinayakkulkarni/tileserver-rs/commit/bcf45d8453f0edf90d0d834d754af5b27a804e26))
* **deps:** bump actions/download-artifact from 7 to 8 ([68ea5f7](https://github.com/vinayakkulkarni/tileserver-rs/commit/68ea5f713177e73a8e75e95bdeea677c25b6d251))
* **deps:** bump actions/upload-artifact from 6 to 7 ([10c6cb2](https://github.com/vinayakkulkarni/tileserver-rs/commit/10c6cb253cd1c5b11fb11c0b3698c5bf176f662a))
* **docker:** copy benches directory for Cargo manifest validation ([888ecb3](https://github.com/vinayakkulkarni/tileserver-rs/commit/888ecb38de6856a4d1b3853aa1557fc23d1c8661))


### Documentation

* add MLT transcoding feature card to docs landing page ([2518c0d](https://github.com/vinayakkulkarni/tileserver-rs/commit/2518c0d195c7d299633cd1908cc323e163039f67))
* **mlt:** add MLT guide with benchmark results and config examples ([8f6b93c](https://github.com/vinayakkulkarni/tileserver-rs/commit/8f6b93cf80c3b8b45e3766e4b815a69925b6893b))
* **site:** add /ping, /__admin/reload, zero-config, and admin_bind to docs ([a5373ba](https://github.com/vinayakkulkarni/tileserver-rs/commit/a5373bac40ca6687314f325c09916965388d90bb))
* update README, ARCHITECTURE, and CLAUDE.md with MLT support ([2aa6f2c](https://github.com/vinayakkulkarni/tileserver-rs/commit/2aa6f2c488dbfb9f1ed1016ac8507bda3e0af50f))
* update README, ARCHITECTURE, and CLAUDE.md with new endpoints and features ([b6a7dea](https://github.com/vinayakkulkarni/tileserver-rs/commit/b6a7deac12390479a0d5e3b6183af8ff3a25b808))


### Miscellaneous

* **deps-dev:** update wrangler requirement from ^4.67.0 to ^4.68.0 ([#628](https://github.com/vinayakkulkarni/tileserver-rs/issues/628)) ([3cd43c3](https://github.com/vinayakkulkarni/tileserver-rs/commit/3cd43c386bc00c3ebe63aaef485fc8d6e7671958))
* **deps:** update agents to v0.7.1 in docs ([0efa344](https://github.com/vinayakkulkarni/tileserver-rs/commit/0efa344ece11d46d6cf41f304928750040c6e149))
* **deps:** update cargo and bun dependencies ([06c71c9](https://github.com/vinayakkulkarni/tileserver-rs/commit/06c71c91b5d7dc0d0f2755f79240858205b6d128))
* **deps:** update oxfmt, lucide-vue-next, and @tanstack/vue-db ([becb1ed](https://github.com/vinayakkulkarni/tileserver-rs/commit/becb1edb0e0a92e530cefbd76bc88944f0fc1d53))


### Code Refactoring

* remove git_hash from ping response and delete build.rs ([442c692](https://github.com/vinayakkulkarni/tileserver-rs/commit/442c6929885c8bda99aad6df187a82381392b3e6))

## [2.8.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.7.1...v2.8.0) (2026-02-20)


### Features

* add MapLibre Tiles (MLT) format support ([88593fa](https://github.com/vinayakkulkarni/tileserver-rs/commit/88593faf49682cdeac14c5f900a40b15cd0621f8))
* **ci:** add headless build variants and consolidate Linux release workflows ([a55e281](https://github.com/vinayakkulkarni/tileserver-rs/commit/a55e281849b0b259c4dffee2bc350f2ab12fb2bd))
* **client:** add encoding field to Data type for MLT sources ([3597934](https://github.com/vinayakkulkarni/tileserver-rs/commit/3597934d074155660f45f3bec9dd0e45dcb7bb1f))
* **mbtiles:** detect MLT format from metadata ([cf92e8d](https://github.com/vinayakkulkarni/tileserver-rs/commit/cf92e8da8fb49dcff55a005d950b4373e41c226e))
* **pmtiles:** auto-detect MLT format for Unknown tile type ([ed25589](https://github.com/vinayakkulkarni/tileserver-rs/commit/ed255896879ec20e9b49870e5cb20db24c748e27))
* **server:** add zero-config auto-detect and hot-reload ([dab2b1f](https://github.com/vinayakkulkarni/tileserver-rs/commit/dab2b1fd4f8fdcc214e83cdda76c221b280b4df2)), closes [#593](https://github.com/vinayakkulkarni/tileserver-rs/issues/593)
* **server:** version footer with git hash and build hardening ([#618](https://github.com/vinayakkulkarni/tileserver-rs/issues/618)) ([18e16a4](https://github.com/vinayakkulkarni/tileserver-rs/commit/18e16a4d91591198c27653831f74cd42949ae132))
* **server:** zero-config auto-detect and hot-reload ([c51973a](https://github.com/vinayakkulkarni/tileserver-rs/commit/c51973ab38bdcc9bb78e052f2bd7746657e56a9d))
* **sources:** add MLT tile format variant with detection and TileJSON encoding ([e484fb2](https://github.com/vinayakkulkarni/tileserver-rs/commit/e484fb2087476cb3c87c7d1fd491f31d904712a4))
* **styles:** add MLT encoding to rewritten style sources ([d94bd5c](https://github.com/vinayakkulkarni/tileserver-rs/commit/d94bd5cedebfb9ca75cb3ec0fce38956906f6a36))
* **ui:** show version and git hash in footer via /ping endpoint ([a6f01cb](https://github.com/vinayakkulkarni/tileserver-rs/commit/a6f01cbf2e04f1c96783d1c6a6273139dec622ef))


### Bug Fixes

* **docker:** copy build.rs into rust-builder stage ([2123f4b](https://github.com/vinayakkulkarni/tileserver-rs/commit/2123f4b49ee5ec264f56eca9e59e486c4fc02b86))
* **docker:** remove duplicate -headless suffix in manifest inspect step ([aebc16a](https://github.com/vinayakkulkarni/tileserver-rs/commit/aebc16a84c8f18a6f3d5d450f29280c026e1077c))
* **docker:** skip frontend build for headless variant ([08d669e](https://github.com/vinayakkulkarni/tileserver-rs/commit/08d669eb69e887f7a976f603a5a92dee78b1663e))
* **server:** embed git hash at build time and fix OpenAPI version ([7134314](https://github.com/vinayakkulkarni/tileserver-rs/commit/71343144152696ac94324db16dba95697ec0cc59))
* **server:** use library crate imports in binary to fix clippy CI ([eb3e996](https://github.com/vinayakkulkarni/tileserver-rs/commit/eb3e996e9e0cc748c1f7c110a9453837604e219f))
* **src:** apply rust-skills best practice fixes ([22b605e](https://github.com/vinayakkulkarni/tileserver-rs/commit/22b605e2370807c000478555449ddcea5c0e541e))


### Performance Improvements

* **src:** add #[inline], #[non_exhaustive], and Vec::with_capacity for hot paths ([d767fe3](https://github.com/vinayakkulkarni/tileserver-rs/commit/d767fe363a2118f4e2418264ada35b9967853b48))


### Documentation

* add MLT format to API endpoints and feature comparison ([b504b48](https://github.com/vinayakkulkarni/tileserver-rs/commit/b504b489bb6a168b0cba72c96c8d8f7a28538feb))
* **benchmarks:** update comparison tables with latest benchmark results ([2c65e62](https://github.com/vinayakkulkarni/tileserver-rs/commit/2c65e62f93c6b8e31640c6250119cb76dfabf4b3))
* **guides:** add auto-detect and hot-reload documentation ([2ab3c79](https://github.com/vinayakkulkarni/tileserver-rs/commit/2ab3c79d414d1ad7ec1fc6aedd94bb04da4d995a))
* **guides:** add PostgreSQL reload behavior to hot-reload guide ([9663f2d](https://github.com/vinayakkulkarni/tileserver-rs/commit/9663f2d955a99a76087536647e5edf6d8c2f3dff))
* **marketing:** add MLT format to features and API endpoints ([93b2cc5](https://github.com/vinayakkulkarni/tileserver-rs/commit/93b2cc5adb9c4b87ccfb142a650f0377b7c44c97))


### Miscellaneous

* add GitHub issue templates for bug reports and feature requests ([984e349](https://github.com/vinayakkulkarni/tileserver-rs/commit/984e34972572a6c6268cbc1db5bcdff5c8129d37))
* add rust-skills submodule for Rust best practice enforcement ([7a62de8](https://github.com/vinayakkulkarni/tileserver-rs/commit/7a62de8a985bb9c4eb1014895d04b83ab2c60e35))
* **deps-dev:** bump agents from 0.4.1 to 0.5.0 ([f2161a6](https://github.com/vinayakkulkarni/tileserver-rs/commit/f2161a6b95be65c1bbe2175cae403f43fab6e2a1))
* **deps-dev:** bump agents from 0.4.1 to 0.5.0 ([48f7d17](https://github.com/vinayakkulkarni/tileserver-rs/commit/48f7d171b3a82dcfdaf4602c70c57b3e1a67506d))
* **deps-dev:** update wrangler requirement from ^4.65.0 to ^4.66.0 ([#607](https://github.com/vinayakkulkarni/tileserver-rs/issues/607)) ([da2b516](https://github.com/vinayakkulkarni/tileserver-rs/commit/da2b516ea2a12ec990dd59754e6615b69a72298a))
* **deps:** update cargo and bun dependencies ([16e0157](https://github.com/vinayakkulkarni/tileserver-rs/commit/16e01575d76cf7136247a996d4251215aaabc627))
* **deps:** update cargo and bun dependencies ([64fada4](https://github.com/vinayakkulkarni/tileserver-rs/commit/64fada44d6e201966efe7ecd19c00423efe2bb2d))
* **deps:** update cargo and bun dependencies ([5083d25](https://github.com/vinayakkulkarni/tileserver-rs/commit/5083d250fbbf4f53a62d313dac90e649f41b00b2))
* **deps:** update cargo and bun dependencies ([d464658](https://github.com/vinayakkulkarni/tileserver-rs/commit/d464658701e13bdedb1b823470ff08837cd9e4b1))
* **docs:** bump dependencies ✨ ([a86320b](https://github.com/vinayakkulkarni/tileserver-rs/commit/a86320b54a705554625da629015a7d779fe72576))
* **homebrew:** update formula to v2.7.1 ([51729de](https://github.com/vinayakkulkarni/tileserver-rs/commit/51729de46a699adc161951804607a1d86152a95e))

## [2.7.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.7.0...v2.7.1) (2026-02-11)


### Bug Fixes

* **build:** add `frontend` cargo feature to gate rust-embed dependency ([f8416ce](https://github.com/vinayakkulkarni/tileserver-rs/commit/f8416ce133939f86a2764055841d5b3fe9463d77)), closes [#582](https://github.com/vinayakkulkarni/tileserver-rs/issues/582)
* **build:** allow backend compilation without frontend via `frontend` feature flag ([#583](https://github.com/vinayakkulkarni/tileserver-rs/issues/583)) ([e5e1b67](https://github.com/vinayakkulkarni/tileserver-rs/commit/e5e1b672fd43f568325dc59d33ac13a37d91099e))
* **build:** gate embedded SPA behind `frontend` feature flag ([6251599](https://github.com/vinayakkulkarni/tileserver-rs/commit/6251599e031acf20744f49ef84c46b4d352424f3))
* **docker:** add --fix-missing to all apt-get install commands ([5003713](https://github.com/vinayakkulkarni/tileserver-rs/commit/50037139dff1f55d60f8bd512fcfcf48af4cf668))


### Documentation

* document `frontend` feature flag and cargo features ([e388489](https://github.com/vinayakkulkarni/tileserver-rs/commit/e38848917adcd16eb75f91d32fc9fe6013f309be))


### Miscellaneous

* bump internal devDeps ([abd70ac](https://github.com/vinayakkulkarni/tileserver-rs/commit/abd70aceaadf7977969d8d65e892423659c037cc))
* **deps-dev:** bump agents from 0.3.10 to 0.4.0 ([7be30b0](https://github.com/vinayakkulkarni/tileserver-rs/commit/7be30b0a6195c6c92722981c7c12ecdf5d3d68de))
* **deps-dev:** bump agents from 0.3.10 to 0.4.0 ([4cc7df5](https://github.com/vinayakkulkarni/tileserver-rs/commit/4cc7df50b4fed3195575ff32550737ab625f1f37))
* **deps:** update cargo, node, and benchmark dependencies ([e9ad6ac](https://github.com/vinayakkulkarni/tileserver-rs/commit/e9ad6ac2b10daabbc5e4ad141cc1121932f5e0cb))
* **homebrew:** update formula to v2.7.0 ([b4d1619](https://github.com/vinayakkulkarni/tileserver-rs/commit/b4d16191a7f99f9a81c5f19d855c98e44d54e930))

## [2.7.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.6.1...v2.7.0) (2026-02-05)


### Features

* **client:** add layer visibility toggle to data inspector ([4398edb](https://github.com/vinayakkulkarni/tileserver-rs/commit/4398edb29c9176ee700361f5de6651f58b5c3f99))


### Bug Fixes

* **client:** clear URL hash on back navigation ([4d27e87](https://github.com/vinayakkulkarni/tileserver-rs/commit/4d27e87bea32c6442ae7e5176a78a2fd8d6ddf12))


### Miscellaneous

* **homebrew:** update formula to v2.6.1 ([478c065](https://github.com/vinayakkulkarni/tileserver-rs/commit/478c0651d0c000cc7328a07828d32e8db4185106))

## [2.6.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.6.0...v2.6.1) (2026-02-05)


### Bug Fixes

* **ci:** remove duplicate dependabot config for docs ([6b076df](https://github.com/vinayakkulkarni/tileserver-rs/commit/6b076df99a1539f152a7d26f89a3fc9fe9ca5999))
* **client:** remove hardcoded hash from navigation links ([c5b9270](https://github.com/vinayakkulkarni/tileserver-rs/commit/c5b9270ffc9a32fb7853d61fee4aec6d14aa52a1))


### Miscellaneous

* **deps:** bump agents to v0.3.10 ([531d450](https://github.com/vinayakkulkarni/tileserver-rs/commit/531d4502bfc1c5544b1207582e2ef1f3ba54e80c))
* **homebrew:** update formula to v2.6.0 ([69a2aec](https://github.com/vinayakkulkarni/tileserver-rs/commit/69a2aec66793d0f6a3cb0c8619d89f242c79a166))
* **homebrew:** update formula to v2.6.0 ([db2ffe3](https://github.com/vinayakkulkarni/tileserver-rs/commit/db2ffe3c7829ffc4964adfb11c39a94ebbbad321))

## [2.6.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.5.1...v2.6.0) (2026-02-04)


### Features

* **client:** add motion-v with collapsible layers panel ([c665459](https://github.com/vinayakkulkarni/tileserver-rs/commit/c665459c1bc03130fd0c53a0d31713f7109456ed))


### Bug Fixes

* **client:** clear map hash before back navigation ([0219311](https://github.com/vinayakkulkarni/tileserver-rs/commit/02193114ee5761dad976455025c03e9b10884261))


### Documentation

* document thin-template rule for Vue components ([5640e71](https://github.com/vinayakkulkarni/tileserver-rs/commit/5640e71cdc7f34f8614b51b305fb2e081307cf92))


### Miscellaneous

* **deps:** add motion-v and bump workspace dependencies ([0e116b3](https://github.com/vinayakkulkarni/tileserver-rs/commit/0e116b39af389aea3f2e28e3a1df984656a1fa1f))
* **deps:** bump docs dependencies ([5081bbc](https://github.com/vinayakkulkarni/tileserver-rs/commit/5081bbc0264b5a3f4e9a43a581108d0d4c8d4d59))
* **deps:** bump workspace catalog dependencies ([698ee1a](https://github.com/vinayakkulkarni/tileserver-rs/commit/698ee1a11b7d4fe4a820a3ae226441f8740401a4))
* **homebrew:** update formula to v2.5.1 ([41fc252](https://github.com/vinayakkulkarni/tileserver-rs/commit/41fc252eb725ff1b3d8eaed4e3227446c7d1c74d))
* **homebrew:** update formula to v2.5.1 ([c6be3ca](https://github.com/vinayakkulkarni/tileserver-rs/commit/c6be3cac06041f2319e177c0357f05018cb2417c))
* ignore dirty content in maplibre-native submodule ([fa7d91f](https://github.com/vinayakkulkarni/tileserver-rs/commit/fa7d91f7c3fb1bf165f3969eccaa97254203974c))


### Code Refactoring

* **client:** move logic from components to composables ([53e5930](https://github.com/vinayakkulkarni/tileserver-rs/commit/53e593021d9e7e1acd20e304c71ed7d5b206266e))

## [2.5.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.5.0...v2.5.1) (2026-02-01)


### Bug Fixes

* always start Xvfb and return empty PBF for missing font ranges ([0104bfd](https://github.com/vinayakkulkarni/tileserver-rs/commit/0104bfd7be02316b6f90f4363decc97ccfb8c8b3))


### Miscellaneous

* **homebrew:** update formula to v2.5.0 ([94e278c](https://github.com/vinayakkulkarni/tileserver-rs/commit/94e278cc133e8ca853fd6a35df2c380737874fde))

## [2.5.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.4.2...v2.5.0) (2026-01-31)


### Features

* **telemetry:** add metrics config fields to TelemetryConfig ([4dd9aeb](https://github.com/vinayakkulkarni/tileserver-rs/commit/4dd9aebf196f57a13cd12ecccaa64c5565b4b27a))
* **telemetry:** add OTEL metrics pipeline with OTLP gRPC export ([5da8475](https://github.com/vinayakkulkarni/tileserver-rs/commit/5da84759b4fca5dafb397bd280bfb36c52edd0ea))
* **telemetry:** record HTTP metrics in request logging middleware ([7867daa](https://github.com/vinayakkulkarni/tileserver-rs/commit/7867daaf0dd1b521b7fdb70a8f00215a2aa6aad2))


### Bug Fixes

* **client:** match tileserver-gl data inspector style ([fb74d7b](https://github.com/vinayakkulkarni/tileserver-rs/commit/fb74d7be4cb8fe47b948eea1da40b4f98f91f5cb))
* **client:** resolve route param type errors in dynamic pages ([fcb97ad](https://github.com/vinayakkulkarni/tileserver-rs/commit/fcb97addd67da567850c86b682c78aedde0b766f))
* **deps:** bump @tanstack/vue-db from 0.0.93 to 0.0.94 ([76aec48](https://github.com/vinayakkulkarni/tileserver-rs/commit/76aec48f56425a10fcb1927532a22dd4f5dd9ea6))
* **deps:** bump @tanstack/vue-db from 0.0.93 to 0.0.94 ([009fb82](https://github.com/vinayakkulkarni/tileserver-rs/commit/009fb82f3cff9d83c17fcb18d8fe5789e9f9ab7b))
* **deps:** bump @tanstack/vue-db from 0.0.96 to 0.0.97 ([f32adb1](https://github.com/vinayakkulkarni/tileserver-rs/commit/f32adb1b144a933653ed95d0dd58490dd1b98c3d))
* **deps:** bump @tanstack/vue-db from 0.0.96 to 0.0.97 ([fffeadf](https://github.com/vinayakkulkarni/tileserver-rs/commit/fffeadf45729838b6d98301b6362ae34906431cd))
* **docker:** drop --frozen-lockfile with --filter ([3285e76](https://github.com/vinayakkulkarni/tileserver-rs/commit/3285e76d7f43550e9c2a969c04930edad3a4687c))
* **docker:** use --filter to install only client workspace deps ([3ac69e0](https://github.com/vinayakkulkarni/tileserver-rs/commit/3ac69e02635373ac0c51681ef839e5ba7213d0f8))
* **docs:** simplify Nitro config to fix CI build ([24cd3ee](https://github.com/vinayakkulkarni/tileserver-rs/commit/24cd3ee575e47a8adda17a9b98aca902ed35bed7))


### Documentation

* **config:** document telemetry configuration options ([e665606](https://github.com/vinayakkulkarni/tileserver-rs/commit/e6656066f71b0ce4c211725c9a29a77b512bc8a5))
* **guides:** add telemetry and observability guide ([9ae348c](https://github.com/vinayakkulkarni/tileserver-rs/commit/9ae348ca697f4483e78b0554d245b3bcf7a50651))


### Miscellaneous

* add VS Code workspace settings for OXC toolchain ([c619919](https://github.com/vinayakkulkarni/tileserver-rs/commit/c619919a04af6e14ecc5c6cc24323f601b755b54))
* adopt Bun workspace catalogs for dependency management ([f03c458](https://github.com/vinayakkulkarni/tileserver-rs/commit/f03c458dab63a1a79eb579187812f595be7ec581))
* bump dependencies 🤷‍♂️ ([2d7dad3](https://github.com/vinayakkulkarni/tileserver-rs/commit/2d7dad3c70e72abcb5bf5f226dbce2ae77ded80d))
* **client:** clean up static assets ([1d56598](https://github.com/vinayakkulkarni/tileserver-rs/commit/1d56598349bb35e52a83d37cb310df2a46c7aeda))
* **deps:** upgrade Cargo dependencies with breaking changes ([6f349a3](https://github.com/vinayakkulkarni/tileserver-rs/commit/6f349a3dc7c4b27b4b158a8c532d4905ac12823d))
* enable-beta-ecosystems for latest deps w/ lockfiles ([2b69535](https://github.com/vinayakkulkarni/tileserver-rs/commit/2b69535750c0e1b8e25efc9f99f1eebeff0f1aca))
* **homebrew:** update formula to v2.4.2 ([cd9d0ed](https://github.com/vinayakkulkarni/tileserver-rs/commit/cd9d0ed3fbd31586b959b03d734200cc9a5d4b14))
* ignore sisyphus ([c3ea773](https://github.com/vinayakkulkarni/tileserver-rs/commit/c3ea7734765a69166f80d097fae1e1e0b34bca6d))
* update dependabot config for Bun catalog workflow ([c799ca5](https://github.com/vinayakkulkarni/tileserver-rs/commit/c799ca5653ea81919e1e154073f0034fcf644e0f))


### Code Refactoring

* **client:** migrate from Prettier to OXC toolchain ([0b14adb](https://github.com/vinayakkulkarni/tileserver-rs/commit/0b14adb722771282f5bfdee9329b535b5e031bd2))
* **marketing:** migrate from Prettier/stylistic to OXC toolchain ([b9f92f5](https://github.com/vinayakkulkarni/tileserver-rs/commit/b9f92f58653bc54cdcef33faca1bde4a47ff2bd1))

## [2.4.2](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.4.1...v2.4.2) (2026-01-09)


### Bug Fixes

* **ci:** add major version tag to Docker releases ([f5b013d](https://github.com/vinayakkulkarni/tileserver-rs/commit/f5b013de901e6b8079433352e8e9bf53654485fb))


### Miscellaneous

* **homebrew:** update formula to v2.4.1 ([3dabab1](https://github.com/vinayakkulkarni/tileserver-rs/commit/3dabab1412b60b876919abe17b816de84762e0a8))

## [2.4.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/v2.4.0...v2.4.1) (2026-01-09)


### Bug Fixes

* **client:** hide Inspect and Services for non-vector data sources ([097e815](https://github.com/vinayakkulkarni/tileserver-rs/commit/097e8157b5d8de562234e79bf80c4bbef8e7e2dc))


### Miscellaneous

* **deps:** bump dependencies ([b6877ed](https://github.com/vinayakkulkarni/tileserver-rs/commit/b6877edcfb1a6d91d13185bcf43704c8398d5e2c))

## [2.4.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/tileserver-rs-v2.3.0...tileserver-rs-v2.4.0) (2026-01-08)


### Features

* **raster:** add rescale_mode="none" for discrete class colormaps ([c675b80](https://github.com/vinayakkulkarni/tileserver-rs/commit/c675b809b4030fbe0df72406ce39d73d14b18b5a)), closes [#514](https://github.com/vinayakkulkarni/tileserver-rs/issues/514)
* workflows updated 🤷‍♂️ ([82f9e12](https://github.com/vinayakkulkarni/tileserver-rs/commit/82f9e12fcdd8fdf576138f8530e2366995286c50))


### Bug Fixes

* add public_url config for Docker port mapping and fix docs build ([aa90e5c](https://github.com/vinayakkulkarni/tileserver-rs/commit/aa90e5c1469b4b4751038e88a913742c4ae2c0e8))
* **deps:** Bump @tanstack/vue-db from 0.0.92 to 0.0.93 ([8991b31](https://github.com/vinayakkulkarni/tileserver-rs/commit/8991b31945bdde4e9b12669bf67221bc71335b6a))
* **deps:** Bump @tanstack/vue-db from 0.0.92 to 0.0.93 ([7a44b47](https://github.com/vinayakkulkarni/tileserver-rs/commit/7a44b47a4502aaf9693afc930b441987190fa3b0))
* **deps:** Bump actions/download-artifact from 4 to 7 ([#507](https://github.com/vinayakkulkarni/tileserver-rs/issues/507)) ([3fc7de6](https://github.com/vinayakkulkarni/tileserver-rs/commit/3fc7de64763a5113ada862d22a750dfe3a929ce2))
* **deps:** Bump actions/upload-artifact from 4 to 6 ([#508](https://github.com/vinayakkulkarni/tileserver-rs/issues/508)) ([6dd9168](https://github.com/vinayakkulkarni/tileserver-rs/commit/6dd91680b45e2e5d69081a9177c8da97f73335db))
* **docs:** prerendering causign bugs ([f05d6b3](https://github.com/vinayakkulkarni/tileserver-rs/commit/f05d6b36b1a8c1e12cfee99257dcd069ea76c61a))
* update nuxt config ([de045d2](https://github.com/vinayakkulkarni/tileserver-rs/commit/de045d2c61f940e2157927bc1708c3f7a6de73d5))


### Miscellaneous

* lockfile updated ([90d4e74](https://github.com/vinayakkulkarni/tileserver-rs/commit/90d4e746a6ee63d52697b9dcd26fc7b8198936f8))
* update docs repo ([756ec67](https://github.com/vinayakkulkarni/tileserver-rs/commit/756ec673cde0895b4f58abb2c1df5bbee7534317))
* update root lockfile for agents dependency ([f4d7752](https://github.com/vinayakkulkarni/tileserver-rs/commit/f4d775201f91ceff13aa7d05567dcf57373f3e76))


### Code Refactoring

* move docs/ and marketing/ into apps/ directory ([261e2f9](https://github.com/vinayakkulkarni/tileserver-rs/commit/261e2f9a500f982ef8a55b87107f425e7f5c6376))

## [2.3.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/tileserver-rs-v2.2.0...tileserver-rs-v2.3.0) (2026-01-07)


### Features

* **postgres:** support dynamic rescaling from PostgreSQL function return values ([a787906](https://github.com/vinayakkulkarni/tileserver-rs/commit/a787906a2e6837b7e455848f0c23db7dd451b4a7)), closes [#506](https://github.com/vinayakkulkarni/tileserver-rs/issues/506)


### Bug Fixes

* **openapi:** consolidate duplicate tile endpoints into single documented path ([657d2c4](https://github.com/vinayakkulkarni/tileserver-rs/commit/657d2c4fad40849810ee7d8eeb9f59ccb16e8e80))


### Miscellaneous

* **ci:** rename docker workflow to release-docker.yml for consistency ([d676741](https://github.com/vinayakkulkarni/tileserver-rs/commit/d676741d0861ff002969889f1836b11e769f21ff))

## [2.2.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/tileserver-rs-v2.1.1...tileserver-rs-v2.2.0) (2026-01-07)


### Features

* **docker:** build multi-arch images for linux/amd64 and linux/arm64 ([cac14d3](https://github.com/vinayakkulkarni/tileserver-rs/commit/cac14d3157c8d43de389f5a81f99768ec7032353))


### Bug Fixes

* **ci:** enable Linux ARM64 in Release Please trigger matrix ([21d2bc9](https://github.com/vinayakkulkarni/tileserver-rs/commit/21d2bc9f0289d74626652c4314935c4545dabb00))
* **postgres:** route function sources to vector tile handler when raster enabled ([32a5c4e](https://github.com/vinayakkulkarni/tileserver-rs/commit/32a5c4efb2f933ff1e6c08843ceeca52da6958f1))


### Miscellaneous

* **homebrew:** update formula to v2.1.1 ([cebcb19](https://github.com/vinayakkulkarni/tileserver-rs/commit/cebcb19b6e6b43cad3b54bb2b6229a371e118423))
* **homebrew:** update formula to v2.1.1 ([76cf7ad](https://github.com/vinayakkulkarni/tileserver-rs/commit/76cf7adb7832c0a28efc4b31260aae241399e5c7))

## [2.1.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/tileserver-rs-v2.1.0...tileserver-rs-v2.1.1) (2026-01-07)


### Bug Fixes

* **postgres:** pass query params to function sources when raster feature enabled ([346c603](https://github.com/vinayakkulkarni/tileserver-rs/commit/346c603988aeb2cfb4d6291c80f353fd87a98fa4))


### Miscellaneous

* **main:** release tileserver-rs 2.1.0 ([fc6603a](https://github.com/vinayakkulkarni/tileserver-rs/commit/fc6603ae2651505236e988fda129c8a931c6a032))
* **main:** release tileserver-rs 2.1.0 ([3baa666](https://github.com/vinayakkulkarni/tileserver-rs/commit/3baa666b7f20d82427b60a7faa509c5e85359d9f))

## [2.1.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/tileserver-rs-v2.0.0...tileserver-rs-v2.1.0) (2026-01-07)


### Features

* **ci:** enable Linux ARM64 release workflow ([b634eb1](https://github.com/vinayakkulkarni/tileserver-rs/commit/b634eb142fdbe42d90c867cc05ed828d364e98a3))


### Bug Fixes

* **build:** detect build-linux-opengl directory for MapLibre Native ([c57d7b9](https://github.com/vinayakkulkarni/tileserver-rs/commit/c57d7b9f4fedb77d2717730ec86ba4ed85325c2a))
* **ci:** use correct ARM64 runner label ubuntu-24.04-arm ([be615f5](https://github.com/vinayakkulkarni/tileserver-rs/commit/be615f5ad3cc1c5c51a4d02210c2948e96440a2e))

## [2.0.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/tileserver-rs-v1.0.0...tileserver-rs-v2.0.0) (2026-01-07)


### ⚠ BREAKING CHANGES

* **raster:** Requires 'raster' feature flag to enable COG support

### Features

* enable postgres and raster features by default ([7c545e6](https://github.com/vinayakkulkarni/tileserver-rs/commit/7c545e6fa9c5a003b4dc41ab33907053b8dc3153))
* **postgres:** add out-of-database raster source support ([b6068c2](https://github.com/vinayakkulkarni/tileserver-rs/commit/b6068c2aa2ea7ef3433641cafbd8fbca9871aaa5))
* **raster:** add Cloud Optimized GeoTIFF (COG) tile serving ([c529c25](https://github.com/vinayakkulkarni/tileserver-rs/commit/c529c25557ddf70e14f6700bfe75e25656a7fe55))


### Bug Fixes

* **ci:** add GDAL dependency for raster feature in CI and Docker ([609e58e](https://github.com/vinayakkulkarni/tileserver-rs/commit/609e58e213da6b613c8b371d69362618da15e96f))
* **ci:** add libclang-dev and pkg-config to all workflows ([930f13b](https://github.com/vinayakkulkarni/tileserver-rs/commit/930f13bd2f0aba8f92053f0c01bb2ac006c66a53))
* **deps:** Bump dependabot/fetch-metadata from 2.4.0 to 2.5.0 ([a79c2cf](https://github.com/vinayakkulkarni/tileserver-rs/commit/a79c2cf12a43e0a87db56ba941a9d42e3e6f331a))
* **deps:** Bump dependabot/fetch-metadata from 2.4.0 to 2.5.0 ([e90f004](https://github.com/vinayakkulkarni/tileserver-rs/commit/e90f00444efae12bae26300a11ccd0e132e5ee3f))
* **docker:** add libclang-dev for gdal-sys bindgen ([2e07a00](https://github.com/vinayakkulkarni/tileserver-rs/commit/2e07a00a0f16d25ae9d49e673699296e8b070b41))
* **docker:** add pkg-config for gdal-sys header discovery ([838d234](https://github.com/vinayakkulkarni/tileserver-rs/commit/838d2344c631adc97f662da74cbb9237d5391e71))
* **postgres:** forward URL query parameters to PostgreSQL function sources ([f348757](https://github.com/vinayakkulkarni/tileserver-rs/commit/f348757d522794866b66baab5c0871ecbc24aa88))
* resolve all clippy warnings in tests and postgres sources ([ad4b4a2](https://github.com/vinayakkulkarni/tileserver-rs/commit/ad4b4a23e0883b43f0fc03a630d8390403efebf0))
* update postgres test signatures and resolve clippy warnings ([ce311d6](https://github.com/vinayakkulkarni/tileserver-rs/commit/ce311d615a9ef66d9c917ea3eaef59c2e532e621))
* use derive macro for ColorMapType default and remove unused colormap method ([04ee086](https://github.com/vinayakkulkarni/tileserver-rs/commit/04ee086ef0eb10de30aee480c36df0077b029805))


### Performance Improvements

* only serialize query params to JSON for PostgreSQL sources ([f2913f0](https://github.com/vinayakkulkarni/tileserver-rs/commit/f2913f0adf1582efe8bb2243e62deb14c455630a))


### Miscellaneous

* **deps-dev:** Update @commitlint/cli requirement from ^20.2.0 to ^20.3.0 ([#487](https://github.com/vinayakkulkarni/tileserver-rs/issues/487)) ([ba200d8](https://github.com/vinayakkulkarni/tileserver-rs/commit/ba200d821450659f507b022aa161982bf81e4d2e))
* **deps-dev:** Update @commitlint/config-conventional requirement from ^20.2.0 to ^20.3.0 ([#486](https://github.com/vinayakkulkarni/tileserver-rs/issues/486)) ([c3eeb40](https://github.com/vinayakkulkarni/tileserver-rs/commit/c3eeb409d83210b208fd14998073158f065e893d))
* **deps:** update frontend dependencies ([f8dfd52](https://github.com/vinayakkulkarni/tileserver-rs/commit/f8dfd52437ce2bfd9e66a2c7247452248e0750f1))
* **homebrew:** update formula to v1.0.0 ([58f5914](https://github.com/vinayakkulkarni/tileserver-rs/commit/58f5914d14355f8211702863c3ce3015d9277b49))
* **homebrew:** update formula to v1.0.0 ([949fedb](https://github.com/vinayakkulkarni/tileserver-rs/commit/949fedbacd0f7ea5bc52dd709dfddf54843b1100))
* **homebrew:** update formula to v1.0.0 ([1f11ec4](https://github.com/vinayakkulkarni/tileserver-rs/commit/1f11ec498c67d85af5b166ccc8c90e438b6dcdc0))
* **homebrew:** update formula to v1.0.0 ([912fb18](https://github.com/vinayakkulkarni/tileserver-rs/commit/912fb18c60e9d2bbd3cdc4439c32662f35df53c4))

## [1.0.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/tileserver-rs-v0.2.1...tileserver-rs-v1.0.0) (2025-12-31)


### Features

* add HTTP request logging and OpenAPI 3.1 spec ([f5efd37](https://github.com/vinayakkulkarni/tileserver-rs/commit/f5efd370102c5a47599191abf0e61507e17b39c4))
* **api:** add ?key query parameter support for API key passthrough ([b8b0f39](https://github.com/vinayakkulkarni/tileserver-rs/commit/b8b0f39779d7a8202e4850efb8333bef95b5f302))
* **api:** add comprehensive test suite and Swagger UI documentation ([18fa5a4](https://github.com/vinayakkulkarni/tileserver-rs/commit/18fa5a40c650e4ab6f26346985ccbf7187035cd5))
* **benchmarks:** add comprehensive benchmark suite with correct tile coordinates ([a3f421c](https://github.com/vinayakkulkarni/tileserver-rs/commit/a3f421ca68cf7f29c552d9cc34d797bdc24ccd91))
* **benchmarks:** add tileserver-gl PMTiles support and update results ([95c8303](https://github.com/vinayakkulkarni/tileserver-rs/commit/95c8303d903e42465c45b1633e9f27e5a02601ed))
* **benchmarks:** fair Docker-to-Docker ARM64 benchmark comparison ([b4eba14](https://github.com/vinayakkulkarni/tileserver-rs/commit/b4eba14aae17a76435f6996f03afccd53e5152a5))
* **marketing:** add landing page with Nuxt 4 + shadcn-vue ([63920e4](https://github.com/vinayakkulkarni/tileserver-rs/commit/63920e40c39e71be3a580437622fa0694b4d3189))
* **marketing:** add PostgreSQL/PostGIS support to landing page ([ed1187d](https://github.com/vinayakkulkarni/tileserver-rs/commit/ed1187d4849ab91da6e3f6e06fb504e5f1fc21cc))
* **mbtiles:** implement full MBTiles 1.3 support with SQLite ([c2b125e](https://github.com/vinayakkulkarni/tileserver-rs/commit/c2b125e0cc71b2eff567ce052e98310ca4914ee5))
* **postgres:** add PostgreSQL/PostGIS tile source support with performance optimizations ([24a88ae](https://github.com/vinayakkulkarni/tileserver-rs/commit/24a88aeecbaac8bda335f111dcc525dd593fc8e1))
* suppress MapLibre logs, move OpenAPI to /_openapi, simplify UI ([d42118e](https://github.com/vinayakkulkarni/tileserver-rs/commit/d42118e52aebbd6e6fc055f43907d8003b4bbacb))


### Bug Fixes

* **build:** detect MapLibre Native library changes for proper rebuild ([28f8c09](https://github.com/vinayakkulkarni/tileserver-rs/commit/28f8c094c39019c9d3deac23fcf77d09eafb1df0))
* **ci:** disable macOS AMD64 build (Intel runners retired) ([61f6487](https://github.com/vinayakkulkarni/tileserver-rs/commit/61f648775555096b29d1a122d4b16b3c0d0ed91e))
* **ci:** fix prerelease detection for tileserver-rs-v* tags ([06867ee](https://github.com/vinayakkulkarni/tileserver-rs/commit/06867ee8f5fc62fc21a96ce8066b0d6e0b49b6ed))
* **deps:** Bump actions/cache from 4 to 5 ([#469](https://github.com/vinayakkulkarni/tileserver-rs/issues/469)) ([3333f35](https://github.com/vinayakkulkarni/tileserver-rs/commit/3333f3529ea151338b5161a68b31e8fe31b04c8b))
* **deps:** Bump actions/checkout from 4 to 6 ([#467](https://github.com/vinayakkulkarni/tileserver-rs/issues/467)) ([97f0a00](https://github.com/vinayakkulkarni/tileserver-rs/commit/97f0a00aaf172fe64cffd98a7427a9a6d069991b))
* **deps:** Bump actions/github-script from 7 to 8 ([#468](https://github.com/vinayakkulkarni/tileserver-rs/issues/468)) ([c4d3cf2](https://github.com/vinayakkulkarni/tileserver-rs/commit/c4d3cf2caa8d883d7c3b669b7affeb52bc680715))
* **deps:** Bump actions/upload-artifact from 4 to 6 ([#470](https://github.com/vinayakkulkarni/tileserver-rs/issues/470)) ([47e16f6](https://github.com/vinayakkulkarni/tileserver-rs/commit/47e16f602673f0a0d4f536ea4ef5d3f1cca26e51))
* **deps:** Update @tanstack/vue-query requirement ([#472](https://github.com/vinayakkulkarni/tileserver-rs/issues/472)) ([3e3e338](https://github.com/vinayakkulkarni/tileserver-rs/commit/3e3e3387497dd3cdef2a020b782809272f19e090))
* **deps:** Update @tanstack/vue-query requirement ([#476](https://github.com/vinayakkulkarni/tileserver-rs/issues/476)) ([885582e](https://github.com/vinayakkulkarni/tileserver-rs/commit/885582e937002a1421706f80b2a35280615a4167))
* **deps:** Update @tanstack/vue-query requirement ([#483](https://github.com/vinayakkulkarni/tileserver-rs/issues/483)) ([5eb855a](https://github.com/vinayakkulkarni/tileserver-rs/commit/5eb855ac8413bdf2f8d3a85e161ae2c2af9407db))
* **deps:** Update @tanstack/vue-query requirement in /apps/client ([#474](https://github.com/vinayakkulkarni/tileserver-rs/issues/474)) ([144ebd7](https://github.com/vinayakkulkarni/tileserver-rs/commit/144ebd7c6dbb6f2a6d10377469f2c38aedb2bd90))
* **deps:** Update @tanstack/vue-query requirement in /apps/client ([#480](https://github.com/vinayakkulkarni/tileserver-rs/issues/480)) ([107eee7](https://github.com/vinayakkulkarni/tileserver-rs/commit/107eee796938fd6bbc438aa8ce923b01d56f6609))
* **deps:** Update @tanstack/vue-query requirement in /apps/client ([#484](https://github.com/vinayakkulkarni/tileserver-rs/issues/484)) ([d12816c](https://github.com/vinayakkulkarni/tileserver-rs/commit/d12816ccdaf41c1836dd44b201bc591fc820f492))
* **docker:** add version tags from release-please format ([7a72e91](https://github.com/vinayakkulkarni/tileserver-rs/commit/7a72e919c3290f21a7e56506aa1ca27a01d9edcc))
* **docker:** add workflow_dispatch for manual builds ([be21765](https://github.com/vinayakkulkarni/tileserver-rs/commit/be217657a6680c4139f136ad4a93e349eddff192))
* **docs:** martin supports PMTiles ([2abaf79](https://github.com/vinayakkulkarni/tileserver-rs/commit/2abaf794fe89e398e13aa2cfa82f08e7eceaded9))
* **docs:** remove duplicate h1 header in benchmarks page ([86f3e72](https://github.com/vinayakkulkarni/tileserver-rs/commit/86f3e728744305efbf8f7601e40908b296ba577b))
* **docs:** remove duplicate h1 headers from all doc pages ([700bcb6](https://github.com/vinayakkulkarni/tileserver-rs/commit/700bcb68ee4d8e97bd17fc884d2ec5a7d5653560))
* make OpenAPI docs work offline without external dependencies ([15b44ea](https://github.com/vinayakkulkarni/tileserver-rs/commit/15b44eadf72a61424f772e7dbab6a29548248dfa))


### Performance Improvements

* **postgres:** add connection pool pre-warming and prepared statement caching ([429aa6e](https://github.com/vinayakkulkarni/tileserver-rs/commit/429aa6e8d7f3ada57ff0bcf8dfe282b657948859))


### Documentation

* add crates.io publishing plan ([c961745](https://github.com/vinayakkulkarni/tileserver-rs/commit/c9617456e66959250a457a1d5aa1c801bacc8307))
* add quickstart guide, static images guide, and MapLibre integration ([e8e426f](https://github.com/vinayakkulkarni/tileserver-rs/commit/e8e426fcd3d3d2391a2adb0aff5729abe3293bdd))
* add vector tiles guide and Docker deployment guide ([adb9a14](https://github.com/vinayakkulkarni/tileserver-rs/commit/adb9a1499b1de57007085cb9757e5952c41dc6ab))
* **benchmarks:** update comparison table with actual benchmark results ([e6159a9](https://github.com/vinayakkulkarni/tileserver-rs/commit/e6159a94c11b6d4f9488e98b22c0ea6b85f74ca9))
* **benchmarks:** update PostgreSQL results with isolated benchmark data ([1ac4f31](https://github.com/vinayakkulkarni/tileserver-rs/commit/1ac4f31b0dbfe703053fc4562cb9af8676eee1d8))


### Miscellaneous

* **data:** add zuric mbtiles ([7b95e79](https://github.com/vinayakkulkarni/tileserver-rs/commit/7b95e79634bd2776525257deeaba5c5bb6140fcf))
* **deps-dev:** Update eslint-plugin-better-tailwindcss requirement ([#471](https://github.com/vinayakkulkarni/tileserver-rs/issues/471)) ([26b03e2](https://github.com/vinayakkulkarni/tileserver-rs/commit/26b03e286bffc311e592a078d37f3faacce861e1))
* **deps-dev:** Update eslint-plugin-better-tailwindcss requirement ([#473](https://github.com/vinayakkulkarni/tileserver-rs/issues/473)) ([47e4df7](https://github.com/vinayakkulkarni/tileserver-rs/commit/47e4df727009169bb60457d1be9f178dc249947e))
* **deps-dev:** Update eslint-plugin-oxlint requirement ([#475](https://github.com/vinayakkulkarni/tileserver-rs/issues/475)) ([5b743c8](https://github.com/vinayakkulkarni/tileserver-rs/commit/5b743c8b28788d44ef9ef850027b4bcb96a55f96))
* **deps-dev:** Update eslint-plugin-oxlint requirement in /docs ([#479](https://github.com/vinayakkulkarni/tileserver-rs/issues/479)) ([8db60d9](https://github.com/vinayakkulkarni/tileserver-rs/commit/8db60d94d91353ecba6b41b5c5b96c38d43cdedc))
* **deps-dev:** Update oxlint requirement from ^1.35.0 to ^1.36.0 ([#477](https://github.com/vinayakkulkarni/tileserver-rs/issues/477)) ([07fe55c](https://github.com/vinayakkulkarni/tileserver-rs/commit/07fe55c91d8d5c7da730225e28c167928df0fd14))
* **deps-dev:** Update oxlint requirement in /apps/client ([#478](https://github.com/vinayakkulkarni/tileserver-rs/issues/478)) ([69a7b87](https://github.com/vinayakkulkarni/tileserver-rs/commit/69a7b879bb392f271c048ecd70bdc7d7bd892dc0))
* **deps-dev:** Update oxlint requirement in /docs ([#481](https://github.com/vinayakkulkarni/tileserver-rs/issues/481)) ([5761821](https://github.com/vinayakkulkarni/tileserver-rs/commit/5761821a408b85808d0b2288c779349de82f5e9f))
* **homebrew:** update formula to v0.2.1 ([4c3459c](https://github.com/vinayakkulkarni/tileserver-rs/commit/4c3459c1940cd3f3062254f747dfac7dca759290))
* release 1.0.0 ([eee2124](https://github.com/vinayakkulkarni/tileserver-rs/commit/eee21240d4e678568b3d33b52c066210463ff07a))
* remove redundant config.benchmark.toml ([10af658](https://github.com/vinayakkulkarni/tileserver-rs/commit/10af6586db07523f2332d87dbb5d62d5334cd4ab))
* remove TODO.md (all features implemented) ([7767498](https://github.com/vinayakkulkarni/tileserver-rs/commit/77674985ddd3a78c05b58807879b6ec1e65f3e6d))
* update bun.lock ([4d19ee9](https://github.com/vinayakkulkarni/tileserver-rs/commit/4d19ee9ce4e318ace7a59ce2ebc1eec4dbf460b0))

## [0.2.1](https://github.com/vinayakkulkarni/tileserver-rs/compare/tileserver-rs-v0.2.0...tileserver-rs-v0.2.1) (2025-12-28)


### Features

* **ci:** add multi-platform release workflows ([a08edf8](https://github.com/vinayakkulkarni/tileserver-rs/commit/a08edf808e3351eebdc9f422ee28611d4833bfc7))


### Bug Fixes

* **ci:** add actions:write permission to trigger builds ([b8e4a9a](https://github.com/vinayakkulkarni/tileserver-rs/commit/b8e4a9acf16bad83fdf9891685710ebe84777aca))
* **ci:** use macos-15-large for Intel, disable Linux ARM64 for now ([2ebb092](https://github.com/vinayakkulkarni/tileserver-rs/commit/2ebb0929ca3145f4bd6f3d886678d98b14aa39d4))


### Documentation

* add release process documentation to README and CONTRIBUTING ([247ac46](https://github.com/vinayakkulkarni/tileserver-rs/commit/247ac46d3850adba089e25f1cb0945cd0e0ac6b3))


### Code Refactoring

* **ci:** use standard artifact naming and separate homebrew workflow ([4fced3f](https://github.com/vinayakkulkarni/tileserver-rs/commit/4fced3fffabb18ef704e09050eb21938285f29ee))

## [0.2.0](https://github.com/vinayakkulkarni/tileserver-rs/compare/tileserver-rs-v0.1.0...tileserver-rs-v0.2.0) (2025-12-28)


### ⚠ BREAKING CHANGES

* move fonts in `data` directory
* pmmtiles support added
* docs
* init 6 ✨

### Features

* add native MapLibre rendering and local PMTiles support ([ed46a3d](https://github.com/vinayakkulkarni/tileserver-rs/commit/ed46a3d655a8dea80e6fbcc8e8551536f2dd4df8))
* add otel support ([013d451](https://github.com/vinayakkulkarni/tileserver-rs/commit/013d451cd3dc79625bdaf29be20bee62ea51086c))
* **api:** add static file serving, path/marker overlays, and auto-fit ([6b86148](https://github.com/vinayakkulkarni/tileserver-rs/commit/6b861485d8fd2e9f4556a46feb3baa02b71094d1))
* **ci:** add release-please for automated releases ([0bd4b2c](https://github.com/vinayakkulkarni/tileserver-rs/commit/0bd4b2c069eac540981ce038de8eea231744b807))
* **docker:** add multi-arch support (amd64 + arm64) ([1b1c39a](https://github.com/vinayakkulkarni/tileserver-rs/commit/1b1c39a8f23b5ab025f6d91125b4be9f91b890f3))
* **docs:** add analytics ✨ ([fce4861](https://github.com/vinayakkulkarni/tileserver-rs/commit/fce486137c558c0deac584b86889595f0d07cacd))
* initial setup for raster maps ([777d1a6](https://github.com/vinayakkulkarni/tileserver-rs/commit/777d1a6b49b155b7839950712be24714427c9fc2))
* pmmtiles support added ([37425e5](https://github.com/vinayakkulkarni/tileserver-rs/commit/37425e55925318123897c213aa22ddb7c44ade34))
* **release:** add homebrew formula and update release workflow ([f55dfad](https://github.com/vinayakkulkarni/tileserver-rs/commit/f55dfadee2bc56d0ba6bbac9d9fa3fc93db2f80c))
* some more changes done ✅ ([f0f444c](https://github.com/vinayakkulkarni/tileserver-rs/commit/f0f444c5d3d4a413b3c9e0e987fcd0214bffac83))


### Bug Fixes

* **ci:** use CMake presets for MapLibre Native builds ([bdb3920](https://github.com/vinayakkulkarni/tileserver-rs/commit/bdb3920a506a3b147af0cca3213157a8e112c86c))
* **ci:** use HTTPS URL for submodule (required for GitHub Actions) ([2d9c45a](https://github.com/vinayakkulkarni/tileserver-rs/commit/2d9c45aab731903a4bd9005e5d52018f2d4548c2))
* code & workflows clean up ([20f4299](https://github.com/vinayakkulkarni/tileserver-rs/commit/20f4299bf62bdb08bb1344ca4df37dbab9a6b677))
* command ([37779cc](https://github.com/vinayakkulkarni/tileserver-rs/commit/37779ccc9d91c9c2ba38529e96f9923a54815703))
* **deps:** bump @antfu/utils from 0.7.2 to 0.7.4 in /client ([6c593f8](https://github.com/vinayakkulkarni/tileserver-rs/commit/6c593f8e0e98302e46db563278edd770e2b2695a))
* **deps:** bump @antfu/utils from 0.7.2 to 0.7.4 in /client ([33f2341](https://github.com/vinayakkulkarni/tileserver-rs/commit/33f2341e10f41b52c1fd234f8dc1b200a1c1aade))
* **deps:** Bump @tanstack/vue-db from 0.0.91 to 0.0.92 ([39a7ae8](https://github.com/vinayakkulkarni/tileserver-rs/commit/39a7ae85143d4e65c37c16383e1939a9d1617d27))
* **deps:** Bump @tanstack/vue-db from 0.0.91 to 0.0.92 ([ce50e75](https://github.com/vinayakkulkarni/tileserver-rs/commit/ce50e75f2a68dbbbd3c15dfafab0dbe0c134a924))
* **deps:** bump actions/cache from 3.3.1 to 3.3.2 ([f851956](https://github.com/vinayakkulkarni/tileserver-rs/commit/f8519562ef0f6c2a781479bdd28f2648447fcdc2))
* **deps:** bump actions/cache from 3.3.2 to 3.3.3 ([2cb7321](https://github.com/vinayakkulkarni/tileserver-rs/commit/2cb732172745135793f22b313c2cdb542f3fead6))
* **deps:** bump actions/cache from 3.3.3 to 4.0.0 ([9a6dc50](https://github.com/vinayakkulkarni/tileserver-rs/commit/9a6dc50ff13d362637c55ee95361b1b5bc642697))
* **deps:** bump actions/checkout from 3 to 4 ([40cc212](https://github.com/vinayakkulkarni/tileserver-rs/commit/40cc21291fd5ca082fd1dd93ba795c9d7c3292a6))
* **deps:** Bump actions/checkout from 4 to 6 ([#463](https://github.com/vinayakkulkarni/tileserver-rs/issues/463)) ([e8593a2](https://github.com/vinayakkulkarni/tileserver-rs/commit/e8593a24faa6e8f4745239b6c3a2eac16d9eb1fd))
* **deps:** bump actions/setup-node from 3 to 4 ([9ffa2bc](https://github.com/vinayakkulkarni/tileserver-rs/commit/9ffa2bc760b3422b69bf9f1482d4911f7446dd65))
* **deps:** bump actions/upload-artifact from 4 to 6 ([6a82db6](https://github.com/vinayakkulkarni/tileserver-rs/commit/6a82db6a39b89d034fc8f38ef13897b281fcc441))
* **deps:** bump dependabot/fetch-metadata from 1.4.0 to 1.5.0 ([48ede1e](https://github.com/vinayakkulkarni/tileserver-rs/commit/48ede1eceade566f630fd57f410f971193d8ae82))
* **deps:** bump dependabot/fetch-metadata from 1.4.0 to 1.5.0 ([16ad0a9](https://github.com/vinayakkulkarni/tileserver-rs/commit/16ad0a9917c05e7fac99e3d6b428752ab7756daf))
* **deps:** bump dependabot/fetch-metadata from 1.5.0 to 1.5.1 ([a6b9aef](https://github.com/vinayakkulkarni/tileserver-rs/commit/a6b9aef6252ee445e14dd3e76ece7e30e2993d11))
* **deps:** bump dependabot/fetch-metadata from 1.5.0 to 1.5.1 ([de1eea9](https://github.com/vinayakkulkarni/tileserver-rs/commit/de1eea9dbd584c4e5eec14a94af9e950e3b6a65a))
* **deps:** bump dependabot/fetch-metadata from 1.5.1 to 1.6.0 ([2421c92](https://github.com/vinayakkulkarni/tileserver-rs/commit/2421c926879442bd87bceb1a13a5854c8d657c2d))
* **deps:** bump dependabot/fetch-metadata from 1.5.1 to 1.6.0 ([b3bec91](https://github.com/vinayakkulkarni/tileserver-rs/commit/b3bec9134886c317e119558bbbaad534f3745465))
* **deps:** bump dependabot/fetch-metadata from 1.6.0 to 2.0.0 ([210bf8a](https://github.com/vinayakkulkarni/tileserver-rs/commit/210bf8aef4d9180efd69aa153e6be9cd060fdac7))
* **deps:** bump dependabot/fetch-metadata from 2.0.0 to 2.4.0 ([6eab1e2](https://github.com/vinayakkulkarni/tileserver-rs/commit/6eab1e2fa48fdffe155440dce347458f88936c0d))
* **deps:** bump dependabot/fetch-metadata from 2.0.0 to 2.4.0 ([ac2418d](https://github.com/vinayakkulkarni/tileserver-rs/commit/ac2418ded249dbd0987a109757628f2d5677f98a))
* **deps:** bump semver from 5.7.1 to 5.7.2 ([9462d29](https://github.com/vinayakkulkarni/tileserver-rs/commit/9462d29f01bc939226369fa4c48ce63f52504a83))
* **deps:** bump semver from 5.7.1 to 5.7.2 ([005b7a2](https://github.com/vinayakkulkarni/tileserver-rs/commit/005b7a2f90e26a6226a1081758386197d0340684))
* **deps:** bump semver from 5.7.1 to 5.7.2 in /client ([a587b10](https://github.com/vinayakkulkarni/tileserver-rs/commit/a587b10165d6f1945db607582f07d62b77cb8186))
* **deps:** bump semver from 5.7.1 to 5.7.2 in /client ([f2a267f](https://github.com/vinayakkulkarni/tileserver-rs/commit/f2a267fbbfe036031889f00b851d596f4c350aff))
* **docker:** revert to amd64-only (ARM runners need public repo) ([50baf31](https://github.com/vinayakkulkarni/tileserver-rs/commit/50baf31879ab5ce023712428fb7b3374056fc6e1))
* **docker:** use Rust 1.85 for Edition 2024 support (pxfm crate) ([5974985](https://github.com/vinayakkulkarni/tileserver-rs/commit/5974985587ce0a618a44951eb96fce75242bbcf0))
* **docker:** use Rust 1.92 (latest stable) ([e43672f](https://github.com/vinayakkulkarni/tileserver-rs/commit/e43672f7b93ad0877c6cd0a8f5a2b209f0e4e862))
* layer vis in map ([1057844](https://github.com/vinayakkulkarni/tileserver-rs/commit/10578442aac96994645af35ece9083ff70367225))
* lockfile issues ([db4fa13](https://github.com/vinayakkulkarni/tileserver-rs/commit/db4fa13901ac33c51ebe1d0c50a85431408af164))
* resolve clippy warnings in maplibre-native-sys build.rs ([5ca8316](https://github.com/vinayakkulkarni/tileserver-rs/commit/5ca83162e19b8aeb02479e2c5d90f180d7306ea4))
* **security:** add path traversal protection and DoS limits ([cff7457](https://github.com/vinayakkulkarni/tileserver-rs/commit/cff745711f1e597285311ca2e53e77b55468bb96))
* static bundle ([2617dcf](https://github.com/vinayakkulkarni/tileserver-rs/commit/2617dcf7490c2a7f1465a2fbe672a575f8d8ddd8))
* style loading issues ([ea0511e](https://github.com/vinayakkulkarni/tileserver-rs/commit/ea0511e254dce825e78b6d32bedabe99341e59ee))
* tiptap issue https://github.com/nuxt/ui/issues/5710#issuecomment-3675516020 ([707fba9](https://github.com/vinayakkulkarni/tileserver-rs/commit/707fba9c0c5ef6316f9c42d50637641fda93dbcf))


### Documentation

* add CONTRIBUTING.md and setup maplibre-native as submodule ([0334000](https://github.com/vinayakkulkarni/tileserver-rs/commit/033400072e64d06fe0cf098fabf235b15b86c9fe))
* add fonts configuration and new API endpoints ([d8f01b7](https://github.com/vinayakkulkarni/tileserver-rs/commit/d8f01b7d933f4ad82e288fdc3930c3e53fb4cad0))
* add instructions to clear cargo cache after building MapLibre Native ([4f87fbf](https://github.com/vinayakkulkarni/tileserver-rs/commit/4f87fbfaa650c47e2bf2291ee66f4e15b0868edb))
* improve submodule instructions in README and CONTRIBUTING ([3ec4acf](https://github.com/vinayakkulkarni/tileserver-rs/commit/3ec4acf92b25252bebafd813ed80efa817d9ac23))
* **installation:** add homebrew and pre-built binary instructions ([2ea51eb](https://github.com/vinayakkulkarni/tileserver-rs/commit/2ea51ebef1f40211743a14ca2aa05e6c026f57b4))
* update README, CONTRIBUTING, and configuration docs ([d3a53bb](https://github.com/vinayakkulkarni/tileserver-rs/commit/d3a53bbb3f62e48ba541647131c50d0c90ce8009))


### Miscellaneous

* add maplibre-native submodule reference ([507fdb1](https://github.com/vinayakkulkarni/tileserver-rs/commit/507fdb1abebb47ffd0aeab830cedc0bf161cdc46))
* add sample pmtiles ([f6f3e1f](https://github.com/vinayakkulkarni/tileserver-rs/commit/f6f3e1fcae98b393007935bcdce0d689f4dbb1e6))
* bump bun to 1.3.5 ([c0ed0b2](https://github.com/vinayakkulkarni/tileserver-rs/commit/c0ed0b2053237a8a863bf9bc26e71fe214532f53))
* bump dep ([56d2fdc](https://github.com/vinayakkulkarni/tileserver-rs/commit/56d2fdc886a85127199fa1de33a9b6caa8e71862))
* bump deps ([437bde6](https://github.com/vinayakkulkarni/tileserver-rs/commit/437bde6570295c4c3bed3c3dc4fb4dae349ef4bb))
* bump deps ([6d60de6](https://github.com/vinayakkulkarni/tileserver-rs/commit/6d60de6faffd35d17499e657079c509909655f0e))
* **ci:** update workflows and use actions/checkout@v6 ([4df2aab](https://github.com/vinayakkulkarni/tileserver-rs/commit/4df2aab885c6d732a86843dce51c4eab3ede3525))
* dependabot config updated ([32bbcca](https://github.com/vinayakkulkarni/tileserver-rs/commit/32bbccaac4be4ba64e043f0234c9cdbc22e760fc))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.13 to 8.9.15 in /client ([bc0cd23](https://github.com/vinayakkulkarni/tileserver-rs/commit/bc0cd23745b9cd53022eb6f33f54eb4506e15ed6))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.13 to 8.9.15 in /client ([bcd614e](https://github.com/vinayakkulkarni/tileserver-rs/commit/bcd614e0cc62e7c71742f330204292c5fe777812))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.15 to 8.9.16 in /client ([8b6e191](https://github.com/vinayakkulkarni/tileserver-rs/commit/8b6e191b76bae699d954f466b260473e69e5099d))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.15 to 8.9.16 in /client ([ae00e4e](https://github.com/vinayakkulkarni/tileserver-rs/commit/ae00e4ef9ae9b824a63ed1a6b063c5f981bce03b))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.16 to 8.9.17 in /client ([1f16e30](https://github.com/vinayakkulkarni/tileserver-rs/commit/1f16e308ae0cca3eb1592047fc6676250515ee96))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.16 to 8.9.17 in /client ([da17fc1](https://github.com/vinayakkulkarni/tileserver-rs/commit/da17fc1bb0262cd7638c34315e1d8f934de2146a))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.17 to 8.9.18 in /client ([ae2c20b](https://github.com/vinayakkulkarni/tileserver-rs/commit/ae2c20b2a7fc6b6ee298dfa1070ae1c768fb62a7))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.17 to 8.9.18 in /client ([055dfce](https://github.com/vinayakkulkarni/tileserver-rs/commit/055dfce3ec2f39cae6666a7bf430d3e6e0b14e2e))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.18 to 8.9.19 in /client ([239eb0b](https://github.com/vinayakkulkarni/tileserver-rs/commit/239eb0b0049d041ab7b7ed86d73b3aa0a8c6f599))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.18 to 8.9.19 in /client ([f1eb66b](https://github.com/vinayakkulkarni/tileserver-rs/commit/f1eb66b2c33f6889784a86bf965d99772aa12e0b))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.19 to 8.9.20 in /client ([8ea36de](https://github.com/vinayakkulkarni/tileserver-rs/commit/8ea36de81becdb08788746945fc290ead023e998))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.19 to 8.9.20 in /client ([00a3c7f](https://github.com/vinayakkulkarni/tileserver-rs/commit/00a3c7f9537bb6f5678a1f1125d46c30c080941b))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.20 to 8.9.21 in /client ([2db0f98](https://github.com/vinayakkulkarni/tileserver-rs/commit/2db0f988adfc31bcb7fa7214b1fbd74cc863b129))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.20 to 8.9.21 in /client ([6719367](https://github.com/vinayakkulkarni/tileserver-rs/commit/6719367d81675939817025171b8f730d981ef380))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.21 to 8.9.22 in /client ([aa84398](https://github.com/vinayakkulkarni/tileserver-rs/commit/aa8439882d84b49c4a339749b1683ff661c04651))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.21 to 8.9.22 in /client ([16cd2e9](https://github.com/vinayakkulkarni/tileserver-rs/commit/16cd2e9aaaeaa94c036de91bd77c96bf51daafeb))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.22 to 8.9.23 in /client ([3658d36](https://github.com/vinayakkulkarni/tileserver-rs/commit/3658d3665885cd33a7e0ec40dd2e307395803205))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.22 to 8.9.23 in /client ([dafaff0](https://github.com/vinayakkulkarni/tileserver-rs/commit/dafaff0b94d901b4013aeb20df08ccabc22bdfad))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.23 to 8.9.25 in /client ([b98fba3](https://github.com/vinayakkulkarni/tileserver-rs/commit/b98fba3247c1f3b3c744c47fd0d6987f7cfd069f))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.23 to 8.9.25 in /client ([7f885a8](https://github.com/vinayakkulkarni/tileserver-rs/commit/7f885a8c764cac7938cef02517b3d4639a43385a))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.25 to 8.9.26 in /client ([cde9b6f](https://github.com/vinayakkulkarni/tileserver-rs/commit/cde9b6f0b16fdd5c832851f6fc0ec8ba399c1323))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.25 to 8.9.26 in /client ([ca99044](https://github.com/vinayakkulkarni/tileserver-rs/commit/ca9904433b466aa8b56fb01005b47306699955ef))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.26 to 8.9.27 in /client ([8d55b1c](https://github.com/vinayakkulkarni/tileserver-rs/commit/8d55b1c01211fcfe75f0b0bdf9c75d8cd221763f))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.26 to 8.9.27 in /client ([3373e3d](https://github.com/vinayakkulkarni/tileserver-rs/commit/3373e3d0c665f93410d153c213ef343e98b856b8))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.27 to 8.9.28 in /client ([96b95a0](https://github.com/vinayakkulkarni/tileserver-rs/commit/96b95a0abae97262f6d30d967c0d3e20748ccd2d))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.27 to 8.9.28 in /client ([ee61707](https://github.com/vinayakkulkarni/tileserver-rs/commit/ee61707677db6500f400bba5a8a08b0c5d6c7cd1))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.28 to 8.9.29 in /client ([2a9dd55](https://github.com/vinayakkulkarni/tileserver-rs/commit/2a9dd55c8fe07828adf51654eab17aa15751652b))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.28 to 8.9.29 in /client ([496f5ca](https://github.com/vinayakkulkarni/tileserver-rs/commit/496f5cad88a4334164917132cfeb4971fa584a34))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.29 to 8.9.30 in /client ([6347fb2](https://github.com/vinayakkulkarni/tileserver-rs/commit/6347fb212f7f596eaf8706d9a969c16477f01770))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.29 to 8.9.30 in /client ([96149b2](https://github.com/vinayakkulkarni/tileserver-rs/commit/96149b27a86d20ebe4d2e407527b9af437154503))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.30 to 8.9.31 in /client ([c748dfc](https://github.com/vinayakkulkarni/tileserver-rs/commit/c748dfca1600914ff48455fbe761e198235cab4f))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.30 to 8.9.31 in /client ([950a795](https://github.com/vinayakkulkarni/tileserver-rs/commit/950a795bf6790d9ca2c77bee4f3b36ae64c51af0))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.31 to 8.9.32 in /client ([5e18684](https://github.com/vinayakkulkarni/tileserver-rs/commit/5e186846e3d5138cf2bb59eafbf53d6f6b064dbe))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/layers from 8.9.31 to 8.9.32 in /client ([15813a2](https://github.com/vinayakkulkarni/tileserver-rs/commit/15813a213818ddd07492906db8bda2ad5e735a91))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.13 to 8.9.15 in /client ([09ddbdd](https://github.com/vinayakkulkarni/tileserver-rs/commit/09ddbdd5857cb118c7d1ca1c8b201ca123433811))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.13 to 8.9.15 in /client ([8ffa2b3](https://github.com/vinayakkulkarni/tileserver-rs/commit/8ffa2b349020bf0d6103d71de8b3dad7a1c9b44f))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.15 to 8.9.16 in /client ([00fc063](https://github.com/vinayakkulkarni/tileserver-rs/commit/00fc0633f595ab95ec895b671e5b9c87e97c772f))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.15 to 8.9.16 in /client ([d598987](https://github.com/vinayakkulkarni/tileserver-rs/commit/d598987a2dce4e3b38d2e7210f8db2598760449b))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.16 to 8.9.17 in /client ([e3938ec](https://github.com/vinayakkulkarni/tileserver-rs/commit/e3938ec9397c557fdd152d55401e3e1f5abc7546))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.16 to 8.9.17 in /client ([237cc49](https://github.com/vinayakkulkarni/tileserver-rs/commit/237cc492003bec3cfe8cf6a658c6e32c0d215720))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.17 to 8.9.18 in /client ([6830b05](https://github.com/vinayakkulkarni/tileserver-rs/commit/6830b0560b621079f772b30a6c29180975fd0971))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.17 to 8.9.18 in /client ([01437ea](https://github.com/vinayakkulkarni/tileserver-rs/commit/01437eadc766d6eef2d7800321c8a0e2fca217db))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.18 to 8.9.19 in /client ([2b88140](https://github.com/vinayakkulkarni/tileserver-rs/commit/2b88140d9df7feb8b472aa1ec118d8c1ffb714f4))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.18 to 8.9.19 in /client ([8206568](https://github.com/vinayakkulkarni/tileserver-rs/commit/820656805c0a479acea8961a68da20667d5eb77c))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.19 to 8.9.20 in /client ([0596fb1](https://github.com/vinayakkulkarni/tileserver-rs/commit/0596fb140d7472c365726ea656814b5193e58a47))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.19 to 8.9.20 in /client ([55be2cb](https://github.com/vinayakkulkarni/tileserver-rs/commit/55be2cbd30afa733244e930db5e37722c8f2e8ed))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.20 to 8.9.21 in /client ([35b352b](https://github.com/vinayakkulkarni/tileserver-rs/commit/35b352bcc9c4b7c6537208d930e836c3c4594038))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.20 to 8.9.21 in /client ([4fbee8f](https://github.com/vinayakkulkarni/tileserver-rs/commit/4fbee8fcac127620bc178c69712c1a3cb70fb62c))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.21 to 8.9.22 in /client ([06a387d](https://github.com/vinayakkulkarni/tileserver-rs/commit/06a387d261faa501917135650483d46d6659dcb3))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.21 to 8.9.22 in /client ([974e749](https://github.com/vinayakkulkarni/tileserver-rs/commit/974e7491902645a679cc58e4e5d095017ef23d61))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.22 to 8.9.23 in /client ([1d3f366](https://github.com/vinayakkulkarni/tileserver-rs/commit/1d3f3669738dd167c6edb82667bc596ff93990dc))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.22 to 8.9.23 in /client ([95fa952](https://github.com/vinayakkulkarni/tileserver-rs/commit/95fa952d38c43e1ddf44425a2a515cbc92acc0dd))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.23 to 8.9.25 in /client ([08c206e](https://github.com/vinayakkulkarni/tileserver-rs/commit/08c206eeaa043c6ed4ca922f63b9b2912da04c0b))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.23 to 8.9.25 in /client ([f49f8a9](https://github.com/vinayakkulkarni/tileserver-rs/commit/f49f8a98286ab00df10b9f891e5a37ccd3e0ebca))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.25 to 8.9.26 in /client ([40f6092](https://github.com/vinayakkulkarni/tileserver-rs/commit/40f60924fe56f01ba6dda41cf73e65b80833c94a))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.25 to 8.9.26 in /client ([96c2071](https://github.com/vinayakkulkarni/tileserver-rs/commit/96c2071e898679fe04e7ffc7cba0cbd63dcc9278))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.26 to 8.9.27 in /client ([c32ac84](https://github.com/vinayakkulkarni/tileserver-rs/commit/c32ac84b86e1090ad13ab99512a6fa318f776c05))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.26 to 8.9.27 in /client ([eec7615](https://github.com/vinayakkulkarni/tileserver-rs/commit/eec76153389f903c85a0cbff5fa070d671c0e6bb))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.27 to 8.9.28 in /client ([478cdd8](https://github.com/vinayakkulkarni/tileserver-rs/commit/478cdd8c8ef678864743415255d72b3c1b971802))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.27 to 8.9.28 in /client ([12aa821](https://github.com/vinayakkulkarni/tileserver-rs/commit/12aa821c4984da385cadfae65c348bb84bd2a99d))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.28 to 8.9.29 in /client ([c1a2992](https://github.com/vinayakkulkarni/tileserver-rs/commit/c1a299261ee78ebe6df32df76ac5d1a3b2a3055c))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.28 to 8.9.29 in /client ([f99d3fb](https://github.com/vinayakkulkarni/tileserver-rs/commit/f99d3fb18c57a65aee347c1aded16e939e137201))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.29 to 8.9.30 in /client ([9ee5848](https://github.com/vinayakkulkarni/tileserver-rs/commit/9ee5848125e6964fe62a3dfa2be21f998543b1f7))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.29 to 8.9.30 in /client ([466691a](https://github.com/vinayakkulkarni/tileserver-rs/commit/466691a526b739389f66fbeb863758c1472393fe))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.30 to 8.9.31 in /client ([7b4a444](https://github.com/vinayakkulkarni/tileserver-rs/commit/7b4a44455f9261d83dc4fe3d475796713c738bee))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.30 to 8.9.31 in /client ([e0f4fd5](https://github.com/vinayakkulkarni/tileserver-rs/commit/e0f4fd55bffd895cda3907201ceaac69464e227e))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.31 to 8.9.32 in /client ([8bfa133](https://github.com/vinayakkulkarni/tileserver-rs/commit/8bfa13380e3ed1267fb6749468832613ee39814d))
* **deps-dev:** bump [@deck](https://github.com/deck).gl/mapbox from 8.9.31 to 8.9.32 in /client ([ae40bf7](https://github.com/vinayakkulkarni/tileserver-rs/commit/ae40bf725230d2a3ef0484d9626a1c7f81867b96))
* **deps-dev:** bump @babel/traverse from 7.22.11 to 7.23.2 in /client ([fc285b3](https://github.com/vinayakkulkarni/tileserver-rs/commit/fc285b3275e187271b9c4aeef5eb39fac78c76b2))
* **deps-dev:** bump @babel/traverse from 7.22.11 to 7.23.2 in /client ([b52582e](https://github.com/vinayakkulkarni/tileserver-rs/commit/b52582e50f28aa3809eec5ab552a85562c9555a1))
* **deps-dev:** bump @commitlint/cli from 17.6.3 to 17.6.5 ([3a0efa5](https://github.com/vinayakkulkarni/tileserver-rs/commit/3a0efa50617f529e38da2bad974b461ca26631e6))
* **deps-dev:** bump @commitlint/cli from 17.6.3 to 17.6.5 ([bcd3008](https://github.com/vinayakkulkarni/tileserver-rs/commit/bcd3008cc3f2665c856af8aefc34f420c3e1d2be))
* **deps-dev:** bump @commitlint/cli from 17.6.5 to 17.6.6 ([a8ea25c](https://github.com/vinayakkulkarni/tileserver-rs/commit/a8ea25c93fdfbb0eef662a089b457c375a226c2b))
* **deps-dev:** bump @commitlint/cli from 17.6.5 to 17.6.6 ([32347bc](https://github.com/vinayakkulkarni/tileserver-rs/commit/32347bc0a081b39695b407160bc8b5a9267a8848))
* **deps-dev:** bump @commitlint/cli from 17.6.6 to 17.6.7 ([d699f09](https://github.com/vinayakkulkarni/tileserver-rs/commit/d699f09ac00b20257f1fd2abf5049317a88cd892))
* **deps-dev:** bump @commitlint/cli from 17.6.6 to 17.6.7 ([049ab45](https://github.com/vinayakkulkarni/tileserver-rs/commit/049ab452cb546cc7596b41e43c9aead067f1d470))
* **deps-dev:** bump @commitlint/cli from 17.6.7 to 17.7.0 ([9ad54ea](https://github.com/vinayakkulkarni/tileserver-rs/commit/9ad54eaf5ae70ec0d7820615614f7dbd2f04334f))
* **deps-dev:** bump @commitlint/cli from 17.6.7 to 17.7.0 ([7fe1437](https://github.com/vinayakkulkarni/tileserver-rs/commit/7fe1437cec2d6aae4fcff322fd323784e674170b))
* **deps-dev:** bump @commitlint/cli from 17.7.0 to 17.7.1 ([1b90cc8](https://github.com/vinayakkulkarni/tileserver-rs/commit/1b90cc8c123e4c5ebb59bc18ea2b0f96a184f969))
* **deps-dev:** bump @commitlint/cli from 17.7.0 to 17.7.1 ([9a12b89](https://github.com/vinayakkulkarni/tileserver-rs/commit/9a12b89ac08eb178c9101344b75107f400f553bd))
* **deps-dev:** bump @commitlint/cli from 17.7.1 to 17.7.2 ([5e088c1](https://github.com/vinayakkulkarni/tileserver-rs/commit/5e088c1dec8e693a3cb44bfdfe315cdd537d0b0c))
* **deps-dev:** bump @commitlint/cli from 17.7.1 to 17.7.2 ([3eeb541](https://github.com/vinayakkulkarni/tileserver-rs/commit/3eeb5417f793d86d5d7849b39ba67cafbf6f2695))
* **deps-dev:** bump @commitlint/cli from 17.7.2 to 17.8.0 ([ead83c8](https://github.com/vinayakkulkarni/tileserver-rs/commit/ead83c888dfa214106faa7e032c1f9a738c1788a))
* **deps-dev:** bump @commitlint/cli from 17.7.2 to 17.8.0 ([31b838b](https://github.com/vinayakkulkarni/tileserver-rs/commit/31b838b89e59742b3cb15cd6f0cffdf40589156f))
* **deps-dev:** bump @commitlint/cli from 17.8.0 to 18.4.2 ([2fda7a9](https://github.com/vinayakkulkarni/tileserver-rs/commit/2fda7a918d9abb1ff4f35037b81b90489c4483f3))
* **deps-dev:** bump @commitlint/cli from 18.4.2 to 18.4.3 ([958e820](https://github.com/vinayakkulkarni/tileserver-rs/commit/958e820c2de07953e2f3a19ef5cd3b7dd1e19559))
* **deps-dev:** bump @commitlint/cli from 18.4.2 to 18.4.3 ([2500609](https://github.com/vinayakkulkarni/tileserver-rs/commit/25006093b649cd7f92aba3e52972bf6a0fc57d0c))
* **deps-dev:** bump @commitlint/cli from 18.4.3 to 18.6.0 ([e03282c](https://github.com/vinayakkulkarni/tileserver-rs/commit/e03282c3fe4f6da006078eef0e272bd4b2acda98))
* **deps-dev:** bump @commitlint/config-conventional ([6d467ce](https://github.com/vinayakkulkarni/tileserver-rs/commit/6d467ce42b1f13ebde4906940a5bfadcfcc80f60))
* **deps-dev:** bump @commitlint/config-conventional ([e1ad555](https://github.com/vinayakkulkarni/tileserver-rs/commit/e1ad5552a1934a62cea01a27e597a3afb42bf0f2))
* **deps-dev:** bump @commitlint/config-conventional ([12d6fdd](https://github.com/vinayakkulkarni/tileserver-rs/commit/12d6fdd4e72b4214519adbb3fe3b8b55e5470825))
* **deps-dev:** bump @commitlint/config-conventional ([c18a301](https://github.com/vinayakkulkarni/tileserver-rs/commit/c18a3016aa5ad0434e3b5b3f2329ea347003a10b))
* **deps-dev:** bump @commitlint/config-conventional ([d8bab3a](https://github.com/vinayakkulkarni/tileserver-rs/commit/d8bab3a7aaca2b050a466422f1f0b82560c1ac98))
* **deps-dev:** bump @commitlint/config-conventional ([261a86c](https://github.com/vinayakkulkarni/tileserver-rs/commit/261a86c8079320028a7737f00162750c76706a58))
* **deps-dev:** bump @commitlint/config-conventional ([2a66f6e](https://github.com/vinayakkulkarni/tileserver-rs/commit/2a66f6e8eec7d47036a9aa2679dafae945f40b82))
* **deps-dev:** bump @commitlint/config-conventional ([8018587](https://github.com/vinayakkulkarni/tileserver-rs/commit/801858739fe5dad1858ce83636408213942827e9))
* **deps-dev:** bump @commitlint/config-conventional from 17.6.3 to 17.6.5 ([d4e9076](https://github.com/vinayakkulkarni/tileserver-rs/commit/d4e9076852661cd91706767a9ae01c136f39905d))
* **deps-dev:** bump @commitlint/config-conventional from 17.6.5 to 17.6.6 ([ce8e22b](https://github.com/vinayakkulkarni/tileserver-rs/commit/ce8e22b5f29f38476f220eb305808b7fe4f788fb))
* **deps-dev:** bump @commitlint/config-conventional from 17.6.6 to 17.6.7 ([2ec7778](https://github.com/vinayakkulkarni/tileserver-rs/commit/2ec7778ac1b78d21f8966975a5ba0f0a876b11d7))
* **deps-dev:** bump @commitlint/config-conventional from 17.6.7 to 17.7.0 ([f86e339](https://github.com/vinayakkulkarni/tileserver-rs/commit/f86e33951250fb7c91da33e8fe06b6d56ccb391b))
* **deps-dev:** bump @commitlint/config-conventional from 17.7.0 to 17.8.0 ([f7fc730](https://github.com/vinayakkulkarni/tileserver-rs/commit/f7fc73039c7a7aae1821440e89f07a0035ef8d66))
* **deps-dev:** bump @commitlint/config-conventional from 18.4.2 to 18.4.3 ([af12810](https://github.com/vinayakkulkarni/tileserver-rs/commit/af12810f67691f73d0d606ca5c5dc82510771bf5))
* **deps-dev:** bump @nuxtjs/plausible from 0.2.0 to 0.2.1 in /client ([33afe62](https://github.com/vinayakkulkarni/tileserver-rs/commit/33afe62dcc1d9d3699f3fe371658366ec3b1148f))
* **deps-dev:** bump @nuxtjs/plausible from 0.2.1 to 0.2.3 in /client ([a3ad25e](https://github.com/vinayakkulkarni/tileserver-rs/commit/a3ad25e8e8853be91713526443d1f7f981884d40))
* **deps-dev:** bump @types/d3-dsv from 3.0.1 to 3.0.2 in /client ([80b06a1](https://github.com/vinayakkulkarni/tileserver-rs/commit/80b06a1b19ec1e6485d30a11dc5a3f3a6bd8f0f5))
* **deps-dev:** bump @types/d3-dsv from 3.0.1 to 3.0.2 in /client ([0d0776e](https://github.com/vinayakkulkarni/tileserver-rs/commit/0d0776e94895eaf39b53842616b8c109988ec47a))
* **deps-dev:** bump @types/d3-dsv from 3.0.2 to 3.0.4 in /client ([1a1aa42](https://github.com/vinayakkulkarni/tileserver-rs/commit/1a1aa4286dbcf97e27e061efd3de7c097119fd13))
* **deps-dev:** bump @types/d3-dsv from 3.0.2 to 3.0.4 in /client ([977bbc7](https://github.com/vinayakkulkarni/tileserver-rs/commit/977bbc77532ab3d0fe34100d6d1a9c48467d2308))
* **deps-dev:** bump @types/d3-dsv from 3.0.4 to 3.0.5 in /client ([3fe4391](https://github.com/vinayakkulkarni/tileserver-rs/commit/3fe43911abb84aff350a0ffebfb20e50603eac2a))
* **deps-dev:** bump @types/d3-dsv from 3.0.4 to 3.0.5 in /client ([f4608ae](https://github.com/vinayakkulkarni/tileserver-rs/commit/f4608ae9340a99d85c17b7e1278e075b015157d3))
* **deps-dev:** bump @types/d3-dsv from 3.0.5 to 3.0.6 in /client ([4ac1e80](https://github.com/vinayakkulkarni/tileserver-rs/commit/4ac1e8041a917dbeea59f4a9d7faa1bf85513a71))
* **deps-dev:** bump @types/d3-dsv from 3.0.5 to 3.0.6 in /client ([e41caa7](https://github.com/vinayakkulkarni/tileserver-rs/commit/e41caa7c61a5fc6c936b9609e9597ef09b827ca1))
* **deps-dev:** bump @types/d3-dsv from 3.0.6 to 3.0.7 in /client ([fa0a713](https://github.com/vinayakkulkarni/tileserver-rs/commit/fa0a71364bd10077664159af24231679bb2b9057))
* **deps-dev:** bump @types/d3-dsv from 3.0.6 to 3.0.7 in /client ([b22d4ae](https://github.com/vinayakkulkarni/tileserver-rs/commit/b22d4ae54ecaf00291c01662ab2b96c8e2a482af))
* **deps-dev:** bump @types/geojson from 7946.0.10 to 7946.0.11 in /client ([796e0c4](https://github.com/vinayakkulkarni/tileserver-rs/commit/796e0c45dd2c190953134c9eb428f8f4549af768))
* **deps-dev:** bump @types/geojson from 7946.0.11 to 7946.0.12 in /client ([bf1813c](https://github.com/vinayakkulkarni/tileserver-rs/commit/bf1813c245971bbe0826adca8c1d5b9b0269d67b))
* **deps-dev:** bump @types/geojson from 7946.0.12 to 7946.0.13 in /client ([af7f4fd](https://github.com/vinayakkulkarni/tileserver-rs/commit/af7f4fdfe95e316829c39fa346d6ef457c4d7f73))
* **deps-dev:** bump @types/geojson in /client ([597b7d9](https://github.com/vinayakkulkarni/tileserver-rs/commit/597b7d92394cab392045f0e01af5dd3381ed4c93))
* **deps-dev:** bump @types/geojson in /client ([2fff04d](https://github.com/vinayakkulkarni/tileserver-rs/commit/2fff04d22b4d293646b3980bb25d6304b4c4f0c3))
* **deps-dev:** bump @types/geojson in /client ([8e69516](https://github.com/vinayakkulkarni/tileserver-rs/commit/8e69516bf15e16a7f098d5eb2590eaefb53a5bcb))
* **deps-dev:** bump @types/uuid from 9.0.1 to 9.0.2 in /client ([06dd571](https://github.com/vinayakkulkarni/tileserver-rs/commit/06dd571805e159fda6c7e03de3e0543b9241b9d9))
* **deps-dev:** bump @types/uuid from 9.0.1 to 9.0.2 in /client ([8f52649](https://github.com/vinayakkulkarni/tileserver-rs/commit/8f5264996304f45bcdaef20c2cb3f587aaf7edb4))
* **deps-dev:** bump @types/uuid from 9.0.2 to 9.0.3 in /client ([5aca243](https://github.com/vinayakkulkarni/tileserver-rs/commit/5aca2438e882a2f14e2d5e68153deab7806a71be))
* **deps-dev:** bump @types/uuid from 9.0.2 to 9.0.3 in /client ([631b611](https://github.com/vinayakkulkarni/tileserver-rs/commit/631b611f7133733d1bc230405590c60fec51df98))
* **deps-dev:** bump @types/uuid from 9.0.3 to 9.0.4 in /client ([c2f9d95](https://github.com/vinayakkulkarni/tileserver-rs/commit/c2f9d95ae29aa43a7f7943865b781028fa6c478f))
* **deps-dev:** bump @types/uuid from 9.0.3 to 9.0.4 in /client ([f1ecc0f](https://github.com/vinayakkulkarni/tileserver-rs/commit/f1ecc0fd4bb2f4265a3d7492549caea4a8cc79b4))
* **deps-dev:** bump @types/uuid from 9.0.4 to 9.0.5 in /client ([27c9509](https://github.com/vinayakkulkarni/tileserver-rs/commit/27c9509b3f9304cc52748f223f84128ff5b8d7ea))
* **deps-dev:** bump @types/uuid from 9.0.4 to 9.0.5 in /client ([51dd4bb](https://github.com/vinayakkulkarni/tileserver-rs/commit/51dd4bb367c7e5ed01762e0a09ac98f63bc4f9b2))
* **deps-dev:** bump @types/uuid from 9.0.5 to 9.0.6 in /client ([c768f6a](https://github.com/vinayakkulkarni/tileserver-rs/commit/c768f6ad040f921cabf5ac086b9e4a6928776676))
* **deps-dev:** bump @types/uuid from 9.0.5 to 9.0.6 in /client ([683537a](https://github.com/vinayakkulkarni/tileserver-rs/commit/683537add8ca9fbc6d7119b2d03a17302d460c21))
* **deps-dev:** bump @types/uuid from 9.0.6 to 9.0.7 in /client ([3362f01](https://github.com/vinayakkulkarni/tileserver-rs/commit/3362f013216c14672a2fe5c0d4591c7f3cbb9fe0))
* **deps-dev:** bump @types/uuid from 9.0.6 to 9.0.7 in /client ([e0fcdcd](https://github.com/vinayakkulkarni/tileserver-rs/commit/e0fcdcd6c8e30bda827dd7fa087dc113d135d7de))
* **deps-dev:** bump @typescript-eslint/eslint-plugin from 5.59.11 to 5.60.0 in /client ([c52f5bc](https://github.com/vinayakkulkarni/tileserver-rs/commit/c52f5bc7f8cba61842b0a05d18e3adde7c0e28f2))
* **deps-dev:** bump @typescript-eslint/eslint-plugin from 5.59.2 to 5.59.5 in /client ([525fb98](https://github.com/vinayakkulkarni/tileserver-rs/commit/525fb9870d750cf516d8601dac171f2dee41a248))
* **deps-dev:** bump @typescript-eslint/eslint-plugin from 5.59.5 to 5.59.6 in /client ([ab785d0](https://github.com/vinayakkulkarni/tileserver-rs/commit/ab785d0085694b8eb50e7c86213b471a182c0911))
* **deps-dev:** bump @typescript-eslint/eslint-plugin from 5.59.6 to 5.59.7 in /client ([36ecc25](https://github.com/vinayakkulkarni/tileserver-rs/commit/36ecc25b22cfee450a01e522a146e14c3185f567))
* **deps-dev:** bump @typescript-eslint/eslint-plugin from 5.59.7 to 5.59.8 in /client ([1716fd2](https://github.com/vinayakkulkarni/tileserver-rs/commit/1716fd2bdad5f15f326d91dadb02dddd2e47ffd4))
* **deps-dev:** bump @typescript-eslint/eslint-plugin from 5.59.8 to 5.59.9 in /client ([ef3b0e8](https://github.com/vinayakkulkarni/tileserver-rs/commit/ef3b0e89454d1c75c6074295a1e549e48699b067))
* **deps-dev:** bump @typescript-eslint/eslint-plugin from 5.59.9 to 5.59.11 in /client ([ddac856](https://github.com/vinayakkulkarni/tileserver-rs/commit/ddac856a40ed4fa6a92362bb564a771c06eea519))
* **deps-dev:** bump @typescript-eslint/eslint-plugin from 5.60.0 to 5.60.1 in /client ([2f9c30c](https://github.com/vinayakkulkarni/tileserver-rs/commit/2f9c30c9c130f5de88352c145d81319b4fbb7915))
* **deps-dev:** bump @typescript-eslint/eslint-plugin from 5.60.1 to 5.61.0 in /client ([0525ef9](https://github.com/vinayakkulkarni/tileserver-rs/commit/0525ef939637f41d9ffb3945483925f434eef317))
* **deps-dev:** bump @typescript-eslint/eslint-plugin in /client ([287ed49](https://github.com/vinayakkulkarni/tileserver-rs/commit/287ed494568b0e352f26a00c58530285ff9b2d73))
* **deps-dev:** bump @typescript-eslint/eslint-plugin in /client ([43f7fda](https://github.com/vinayakkulkarni/tileserver-rs/commit/43f7fda13a4ed38ca9daf72be9b47444bcdaf0d1))
* **deps-dev:** bump @typescript-eslint/eslint-plugin in /client ([856a071](https://github.com/vinayakkulkarni/tileserver-rs/commit/856a071cc49e26b57b939b25f08a31b20f052de6))
* **deps-dev:** bump @typescript-eslint/eslint-plugin in /client ([b1a02d7](https://github.com/vinayakkulkarni/tileserver-rs/commit/b1a02d73b7b6b80fc2325d696cbf4c3ebd05c48a))
* **deps-dev:** bump @typescript-eslint/eslint-plugin in /client ([7955899](https://github.com/vinayakkulkarni/tileserver-rs/commit/79558994b2f30628846b51c361a5aa70c206d7d9))
* **deps-dev:** bump @typescript-eslint/eslint-plugin in /client ([74534e7](https://github.com/vinayakkulkarni/tileserver-rs/commit/74534e75b11fd413baea012ec5d4b86436f72525))
* **deps-dev:** bump @typescript-eslint/eslint-plugin in /client ([df13c78](https://github.com/vinayakkulkarni/tileserver-rs/commit/df13c780d6c8bba08b78d6b7376e3017d049cf36))
* **deps-dev:** bump @typescript-eslint/eslint-plugin in /client ([ce3cd45](https://github.com/vinayakkulkarni/tileserver-rs/commit/ce3cd454e58cffded7a3792f4023f007154cfa61))
* **deps-dev:** bump @typescript-eslint/eslint-plugin in /client ([5b16940](https://github.com/vinayakkulkarni/tileserver-rs/commit/5b16940e449b3f594f56f5e0a97decad76e0a291))
* **deps-dev:** bump @typescript-eslint/parser from 5.59.11 to 5.60.0 in /client ([4229195](https://github.com/vinayakkulkarni/tileserver-rs/commit/422919504771e7b726b5d06aa9eef0053fafc57e))
* **deps-dev:** bump @typescript-eslint/parser from 5.59.2 to 5.59.5 in /client ([84a0200](https://github.com/vinayakkulkarni/tileserver-rs/commit/84a0200e6ab3bb94d64eb3e3f3c110a96ff35a6d))
* **deps-dev:** bump @typescript-eslint/parser from 5.59.5 to 5.59.6 in /client ([93372df](https://github.com/vinayakkulkarni/tileserver-rs/commit/93372df27ffab593bfd0eabe44ee63fa6b2d66b8))
* **deps-dev:** bump @typescript-eslint/parser from 5.59.6 to 5.59.7 in /client ([9cd6fd4](https://github.com/vinayakkulkarni/tileserver-rs/commit/9cd6fd428244688ff03490a172e46062594758c2))
* **deps-dev:** bump @typescript-eslint/parser from 5.59.7 to 5.59.8 in /client ([5c6a719](https://github.com/vinayakkulkarni/tileserver-rs/commit/5c6a719909008a646fd7d6170ded1079e9cc4abf))
* **deps-dev:** bump @typescript-eslint/parser from 5.59.8 to 5.59.9 in /client ([7e103fe](https://github.com/vinayakkulkarni/tileserver-rs/commit/7e103fe0e5df3c7b498c3fcbfa28ed825d6534fe))
* **deps-dev:** bump @typescript-eslint/parser from 5.59.9 to 5.59.11 in /client ([8c39626](https://github.com/vinayakkulkarni/tileserver-rs/commit/8c39626388d00a7820f8c0bb5608cd2c6fc3e9cf))
* **deps-dev:** bump @typescript-eslint/parser from 5.60.0 to 5.60.1 in /client ([45687b0](https://github.com/vinayakkulkarni/tileserver-rs/commit/45687b0815d52a2a69a6fae56b23bb9f41f6c0d4))
* **deps-dev:** bump @typescript-eslint/parser from 5.60.1 to 5.61.0 in /client ([23dd343](https://github.com/vinayakkulkarni/tileserver-rs/commit/23dd3434bdcd0d6ad451c4f8bcd7433e8b3ee111))
* **deps-dev:** bump @typescript-eslint/parser from 5.61.0 to 5.62.0 in /client ([7fe347a](https://github.com/vinayakkulkarni/tileserver-rs/commit/7fe347afb8661cbfe98c7c01eb9039359abdb124))
* **deps-dev:** bump @typescript-eslint/parser in /client ([3f5ebc4](https://github.com/vinayakkulkarni/tileserver-rs/commit/3f5ebc420516edf38e40f29760c3c473dc72a920))
* **deps-dev:** bump @typescript-eslint/parser in /client ([b176274](https://github.com/vinayakkulkarni/tileserver-rs/commit/b1762745a96bb3657e19785e11c287564da950a8))
* **deps-dev:** bump @typescript-eslint/parser in /client ([0e98aa5](https://github.com/vinayakkulkarni/tileserver-rs/commit/0e98aa5280181911f26388bd2f74c93df07e5105))
* **deps-dev:** bump @typescript-eslint/parser in /client ([cbdf405](https://github.com/vinayakkulkarni/tileserver-rs/commit/cbdf40587edbf9eb1a039e0c3489a7ec6db0a166))
* **deps-dev:** bump @typescript-eslint/parser in /client ([6014154](https://github.com/vinayakkulkarni/tileserver-rs/commit/601415494406f96c19ae64c2c6217ea0fb2bf818))
* **deps-dev:** bump @typescript-eslint/parser in /client ([8ec6528](https://github.com/vinayakkulkarni/tileserver-rs/commit/8ec65282dd265454149d68f0ab6e2a08b581ceb8))
* **deps-dev:** bump @typescript-eslint/parser in /client ([2af4e1a](https://github.com/vinayakkulkarni/tileserver-rs/commit/2af4e1abb66a54f4e8a587a0ceb0f800e1d70ed4))
* **deps-dev:** bump @typescript-eslint/parser in /client ([74d5548](https://github.com/vinayakkulkarni/tileserver-rs/commit/74d554815979eb34ddf729361ad996b2162a9467))
* **deps-dev:** bump @typescript-eslint/parser in /client ([eaadefd](https://github.com/vinayakkulkarni/tileserver-rs/commit/eaadefd73a6015e35501bdfe856a03342f98223b))
* **deps-dev:** bump @typescript-eslint/parser in /client ([00e0b6e](https://github.com/vinayakkulkarni/tileserver-rs/commit/00e0b6eabaa14497442baf5b7de938e7b58fa8d6))
* **deps-dev:** bump @vueuse/core from 10.3.0 to 10.4.0 in /client ([09b1dda](https://github.com/vinayakkulkarni/tileserver-rs/commit/09b1dda1588eef882c6a7ae0f25c373cb907ee79))
* **deps-dev:** bump @vueuse/core from 10.3.0 to 10.4.0 in /client ([9b5745f](https://github.com/vinayakkulkarni/tileserver-rs/commit/9b5745f161887e494673b491a73368f8da0882ca))
* **deps-dev:** bump @vueuse/core from 10.4.1 to 10.5.0 in /client ([4d38673](https://github.com/vinayakkulkarni/tileserver-rs/commit/4d38673263d414f680d12d88cac3d9828e5cf398))
* **deps-dev:** bump @vueuse/core from 10.4.1 to 10.5.0 in /client ([f9a6398](https://github.com/vinayakkulkarni/tileserver-rs/commit/f9a6398a1e8a820eff2f0574e75f128fbcee97d0))
* **deps-dev:** bump @vueuse/core from 10.6.1 to 10.7.2 in /client ([993eac9](https://github.com/vinayakkulkarni/tileserver-rs/commit/993eac9416bef9e58fb446ad353bba45a195d211))
* **deps-dev:** bump @vueuse/nuxt from 10.1.2 to 10.2.0 in /client ([f50ef61](https://github.com/vinayakkulkarni/tileserver-rs/commit/f50ef6138c2fea678dc460e793703b342d8b1983))
* **deps-dev:** bump @vueuse/nuxt from 10.1.2 to 10.2.0 in /client ([723443a](https://github.com/vinayakkulkarni/tileserver-rs/commit/723443aaff4513f720b890806822c9f1476c63c4))
* **deps-dev:** bump @vueuse/nuxt from 10.2.0 to 10.2.1 in /client ([c597d30](https://github.com/vinayakkulkarni/tileserver-rs/commit/c597d30a67630c31d1bd9061faef2d66289194b0))
* **deps-dev:** bump @vueuse/nuxt from 10.2.0 to 10.2.1 in /client ([07d6f07](https://github.com/vinayakkulkarni/tileserver-rs/commit/07d6f0787c7a3ef1511521dd72b2c1daaf59c2a9))
* **deps-dev:** bump @vueuse/nuxt from 10.2.1 to 10.3.0 in /client ([0b0aea2](https://github.com/vinayakkulkarni/tileserver-rs/commit/0b0aea27490325eea624e57baca8492b7c619f15))
* **deps-dev:** bump @vueuse/nuxt from 10.2.1 to 10.3.0 in /client ([de8db30](https://github.com/vinayakkulkarni/tileserver-rs/commit/de8db30173e9c66000eb3312428cba0a8ad46995))
* **deps-dev:** bump @vueuse/nuxt from 10.3.0 to 10.4.1 in /client ([dfeab6c](https://github.com/vinayakkulkarni/tileserver-rs/commit/dfeab6ccc8e6690263a1612a7f192807c961911d))
* **deps-dev:** bump @vueuse/nuxt from 10.3.0 to 10.4.1 in /client ([7cb3900](https://github.com/vinayakkulkarni/tileserver-rs/commit/7cb3900bc74cd54d2339ee348c630d85f87ff392))
* **deps-dev:** bump @vueuse/nuxt from 10.4.1 to 10.5.0 in /client ([272a249](https://github.com/vinayakkulkarni/tileserver-rs/commit/272a249f07ce55b112c2b761f167ab28922421f4))
* **deps-dev:** bump @vueuse/nuxt from 10.4.1 to 10.5.0 in /client ([30d9a22](https://github.com/vinayakkulkarni/tileserver-rs/commit/30d9a22caf2e3bd41ef545b54804d76108256e9d))
* **deps-dev:** bump @vueuse/nuxt from 10.5.0 to 10.6.0 in /client ([9f1a678](https://github.com/vinayakkulkarni/tileserver-rs/commit/9f1a678a243b6ed7ec8dac3f9be42d31b24e39ac))
* **deps-dev:** bump @vueuse/nuxt from 10.5.0 to 10.6.0 in /client ([14a8754](https://github.com/vinayakkulkarni/tileserver-rs/commit/14a87549f7753e645c9360d3d1229cbd495d06fb))
* **deps-dev:** bump @vueuse/nuxt from 10.6.0 to 10.6.1 in /client ([2e5e103](https://github.com/vinayakkulkarni/tileserver-rs/commit/2e5e103d3ba9b253781d51b0923c58378f86c8c3))
* **deps-dev:** bump @vueuse/nuxt from 10.6.0 to 10.6.1 in /client ([24baada](https://github.com/vinayakkulkarni/tileserver-rs/commit/24baada09afa91552016f68a8d5f3157b35a2b54))
* **deps-dev:** bump eslint from 8.40.0 to 8.41.0 in /client ([6f656be](https://github.com/vinayakkulkarni/tileserver-rs/commit/6f656be03e74cc4139a751b8785a00e12acf9563))
* **deps-dev:** bump eslint from 8.40.0 to 8.41.0 in /client ([8343e5b](https://github.com/vinayakkulkarni/tileserver-rs/commit/8343e5b2606eb2a39efe9922823963a60a8c57cc))
* **deps-dev:** bump eslint from 8.41.0 to 8.42.0 in /client ([32901a8](https://github.com/vinayakkulkarni/tileserver-rs/commit/32901a847c69f6bd116195b6b280b39d854c7f27))
* **deps-dev:** bump eslint from 8.41.0 to 8.42.0 in /client ([ecedaf3](https://github.com/vinayakkulkarni/tileserver-rs/commit/ecedaf36c0e7533070c8aec1e7e599848e287f49))
* **deps-dev:** bump eslint from 8.42.0 to 8.43.0 in /client ([9ba7ebb](https://github.com/vinayakkulkarni/tileserver-rs/commit/9ba7ebb1c5e9df1942bf6c35a3f27379269278e9))
* **deps-dev:** bump eslint from 8.42.0 to 8.43.0 in /client ([8cf811f](https://github.com/vinayakkulkarni/tileserver-rs/commit/8cf811f76899dda57de80082eacbfdfff5a464f4))
* **deps-dev:** bump eslint from 8.43.0 to 8.44.0 in /client ([b2c4b4e](https://github.com/vinayakkulkarni/tileserver-rs/commit/b2c4b4e5be8f44093680e2bdd9bf3a5885f84051))
* **deps-dev:** bump eslint from 8.43.0 to 8.44.0 in /client ([cbffe52](https://github.com/vinayakkulkarni/tileserver-rs/commit/cbffe52ba3a45b9ed5f8f2078193960199589e6b))
* **deps-dev:** bump eslint from 8.44.0 to 8.45.0 in /client ([a7b58d1](https://github.com/vinayakkulkarni/tileserver-rs/commit/a7b58d112f87a851095a42906285a837e96f3afe))
* **deps-dev:** bump eslint from 8.44.0 to 8.45.0 in /client ([dca371f](https://github.com/vinayakkulkarni/tileserver-rs/commit/dca371f9ebd7d77b265ed829210a737936ca6a4f))
* **deps-dev:** bump eslint from 8.45.0 to 8.46.0 in /client ([e77ac45](https://github.com/vinayakkulkarni/tileserver-rs/commit/e77ac459d543a6204ba3b829ef499278ce5167bd))
* **deps-dev:** bump eslint from 8.45.0 to 8.46.0 in /client ([5c02709](https://github.com/vinayakkulkarni/tileserver-rs/commit/5c02709be42177326443d4fd0992d0f0245a1a5c))
* **deps-dev:** bump eslint from 8.46.0 to 8.47.0 in /client ([75b2534](https://github.com/vinayakkulkarni/tileserver-rs/commit/75b2534a221d3d1e2cc76ae7dd89ccfb2d4af968))
* **deps-dev:** bump eslint from 8.46.0 to 8.47.0 in /client ([85e2757](https://github.com/vinayakkulkarni/tileserver-rs/commit/85e275746e76c0561d8a915d34dc22ccafaa351f))
* **deps-dev:** bump eslint from 8.47.0 to 8.48.0 in /client ([1d53567](https://github.com/vinayakkulkarni/tileserver-rs/commit/1d53567963b496c5759ce7ae7c18eba0ef3d291c))
* **deps-dev:** bump eslint from 8.47.0 to 8.48.0 in /client ([f0e65e5](https://github.com/vinayakkulkarni/tileserver-rs/commit/f0e65e570b906b02204b1e1c59f52a1219b3fa4a))
* **deps-dev:** bump eslint from 8.48.0 to 8.49.0 in /client ([c1776fa](https://github.com/vinayakkulkarni/tileserver-rs/commit/c1776fa8c29dfa1504487da8ec5fc8feb2e8fee6))
* **deps-dev:** bump eslint from 8.48.0 to 8.49.0 in /client ([0887932](https://github.com/vinayakkulkarni/tileserver-rs/commit/0887932e1ddc23f32fdd49fae2dc8b8fd8482e8d))
* **deps-dev:** bump eslint from 8.49.0 to 8.50.0 in /client ([87ceaa8](https://github.com/vinayakkulkarni/tileserver-rs/commit/87ceaa83c7951b067b5773921f737ffdee1c3b3d))
* **deps-dev:** bump eslint from 8.49.0 to 8.50.0 in /client ([2cf0c60](https://github.com/vinayakkulkarni/tileserver-rs/commit/2cf0c600d71065ae427c0a7f68a89624a4a5a290))
* **deps-dev:** bump eslint from 8.50.0 to 8.51.0 in /client ([65c7ab9](https://github.com/vinayakkulkarni/tileserver-rs/commit/65c7ab9b1f4822d677ff5474dafabc2c3a98f62d))
* **deps-dev:** bump eslint from 8.50.0 to 8.51.0 in /client ([d05726e](https://github.com/vinayakkulkarni/tileserver-rs/commit/d05726e24a5eff2da3ea79dae9eb51e19835896f))
* **deps-dev:** bump eslint from 8.51.0 to 8.52.0 in /client ([b95206b](https://github.com/vinayakkulkarni/tileserver-rs/commit/b95206bb1a96095ad8d9d08ae4a58e8e531fbec7))
* **deps-dev:** bump eslint from 8.51.0 to 8.52.0 in /client ([c635b82](https://github.com/vinayakkulkarni/tileserver-rs/commit/c635b8298abe3ba1ca6f8dccf10bc793d7588c3c))
* **deps-dev:** bump eslint from 8.52.0 to 8.53.0 in /client ([941fd8d](https://github.com/vinayakkulkarni/tileserver-rs/commit/941fd8d8cdf5b5b72026761dee70c35e92ca060b))
* **deps-dev:** bump eslint from 8.52.0 to 8.53.0 in /client ([d85b2e1](https://github.com/vinayakkulkarni/tileserver-rs/commit/d85b2e11525ffb07cf10288648c3d5b5ef5714ca))
* **deps-dev:** bump eslint from 8.53.0 to 8.54.0 in /client ([1d20451](https://github.com/vinayakkulkarni/tileserver-rs/commit/1d20451267f5ea8400a416fbd0ad2a9a9866d5d1))
* **deps-dev:** bump eslint from 8.53.0 to 8.54.0 in /client ([d54eda8](https://github.com/vinayakkulkarni/tileserver-rs/commit/d54eda891993ead21cf09fc266bb73de285c64d3))
* **deps-dev:** bump eslint from 8.54.0 to 8.56.0 in /client ([9557044](https://github.com/vinayakkulkarni/tileserver-rs/commit/9557044780a959790703addef56e9f33836612ac))
* **deps-dev:** bump eslint-config-prettier from 8.8.0 to 8.9.0 in /client ([e0c3acd](https://github.com/vinayakkulkarni/tileserver-rs/commit/e0c3acd36a209c491a727bc77db36939143a9dc4))
* **deps-dev:** bump eslint-config-prettier from 8.9.0 to 8.10.0 in /client ([ca858ef](https://github.com/vinayakkulkarni/tileserver-rs/commit/ca858ef444434235af8824269ac94f243e126260))
* **deps-dev:** bump eslint-config-prettier in /client ([46b5d16](https://github.com/vinayakkulkarni/tileserver-rs/commit/46b5d164a040a729333c5557845c67951680d44c))
* **deps-dev:** bump eslint-config-prettier in /client ([082b7d2](https://github.com/vinayakkulkarni/tileserver-rs/commit/082b7d2955b18b5bf5c49e319be5d578e741da0e))
* **deps-dev:** bump eslint-config-prettier in /client ([5ffca50](https://github.com/vinayakkulkarni/tileserver-rs/commit/5ffca5035cdccc5a48a52fb51122995afdc119cc))
* **deps-dev:** bump eslint-plugin-jsdoc from 44.0.1 to 44.2.3 in /client ([d5aea3d](https://github.com/vinayakkulkarni/tileserver-rs/commit/d5aea3db91a3c6b17490d38a196d86ce182571d8))
* **deps-dev:** bump eslint-plugin-jsdoc from 44.2.3 to 44.2.4 in /client ([6227239](https://github.com/vinayakkulkarni/tileserver-rs/commit/62272390e138f1eeaaf03c120e03743acb08f97e))
* **deps-dev:** bump eslint-plugin-jsdoc from 44.2.4 to 44.2.5 in /client ([4d7f127](https://github.com/vinayakkulkarni/tileserver-rs/commit/4d7f127ea825cff193a1ce971e3954fd48d06db6))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.1.0 to 46.2.4 in /client ([e68e715](https://github.com/vinayakkulkarni/tileserver-rs/commit/e68e715fa0c1ffed8598a75de7eb9b599651ef4c))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.2.4 to 46.2.5 in /client ([ed4393d](https://github.com/vinayakkulkarni/tileserver-rs/commit/ed4393dc30285d25e566a2bd9df637c52f594742))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.2.5 to 46.2.6 in /client ([0c1046d](https://github.com/vinayakkulkarni/tileserver-rs/commit/0c1046d7aecd581d7765aadf7febadaebbcae1e2))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.2.6 to 46.4.0 in /client ([1686542](https://github.com/vinayakkulkarni/tileserver-rs/commit/1686542ed0628fd54983e9356b2ab234445d7d9f))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.4.0 to 46.4.2 in /client ([ce6b118](https://github.com/vinayakkulkarni/tileserver-rs/commit/ce6b11866b8181f0525f9cf2a6a3e0dd81d940eb))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.4.2 to 46.4.3 in /client ([fc354f0](https://github.com/vinayakkulkarni/tileserver-rs/commit/fc354f058d7e4aabd704866912475be221b2ee3b))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.4.3 to 46.4.4 in /client ([be68c21](https://github.com/vinayakkulkarni/tileserver-rs/commit/be68c21d62087a1ebd1579a0a6e6d93478da7d52))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.4.4 to 46.4.5 in /client ([c917b13](https://github.com/vinayakkulkarni/tileserver-rs/commit/c917b13a6d2fe0544d907092c5a7b93748d1afc8))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.4.5 to 46.4.6 in /client ([9cf7109](https://github.com/vinayakkulkarni/tileserver-rs/commit/9cf7109c9e274d42b71b8212fe12b18cb22990d4))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.4.6 to 46.5.0 in /client ([9e4d278](https://github.com/vinayakkulkarni/tileserver-rs/commit/9e4d2780901093c54426d6e78c0f3c29003285af))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.5.0 to 46.5.1 in /client ([63e3020](https://github.com/vinayakkulkarni/tileserver-rs/commit/63e3020a89d67f5fec836621a9368938aa95d5d6))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.5.1 to 46.6.0 in /client ([5a47669](https://github.com/vinayakkulkarni/tileserver-rs/commit/5a47669a0916dad8d28ab54b1bd61e1e4fcb0980))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.6.0 to 46.7.0 in /client ([82632e3](https://github.com/vinayakkulkarni/tileserver-rs/commit/82632e3a1d908a3fa31bd3810311bfb44680acf3))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.7.0 to 46.8.0 in /client ([8f95387](https://github.com/vinayakkulkarni/tileserver-rs/commit/8f953879e4448cbde4ad0458afd337a1e481a88c))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.8.0 to 46.8.1 in /client ([87abf40](https://github.com/vinayakkulkarni/tileserver-rs/commit/87abf40090b786eda97b11136945be5329f00a04))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.8.1 to 46.8.2 in /client ([6569716](https://github.com/vinayakkulkarni/tileserver-rs/commit/6569716760a35c4c9fa167f134f554a9a6dd0d6a))
* **deps-dev:** bump eslint-plugin-jsdoc from 46.8.2 to 46.9.0 in /client ([52891d0](https://github.com/vinayakkulkarni/tileserver-rs/commit/52891d07c27c10fe80c8adbdf7b2990e2066de5b))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([210f148](https://github.com/vinayakkulkarni/tileserver-rs/commit/210f148faeabed74276a63ed08b971d8e78f1adb))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([0c68109](https://github.com/vinayakkulkarni/tileserver-rs/commit/0c6810987d2b71d48d240636d269f3b4d7f06f75))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([47758d4](https://github.com/vinayakkulkarni/tileserver-rs/commit/47758d4ede45067ed2c214d4fe18dfcaed03dcb4))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([a43dda4](https://github.com/vinayakkulkarni/tileserver-rs/commit/a43dda47c61359a78f573e84544720ad167af6c3))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([163d04f](https://github.com/vinayakkulkarni/tileserver-rs/commit/163d04f12b1b0614382e6a34ad3c1ee0fc8db8b3))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([51aebdd](https://github.com/vinayakkulkarni/tileserver-rs/commit/51aebddb160eda45a14eb84c56450befaff1430c))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([f1d08e0](https://github.com/vinayakkulkarni/tileserver-rs/commit/f1d08e038624b531eb8c68a3ceb15319c94b9325))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([2affe28](https://github.com/vinayakkulkarni/tileserver-rs/commit/2affe28a88873b60d84d3a3058f3910e6f745047))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([c992263](https://github.com/vinayakkulkarni/tileserver-rs/commit/c992263f27546db83c2ee2fe511900979a6004a8))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([574c332](https://github.com/vinayakkulkarni/tileserver-rs/commit/574c33299f647bd377fcba469286554a2671fdeb))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([e881ae9](https://github.com/vinayakkulkarni/tileserver-rs/commit/e881ae97c40dc8c777e85ca0ec0093cfc1e36e26))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([b24ada1](https://github.com/vinayakkulkarni/tileserver-rs/commit/b24ada106a7062139136511cdb7ffe099c1cdc98))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([a2da8bc](https://github.com/vinayakkulkarni/tileserver-rs/commit/a2da8bc0a2393a005fed63f034290e1f93510a4b))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([32b7587](https://github.com/vinayakkulkarni/tileserver-rs/commit/32b758759c79c04591682a4ac79ddf89d3635c03))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([704df89](https://github.com/vinayakkulkarni/tileserver-rs/commit/704df89852d2f87faa8f411e0253a03727893ea8))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([35d79e4](https://github.com/vinayakkulkarni/tileserver-rs/commit/35d79e486f48afcc593cff08ec24a60ff985d7d9))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([d4fb402](https://github.com/vinayakkulkarni/tileserver-rs/commit/d4fb40264127b3266c9e3360f2561800cae8e282))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([fb56b40](https://github.com/vinayakkulkarni/tileserver-rs/commit/fb56b40367415d313b524716e75bb37572898279))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([d2bfc80](https://github.com/vinayakkulkarni/tileserver-rs/commit/d2bfc8006fb6af065ec81114d8f44b33846ff4b9))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([65e4165](https://github.com/vinayakkulkarni/tileserver-rs/commit/65e4165fd230ed04078f8dca488aeed0bae03edc))
* **deps-dev:** bump eslint-plugin-jsdoc in /client ([7d0389f](https://github.com/vinayakkulkarni/tileserver-rs/commit/7d0389fe05cb756a93c06f06fdb4b7d1a72f3a5d))
* **deps-dev:** bump eslint-plugin-vue from 9.11.1 to 9.12.0 in /client ([5500d89](https://github.com/vinayakkulkarni/tileserver-rs/commit/5500d8974c172fa9e14c1f2589557001f1fe16de))
* **deps-dev:** bump eslint-plugin-vue from 9.11.1 to 9.12.0 in /client ([ef6dbe5](https://github.com/vinayakkulkarni/tileserver-rs/commit/ef6dbe533980b7a54a78dd91ae00ea10cd51ac12))
* **deps-dev:** bump eslint-plugin-vue from 9.12.0 to 9.13.0 in /client ([43e3263](https://github.com/vinayakkulkarni/tileserver-rs/commit/43e32638617c33d916e09cf123fc0c95dd3497c6))
* **deps-dev:** bump eslint-plugin-vue from 9.12.0 to 9.13.0 in /client ([5054e01](https://github.com/vinayakkulkarni/tileserver-rs/commit/5054e014816a5b83504cc9a0887114c09d5ff64e))
* **deps-dev:** bump eslint-plugin-vue from 9.13.0 to 9.14.0 in /client ([6214d8a](https://github.com/vinayakkulkarni/tileserver-rs/commit/6214d8ae4020991bd46793c542306fd8cd4206a6))
* **deps-dev:** bump eslint-plugin-vue from 9.13.0 to 9.14.0 in /client ([1ce9d16](https://github.com/vinayakkulkarni/tileserver-rs/commit/1ce9d166cdef0016faa83457af24ee03440f49cc))
* **deps-dev:** bump eslint-plugin-vue from 9.14.0 to 9.14.1 in /client ([e342d18](https://github.com/vinayakkulkarni/tileserver-rs/commit/e342d183a84d19c44a532be60d236e6733f0d7b1))
* **deps-dev:** bump eslint-plugin-vue from 9.14.0 to 9.14.1 in /client ([7df6a88](https://github.com/vinayakkulkarni/tileserver-rs/commit/7df6a886f5bcedc8ea83389384ad28c01c72aa25))
* **deps-dev:** bump eslint-plugin-vue from 9.14.1 to 9.15.0 in /client ([ede638c](https://github.com/vinayakkulkarni/tileserver-rs/commit/ede638c0ed41ecf261f697b87ae636e674343892))
* **deps-dev:** bump eslint-plugin-vue from 9.14.1 to 9.15.0 in /client ([7b879f2](https://github.com/vinayakkulkarni/tileserver-rs/commit/7b879f23370dff2903a636bea9596dcdda1ac2d1))
* **deps-dev:** bump eslint-plugin-vue from 9.15.0 to 9.15.1 in /client ([2fcc5e6](https://github.com/vinayakkulkarni/tileserver-rs/commit/2fcc5e604fbe77eb714cfcd3f61d994a7cfd291b))
* **deps-dev:** bump eslint-plugin-vue from 9.15.0 to 9.15.1 in /client ([0f7c49f](https://github.com/vinayakkulkarni/tileserver-rs/commit/0f7c49f184aa02c23dbe5ed22d6181640dfdb0e5))
* **deps-dev:** bump eslint-plugin-vue from 9.15.1 to 9.16.1 in /client ([d26ca48](https://github.com/vinayakkulkarni/tileserver-rs/commit/d26ca484dc32e2a9d759571ef56b982322231c39))
* **deps-dev:** bump eslint-plugin-vue from 9.15.1 to 9.16.1 in /client ([19f3aa4](https://github.com/vinayakkulkarni/tileserver-rs/commit/19f3aa4c622dcc579bfb4fc2bdc3f0ef1a7f8585))
* **deps-dev:** bump eslint-plugin-vue from 9.16.1 to 9.17.0 in /client ([99c9da8](https://github.com/vinayakkulkarni/tileserver-rs/commit/99c9da82a3190eec1fec561d34628f690dfb2801))
* **deps-dev:** bump eslint-plugin-vue from 9.16.1 to 9.17.0 in /client ([a2ddeae](https://github.com/vinayakkulkarni/tileserver-rs/commit/a2ddeae821149a54f6c1e704192debebcbc3c2eb))
* **deps-dev:** bump eslint-plugin-vue from 9.17.0 to 9.18.0 in /client ([8888719](https://github.com/vinayakkulkarni/tileserver-rs/commit/8888719289f1be1456a269e62d733b5a6da802cc))
* **deps-dev:** bump eslint-plugin-vue from 9.17.0 to 9.18.0 in /client ([3cb8497](https://github.com/vinayakkulkarni/tileserver-rs/commit/3cb84976aca7ea7052b3b2cb24ecf6ab6b62fd9c))
* **deps-dev:** bump eslint-plugin-vue from 9.18.0 to 9.18.1 in /client ([039687a](https://github.com/vinayakkulkarni/tileserver-rs/commit/039687af51a6324abf94cd54d7376f52bb5dde9c))
* **deps-dev:** bump eslint-plugin-vue from 9.18.0 to 9.18.1 in /client ([47030ec](https://github.com/vinayakkulkarni/tileserver-rs/commit/47030ec4197194f53f87d4c3536f3f322cb17036))
* **deps-dev:** bump eslint-plugin-vue from 9.18.1 to 9.19.2 in /client ([2334a3d](https://github.com/vinayakkulkarni/tileserver-rs/commit/2334a3dbaa57af2507100048e6d5633b028af2e8))
* **deps-dev:** bump eslint-plugin-vue from 9.18.1 to 9.19.2 in /client ([a11c621](https://github.com/vinayakkulkarni/tileserver-rs/commit/a11c621cc44aeed36cf05b02ff38a0eb9d3bb289))
* **deps-dev:** bump follow-redirects from 1.15.2 to 1.15.4 in /client ([1a52961](https://github.com/vinayakkulkarni/tileserver-rs/commit/1a529614202cc030f88fd688959087dbf84d06be))
* **deps-dev:** bump follow-redirects from 1.15.4 to 1.15.6 in /client ([a7b22e2](https://github.com/vinayakkulkarni/tileserver-rs/commit/a7b22e28f2032bfb83c5c4e3f5582d6b322f32f9))
* **deps-dev:** bump lint-staged from 13.2.2 to 13.2.3 ([ee4f005](https://github.com/vinayakkulkarni/tileserver-rs/commit/ee4f0056de77bf81147dc0ac59d384e92865c772))
* **deps-dev:** bump lint-staged from 13.2.2 to 13.2.3 ([cd39a2f](https://github.com/vinayakkulkarni/tileserver-rs/commit/cd39a2fcfbe3a5dc8d8dd98938a99ce3c48c9e21))
* **deps-dev:** bump lint-staged from 13.2.3 to 14.0.1 ([b29aea7](https://github.com/vinayakkulkarni/tileserver-rs/commit/b29aea7bf2484f6bbb3d1d51f4fd5541e93bed28))
* **deps-dev:** bump lint-staged from 14.0.1 to 15.1.0 ([32416ee](https://github.com/vinayakkulkarni/tileserver-rs/commit/32416ee9769621edf3db97cd6b2c42e13102ba5a))
* **deps-dev:** bump lint-staged from 15.1.0 to 15.2.0 ([3f8a22a](https://github.com/vinayakkulkarni/tileserver-rs/commit/3f8a22ac1838aefa20bdd666bd7e649984e9847d))
* **deps-dev:** bump lint-staged from 15.2.0 to 15.2.5 ([ece119f](https://github.com/vinayakkulkarni/tileserver-rs/commit/ece119f98648ed7ca2edcac1a666d6c25bebb359))
* **deps-dev:** bump nuxt from 3.4.3 to 3.5.0 in /client ([0b77f90](https://github.com/vinayakkulkarni/tileserver-rs/commit/0b77f900463e1e7de665b4a71a853741fa6efdd1))
* **deps-dev:** bump nuxt from 3.4.3 to 3.5.0 in /client ([21ce4eb](https://github.com/vinayakkulkarni/tileserver-rs/commit/21ce4eb5030b6e3c30209305e1dd110c0eebe217))
* **deps-dev:** bump nuxt from 3.5.0 to 3.5.1 in /client ([5eb0346](https://github.com/vinayakkulkarni/tileserver-rs/commit/5eb0346d70ea912bb1f97125b5022c4b9eab5183))
* **deps-dev:** bump nuxt from 3.5.0 to 3.5.1 in /client ([33640e6](https://github.com/vinayakkulkarni/tileserver-rs/commit/33640e65ca07378b8380970abc677067f334cf3f))
* **deps-dev:** bump nuxt from 3.5.1 to 3.5.2 in /client ([3dec7e0](https://github.com/vinayakkulkarni/tileserver-rs/commit/3dec7e0c8a9f920f88fc18358df47fb732de7206))
* **deps-dev:** bump nuxt from 3.5.1 to 3.5.2 in /client ([212cfc4](https://github.com/vinayakkulkarni/tileserver-rs/commit/212cfc4138335479b89938a39cd73183af3b4dc1))
* **deps-dev:** bump nuxt from 3.5.2 to 3.5.3 in /client ([d31b812](https://github.com/vinayakkulkarni/tileserver-rs/commit/d31b8121451641e9e4641d7cf34e7b8f0434e505))
* **deps-dev:** bump nuxt from 3.5.2 to 3.5.3 in /client ([9b5fb98](https://github.com/vinayakkulkarni/tileserver-rs/commit/9b5fb988fc8b2caf085d4da0c9fd7773b859fb7e))
* **deps-dev:** bump nuxt from 3.5.3 to 3.6.1 in /client ([3dd08ee](https://github.com/vinayakkulkarni/tileserver-rs/commit/3dd08eeb29cff13313af6f4af21d95eafec03493))
* **deps-dev:** bump nuxt from 3.5.3 to 3.6.1 in /client ([12f248d](https://github.com/vinayakkulkarni/tileserver-rs/commit/12f248d52f8363bc12a9e327066c681a674409cd))
* **deps-dev:** bump nuxt from 3.6.1 to 3.6.2 in /client ([49ae5f0](https://github.com/vinayakkulkarni/tileserver-rs/commit/49ae5f0dc2f378c4917491b827b96c77b7d8611d))
* **deps-dev:** bump nuxt from 3.6.1 to 3.6.2 in /client ([f447d5c](https://github.com/vinayakkulkarni/tileserver-rs/commit/f447d5c0ee7ae537c3627f29efbfc35dccfd4321))
* **deps-dev:** bump nuxt from 3.6.2 to 3.6.3 in /client ([2de07cc](https://github.com/vinayakkulkarni/tileserver-rs/commit/2de07cc0c22a4900bf6141a7708733b2eef7238c))
* **deps-dev:** bump nuxt from 3.6.2 to 3.6.3 in /client ([9d63643](https://github.com/vinayakkulkarni/tileserver-rs/commit/9d636431aa9f96cdc76d9eaf4104674076c9dd24))
* **deps-dev:** bump nuxt from 3.6.3 to 3.6.5 in /client ([82e8af5](https://github.com/vinayakkulkarni/tileserver-rs/commit/82e8af59f6284ff203edd01dd2667b697e7fea36))
* **deps-dev:** bump nuxt from 3.6.3 to 3.6.5 in /client ([9d0be26](https://github.com/vinayakkulkarni/tileserver-rs/commit/9d0be26e4f44c0de11d084e9c30067a7f767d825))
* **deps-dev:** bump nuxt from 3.6.5 to 3.7.0 in /client ([7735ce6](https://github.com/vinayakkulkarni/tileserver-rs/commit/7735ce61bd71a2c50cc8a004385a3c5d7790a8c9))
* **deps-dev:** bump nuxt from 3.6.5 to 3.7.0 in /client ([17160c6](https://github.com/vinayakkulkarni/tileserver-rs/commit/17160c645a43f0c60b9ded96b3133d0662f2667a))
* **deps-dev:** bump nuxt from 3.7.0 to 3.7.1 in /client ([353d919](https://github.com/vinayakkulkarni/tileserver-rs/commit/353d9194e166a2e8c40e5cf930407150ae830765))
* **deps-dev:** bump nuxt from 3.7.0 to 3.7.1 in /client ([13c9561](https://github.com/vinayakkulkarni/tileserver-rs/commit/13c95611854163ad2af85e9c15a1620c598666e6))
* **deps-dev:** bump nuxt from 3.7.1 to 3.7.2 in /client ([6c0982a](https://github.com/vinayakkulkarni/tileserver-rs/commit/6c0982a9dfc3bf871e88c280eee25315217dd274))
* **deps-dev:** bump nuxt from 3.7.1 to 3.7.2 in /client ([6282967](https://github.com/vinayakkulkarni/tileserver-rs/commit/6282967eba9a1f7eccdb2385ec20fb9ac9552d10))
* **deps-dev:** bump nuxt from 3.7.2 to 3.7.3 in /client ([76854de](https://github.com/vinayakkulkarni/tileserver-rs/commit/76854dee42f4a49dbfd6ae19b490858fd62392ee))
* **deps-dev:** bump nuxt from 3.7.2 to 3.7.3 in /client ([6adb03c](https://github.com/vinayakkulkarni/tileserver-rs/commit/6adb03c414ce80831e9040bf9d18076e3cd60468))
* **deps-dev:** bump nuxt from 3.7.3 to 3.7.4 in /client ([5e5272a](https://github.com/vinayakkulkarni/tileserver-rs/commit/5e5272a85e39e0e0317bbb87202acebe970b1161))
* **deps-dev:** bump nuxt from 3.7.3 to 3.7.4 in /client ([db6b57c](https://github.com/vinayakkulkarni/tileserver-rs/commit/db6b57c5238ad72c953a5e329553522f5c4f597c))
* **deps-dev:** bump nuxt from 3.7.4 to 3.8.0 in /client ([64bde0b](https://github.com/vinayakkulkarni/tileserver-rs/commit/64bde0bbe8efe3b357fde3abc3a9f14faac795f5))
* **deps-dev:** bump nuxt from 3.7.4 to 3.8.0 in /client ([3c62669](https://github.com/vinayakkulkarni/tileserver-rs/commit/3c62669f8c3c5342b555edcb9d5d328fe5bff3df))
* **deps-dev:** bump nuxt from 3.8.0 to 3.8.1 in /client ([02fd68d](https://github.com/vinayakkulkarni/tileserver-rs/commit/02fd68d78e6045a0064d292e9181aa40b9ff7948))
* **deps-dev:** bump nuxt from 3.8.0 to 3.8.1 in /client ([17c851d](https://github.com/vinayakkulkarni/tileserver-rs/commit/17c851d0a7c7efea2f074c9ef1fe4df62b7a2430))
* **deps-dev:** bump nuxt from 3.8.1 to 3.8.2 in /client ([764a4b4](https://github.com/vinayakkulkarni/tileserver-rs/commit/764a4b493fd18bd6a0d46e8d2dd2be2148e279cf))
* **deps-dev:** bump postcss from 8.4.30 to 8.4.31 in /client ([55273cd](https://github.com/vinayakkulkarni/tileserver-rs/commit/55273cd3dc9b11ad96071e175e562889647c6175))
* **deps-dev:** bump postcss from 8.4.30 to 8.4.31 in /client ([99d9544](https://github.com/vinayakkulkarni/tileserver-rs/commit/99d95440e864e6659724bbb94b1e310a4ab43868))
* **deps-dev:** bump sass from 1.62.1 to 1.63.2 in /client ([f98f264](https://github.com/vinayakkulkarni/tileserver-rs/commit/f98f2640ed5956dcfad10b9eae50bc17225e7447))
* **deps-dev:** bump sass from 1.62.1 to 1.63.2 in /client ([7eb2eef](https://github.com/vinayakkulkarni/tileserver-rs/commit/7eb2eefcd24b6e0eb54ab45c4e9f5427ca46a927))
* **deps-dev:** bump sass from 1.63.2 to 1.63.3 in /client ([5c6cf7a](https://github.com/vinayakkulkarni/tileserver-rs/commit/5c6cf7a9ffc0b9d82a303f6a9fdc70d2a4e2937c))
* **deps-dev:** bump sass from 1.63.2 to 1.63.3 in /client ([371c4c1](https://github.com/vinayakkulkarni/tileserver-rs/commit/371c4c13848e7607f97e424b79e62e953ce67aa1))
* **deps-dev:** bump sass from 1.63.3 to 1.63.4 in /client ([d5b2dcd](https://github.com/vinayakkulkarni/tileserver-rs/commit/d5b2dcdc13cb62b6c09be7bc2e04d55cd9c10469))
* **deps-dev:** bump sass from 1.63.3 to 1.63.4 in /client ([2ef9de5](https://github.com/vinayakkulkarni/tileserver-rs/commit/2ef9de518a5ba8e617554917bbc0d4949349c306))
* **deps-dev:** bump sass from 1.63.4 to 1.63.6 in /client ([3e4fe5a](https://github.com/vinayakkulkarni/tileserver-rs/commit/3e4fe5a97c2a8ee322bc7440e65d0d59ffb71734))
* **deps-dev:** bump sass from 1.63.4 to 1.63.6 in /client ([557ffa4](https://github.com/vinayakkulkarni/tileserver-rs/commit/557ffa4ce36cc9c35f239d6adc1cf62747f71dcc))
* **deps-dev:** bump sass from 1.63.6 to 1.64.0 in /client ([c8f0c43](https://github.com/vinayakkulkarni/tileserver-rs/commit/c8f0c439282a6976be21261e20d9ecaac16197cd))
* **deps-dev:** bump sass from 1.63.6 to 1.64.0 in /client ([b819e07](https://github.com/vinayakkulkarni/tileserver-rs/commit/b819e0781b9273713366e2632fe3367d2f7f2072))
* **deps-dev:** bump sass from 1.64.0 to 1.64.1 in /client ([80ec939](https://github.com/vinayakkulkarni/tileserver-rs/commit/80ec939ec3fc47561d72e913951ec93ea654ca99))
* **deps-dev:** bump sass from 1.64.0 to 1.64.1 in /client ([f0c13d5](https://github.com/vinayakkulkarni/tileserver-rs/commit/f0c13d587e6fe667215cfc7f0575c9eaa2581f6b))
* **deps-dev:** bump sass from 1.64.1 to 1.64.2 in /client ([6b5e4c6](https://github.com/vinayakkulkarni/tileserver-rs/commit/6b5e4c6debde3822b9a57c99c4daf52ad827d625))
* **deps-dev:** bump sass from 1.64.1 to 1.64.2 in /client ([22f8a7f](https://github.com/vinayakkulkarni/tileserver-rs/commit/22f8a7f9403b4b9a82a0928ccb2e95f4551bc36d))
* **deps-dev:** bump sass from 1.64.2 to 1.65.1 in /client ([d1e69bb](https://github.com/vinayakkulkarni/tileserver-rs/commit/d1e69bb8372f4165cd79d7a550445a644939755e))
* **deps-dev:** bump sass from 1.64.2 to 1.65.1 in /client ([63c59c5](https://github.com/vinayakkulkarni/tileserver-rs/commit/63c59c5851f621aaad8a72883df000320420e897))
* **deps-dev:** bump sass from 1.65.1 to 1.66.0 in /client ([50b5a83](https://github.com/vinayakkulkarni/tileserver-rs/commit/50b5a833b64426321ba7fcde71b780bcc512f5dc))
* **deps-dev:** bump sass from 1.65.1 to 1.66.0 in /client ([b4ed2e8](https://github.com/vinayakkulkarni/tileserver-rs/commit/b4ed2e89689af8a58cdf65087c022e010b1c27c8))
* **deps-dev:** bump sass from 1.66.0 to 1.66.1 in /client ([bab1df2](https://github.com/vinayakkulkarni/tileserver-rs/commit/bab1df28faff273c5c5c600d2b0c08331ef150bc))
* **deps-dev:** bump sass from 1.66.0 to 1.66.1 in /client ([15a4897](https://github.com/vinayakkulkarni/tileserver-rs/commit/15a48975fae67d7d953d9c7398de212cc8e0f363))
* **deps-dev:** bump sass from 1.66.1 to 1.67.0 in /client ([329dbda](https://github.com/vinayakkulkarni/tileserver-rs/commit/329dbda09fc57efdf7874f9fbc80842eebac9902))
* **deps-dev:** bump sass from 1.66.1 to 1.67.0 in /client ([994dba0](https://github.com/vinayakkulkarni/tileserver-rs/commit/994dba01588182254e5712f222d74df40719d729))
* **deps-dev:** bump sass from 1.67.0 to 1.68.0 in /client ([f4a3b4c](https://github.com/vinayakkulkarni/tileserver-rs/commit/f4a3b4c99c633d7a733443647b8bd5c36606abb7))
* **deps-dev:** bump sass from 1.67.0 to 1.68.0 in /client ([a428bb9](https://github.com/vinayakkulkarni/tileserver-rs/commit/a428bb9c3bd954307b154106b4db29b84ee2fece))
* **deps-dev:** bump sass from 1.68.0 to 1.69.0 in /client ([35b078f](https://github.com/vinayakkulkarni/tileserver-rs/commit/35b078ff9a5deca2d045aa9aa61b49c1d066b696))
* **deps-dev:** bump sass from 1.68.0 to 1.69.0 in /client ([9acae38](https://github.com/vinayakkulkarni/tileserver-rs/commit/9acae38706cbbad3d5f88b034f5ea215b42a39be))
* **deps-dev:** bump sass from 1.69.0 to 1.69.1 in /client ([14a4a4b](https://github.com/vinayakkulkarni/tileserver-rs/commit/14a4a4b2a0028d24da511965b3430adef09ced20))
* **deps-dev:** bump sass from 1.69.0 to 1.69.1 in /client ([3a92ea1](https://github.com/vinayakkulkarni/tileserver-rs/commit/3a92ea1b281eaedb892d7a961b84fa15b3c192f8))
* **deps-dev:** bump sass from 1.69.1 to 1.69.2 in /client ([b28aba9](https://github.com/vinayakkulkarni/tileserver-rs/commit/b28aba9f744c05d8b7f095723db3fbac4d3ce107))
* **deps-dev:** bump sass from 1.69.1 to 1.69.2 in /client ([ab98340](https://github.com/vinayakkulkarni/tileserver-rs/commit/ab983406cf36c573f207eef49ee384d4856f8dea))
* **deps-dev:** bump sass from 1.69.2 to 1.69.3 in /client ([8ad0169](https://github.com/vinayakkulkarni/tileserver-rs/commit/8ad016991bf62aeab6f2e86358f4af892d6e90b4))
* **deps-dev:** bump sass from 1.69.2 to 1.69.3 in /client ([eb0e212](https://github.com/vinayakkulkarni/tileserver-rs/commit/eb0e2128f16af780442c2abded6a96eb10d98352))
* **deps-dev:** bump sass from 1.69.3 to 1.69.4 in /client ([fb5eee5](https://github.com/vinayakkulkarni/tileserver-rs/commit/fb5eee55c405a49926ff8fde6a714e313ca86a00))
* **deps-dev:** bump sass from 1.69.3 to 1.69.4 in /client ([5183351](https://github.com/vinayakkulkarni/tileserver-rs/commit/5183351b71658cb55da1a377c0b953d642268a0b))
* **deps-dev:** bump sass from 1.69.4 to 1.69.5 in /client ([4818e03](https://github.com/vinayakkulkarni/tileserver-rs/commit/4818e03bcfdf00435cb157bf5c23e625e2600141))
* **deps-dev:** bump sass from 1.69.4 to 1.69.5 in /client ([82f0b74](https://github.com/vinayakkulkarni/tileserver-rs/commit/82f0b745312c8d7da786a106a8b2e26f8310e597))
* **deps-dev:** bump sass from 1.69.5 to 1.77.4 in /client ([5b89c67](https://github.com/vinayakkulkarni/tileserver-rs/commit/5b89c6713a420ddf429f17959a9e9e4d88c5bdbe))
* **deps-dev:** bump stylelint from 15.10.0 to 15.10.1 in /client ([aa90504](https://github.com/vinayakkulkarni/tileserver-rs/commit/aa905041180354580ada0e4d2670e4619b959a3d))
* **deps-dev:** bump stylelint from 15.10.0 to 15.10.1 in /client ([6169d16](https://github.com/vinayakkulkarni/tileserver-rs/commit/6169d16f69bfb8fb097e2c8741cfb5d29dd5f309))
* **deps-dev:** bump stylelint from 15.10.1 to 15.10.2 in /client ([8b1b1ac](https://github.com/vinayakkulkarni/tileserver-rs/commit/8b1b1acd674fec9f267988a4891298dc43053af1))
* **deps-dev:** bump stylelint from 15.10.1 to 15.10.2 in /client ([8809154](https://github.com/vinayakkulkarni/tileserver-rs/commit/8809154250e8d47772bbfd19d1118a5997a1a981))
* **deps-dev:** bump stylelint from 15.10.2 to 15.10.3 in /client ([73eba46](https://github.com/vinayakkulkarni/tileserver-rs/commit/73eba462b814e0b4f78433f28a6b27ab1b897792))
* **deps-dev:** bump stylelint from 15.10.2 to 15.10.3 in /client ([4502e25](https://github.com/vinayakkulkarni/tileserver-rs/commit/4502e25d3e830e0cf6a8fe8adb871171e3a4f950))
* **deps-dev:** bump stylelint from 15.10.3 to 15.11.0 in /client ([771446b](https://github.com/vinayakkulkarni/tileserver-rs/commit/771446bfb633d60079cca895ede2bc97679b0981))
* **deps-dev:** bump stylelint from 15.10.3 to 15.11.0 in /client ([4703a02](https://github.com/vinayakkulkarni/tileserver-rs/commit/4703a028905b14b791b4724fa0e836f1ce6f16b2))
* **deps-dev:** bump stylelint from 15.11.0 to 16.2.0 in /client ([0457e60](https://github.com/vinayakkulkarni/tileserver-rs/commit/0457e607876e2ac55c7199a356c4c14473ef98aa))
* **deps-dev:** bump stylelint from 15.6.1 to 15.6.2 in /client ([f3dcfdc](https://github.com/vinayakkulkarni/tileserver-rs/commit/f3dcfdc28e208eb967769abbeda070db60fc5b94))
* **deps-dev:** bump stylelint from 15.6.1 to 15.6.2 in /client ([18679cf](https://github.com/vinayakkulkarni/tileserver-rs/commit/18679cf78970ebc4d106176fa4cf94d156e54761))
* **deps-dev:** bump stylelint from 15.6.2 to 15.7.0 in /client ([34e2f88](https://github.com/vinayakkulkarni/tileserver-rs/commit/34e2f886bdb423910ec45018935ca497caaef180))
* **deps-dev:** bump stylelint from 15.6.2 to 15.7.0 in /client ([a17b965](https://github.com/vinayakkulkarni/tileserver-rs/commit/a17b965aee83e5d591e3ed1ec66572bb13a0d825))
* **deps-dev:** bump stylelint from 15.7.0 to 15.8.0 in /client ([c74016c](https://github.com/vinayakkulkarni/tileserver-rs/commit/c74016c0137ac0c3eec4e6ecc2a698b94d78727c))
* **deps-dev:** bump stylelint from 15.7.0 to 15.8.0 in /client ([5f96be9](https://github.com/vinayakkulkarni/tileserver-rs/commit/5f96be9011bd352a5cf1ad0ca439c0275b7e6b34))
* **deps-dev:** bump stylelint from 15.8.0 to 15.9.0 in /client ([7c17786](https://github.com/vinayakkulkarni/tileserver-rs/commit/7c17786a451af5dba0ccc9d73edf80b67ee7fbec))
* **deps-dev:** bump stylelint from 15.8.0 to 15.9.0 in /client ([701e497](https://github.com/vinayakkulkarni/tileserver-rs/commit/701e497376cf2abbaad37ec0800ac81ec33b9964))
* **deps-dev:** bump stylelint from 15.9.0 to 15.10.0 in /client ([5603e9d](https://github.com/vinayakkulkarni/tileserver-rs/commit/5603e9de91f2a346a478b10a33e7d4c3b14abfc5))
* **deps-dev:** bump stylelint from 15.9.0 to 15.10.0 in /client ([982fd81](https://github.com/vinayakkulkarni/tileserver-rs/commit/982fd81b40143c32f6ce8e85a0837c3147d38fcb))
* **deps-dev:** bump stylelint-config-recommended-vue from 1.4.0 to 1.5.0 in /client ([aff317e](https://github.com/vinayakkulkarni/tileserver-rs/commit/aff317e2db3809e31f0d04efb49ea76c9deabde0))
* **deps-dev:** bump stylelint-config-recommended-vue in /client ([06417c2](https://github.com/vinayakkulkarni/tileserver-rs/commit/06417c23376fab5dde0ffacd15c9f1d611401639))
* **deps-dev:** bump typescript from 5.0.4 to 5.1.3 in /client ([ae89706](https://github.com/vinayakkulkarni/tileserver-rs/commit/ae89706fefe74f4ea9a6e9adf8f8770524c8a309))
* **deps-dev:** bump typescript from 5.0.4 to 5.1.3 in /client ([9288ded](https://github.com/vinayakkulkarni/tileserver-rs/commit/9288dedce3e8ed53a434442dd900974dd4c7f9da))
* **deps-dev:** bump typescript from 5.1.3 to 5.1.5 in /client ([bc65643](https://github.com/vinayakkulkarni/tileserver-rs/commit/bc65643f95f299f8b962d7a4f9ab945e440875fa))
* **deps-dev:** bump typescript from 5.1.3 to 5.1.5 in /client ([9b76750](https://github.com/vinayakkulkarni/tileserver-rs/commit/9b7675068d5d0a0119a67f2816cc18f1359702a0))
* **deps-dev:** bump typescript from 5.1.5 to 5.1.6 in /client ([0604bbc](https://github.com/vinayakkulkarni/tileserver-rs/commit/0604bbc9bb7b692f8103ec12fbaee52ac5a1bd2d))
* **deps-dev:** bump typescript from 5.1.5 to 5.1.6 in /client ([b49a98a](https://github.com/vinayakkulkarni/tileserver-rs/commit/b49a98a0e34531d33e2b9435709bb4ec7657a329))
* **deps-dev:** bump typescript from 5.1.6 to 5.2.2 in /client ([58ab284](https://github.com/vinayakkulkarni/tileserver-rs/commit/58ab284f9b23db8ab195e6f53dbf98a917c69959))
* **deps-dev:** bump typescript from 5.1.6 to 5.2.2 in /client ([90e1df4](https://github.com/vinayakkulkarni/tileserver-rs/commit/90e1df47208ca53a0c00c6bf32082970e415e881))
* **deps-dev:** bump typescript from 5.2.2 to 5.3.2 in /client ([d62c9ab](https://github.com/vinayakkulkarni/tileserver-rs/commit/d62c9ab63ef0c515fc6e40e06ac34880552852b7))
* **deps-dev:** bump typescript from 5.2.2 to 5.3.2 in /client ([a78fc14](https://github.com/vinayakkulkarni/tileserver-rs/commit/a78fc147899f5e5b89822f5c142dc74bf67b938b))
* **deps-dev:** bump undici from 5.24.0 to 5.26.3 in /client ([f2b5571](https://github.com/vinayakkulkarni/tileserver-rs/commit/f2b5571bfe0d4e7aac7f9b6289ef512f5f1d68cb))
* **deps-dev:** bump undici from 5.24.0 to 5.26.3 in /client ([d22598b](https://github.com/vinayakkulkarni/tileserver-rs/commit/d22598b88a5794c2aa527c96513d3057dbf676bb))
* **deps-dev:** bump undici from 5.28.2 to 5.28.3 in /client ([d3dea80](https://github.com/vinayakkulkarni/tileserver-rs/commit/d3dea808012e7bd2d1fa07684a27af7f7f6cc357))
* **deps-dev:** bump vite from 4.5.0 to 4.5.2 in /client ([69fc1ff](https://github.com/vinayakkulkarni/tileserver-rs/commit/69fc1ff1ef75b09daaa822176e506fde76f32d5a))
* **docs:** bump dependencies ([1fe638a](https://github.com/vinayakkulkarni/tileserver-rs/commit/1fe638a48d3edf84ac53d6e7a471f19f194e3743))
* minor clean up ✨ ([bb04c96](https://github.com/vinayakkulkarni/tileserver-rs/commit/bb04c9645670deee190d098035fa50ff340221de))
* simplify Docker Compose setup ([619d05d](https://github.com/vinayakkulkarni/tileserver-rs/commit/619d05d3bbe95351350c8fb6d46e9ef7353a9f86))


### Code Refactoring

* docs ([cbb7fba](https://github.com/vinayakkulkarni/tileserver-rs/commit/cbb7fba9454520320136198529859aedc60a0b86))
* init 6 ✨ ([6e76b0d](https://github.com/vinayakkulkarni/tileserver-rs/commit/6e76b0db025779efc84f25a360d6d0d70ee37531))
* move fonts in `data` directory ([42eb4d5](https://github.com/vinayakkulkarni/tileserver-rs/commit/42eb4d5022bdb2d4322ef0305c243cac50625505))
