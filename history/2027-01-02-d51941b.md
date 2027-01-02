# Kyanite Browser: performance and errors

A load is complete at the last network or script activity before 4 s of quiet. Times are the median of the runs. Public sites change and CI machines vary, so compare trends and large gaps, not small differences.

Chromium and Firefox run on the Linux runner of the same architecture; for Windows and Android they are a reference from another machine, not a like for like comparison.
## Since the previous report

0 new errors, 0 gone.

| platform | site | before | now | change over 10% |
|---|---|---|---|---|
| android | example | 429 ms | 378 ms | -12% |
| android | github | 4,162 ms | 3,017 ms | -28% |
| android | duckduckgo | 1,473 ms | 1,196 ms | -19% |
| android | kyanitechat | 1,534 ms | 2,345 ms | +53% |
| android | w3schools-video | 4,940 ms | 3,249 ms | -34% |
| android | css-plain | 199 ms | 146 ms | -27% |
| android | css-box-shadow | 238 ms | 161 ms | -32% |
| android | css-border-radius | 285 ms | 149 ms | -48% |
| android | css-gradient | 177 ms | 138 ms | -22% |
| android | css-opacity | 196 ms | 162 ms | -18% |
| android | css-transform | 193 ms | 168 ms | -13% |
| android | css-filter-blur | 184 ms | 143 ms | -22% |
| android | css-position-sticky | 204 ms | 227 ms | +11% |
| android | layout-block | 186 ms | 156 ms | -16% |
| android | layout-inline-block | 208 ms | 182 ms | -13% |
| android | layout-flex | 217 ms | 183 ms | -16% |
| android | layout-grid | 224 ms | 162 ms | -28% |
| android | layout-table | 271 ms | 169 ms | -38% |
| android | js-loop | 371 ms | 291 ms | -22% |
| android | js-strings | 208 ms | 156 ms | -25% |
| android | js-regex | 249 ms | 182 ms | -27% |
| android | js-json | 242 ms | 189 ms | -22% |
| android | dom-create | 606 ms | 235 ms | -61% |
| android | dom-query | 310 ms | 213 ms | -31% |
| android | dom-style-reflow | 231 ms | 172 ms | -26% |
| linux-arm64 | example | 88 ms | 58 ms | -35% |
| linux-arm64 | github | 3,636 ms | 1,836 ms | -49% |
| linux-arm64 | google | 1,336 ms | 1,079 ms | -19% |
| linux-arm64 | kyanitechat | 1,553 ms | 236 ms | -85% |
| linux-arm64 | w3schools-video | 4,969 ms | 4,303 ms | -13% |
| linux-arm64 | youtube | 11,336 ms | 6,761 ms | -40% |
| linux-arm64 | dom-create | 596 ms | 126 ms | -79% |
| linux-arm64 | dom-query | 172 ms | 136 ms | -21% |
| linux | example | 66 ms | 113 ms | +72% |
| linux | github | 3,114 ms | 2,068 ms | -34% |
| linux | duckduckgo | 1,123 ms | 991 ms | -12% |
| linux | google | 1,422 ms | 1,030 ms | -28% |
| linux | kyanitechat | 299 ms | 428 ms | +43% |
| linux | w3schools-video | 5,501 ms | 4,695 ms | -15% |
| linux | youtube | 9,817 ms | 6,056 ms | -38% |
| linux | css-plain | 47 ms | 38 ms | -21% |
| linux | css-box-shadow | 49 ms | 39 ms | -20% |
| linux | css-border-radius | 48 ms | 38 ms | -20% |
| linux | css-gradient | 48 ms | 38 ms | -20% |
| linux | css-opacity | 48 ms | 38 ms | -20% |
| linux | css-transform | 49 ms | 39 ms | -21% |
| linux | css-filter-blur | 49 ms | 38 ms | -23% |
| linux | css-text-shadow | 49 ms | 38 ms | -23% |
| linux | css-position-sticky | 48 ms | 38 ms | -21% |
| linux | layout-block | 48 ms | 38 ms | -22% |
| linux | layout-inline-block | 48 ms | 38 ms | -22% |
| linux | layout-flex | 54 ms | 42 ms | -21% |
| linux | layout-grid | 60 ms | 47 ms | -22% |
| linux | layout-table | 66 ms | 51 ms | -23% |
| linux | css-selectors | 71 ms | 59 ms | -17% |
| linux | js-loop | 393 ms | 305 ms | -23% |
| linux | js-calls | 49 ms | 38 ms | -22% |
| linux | js-array-sort | 123 ms | 91 ms | -26% |
| linux | js-strings | 78 ms | 60 ms | -23% |
| linux | js-regex | 157 ms | 119 ms | -24% |
| linux | js-json | 142 ms | 110 ms | -23% |
| linux | dom-create | 534 ms | 112 ms | -79% |
| linux | dom-query | 199 ms | 122 ms | -39% |
| linux | dom-style-reflow | 84 ms | 60 ms | -29% |
| windows | example | 150 ms | 114 ms | -24% |
| windows | github | 4,460 ms | 2,500 ms | -44% |
| windows | duckduckgo | 1,454 ms | 944 ms | -35% |
| windows | google | 1,198 ms | 1,460 ms | +22% |
| windows | w3schools-video | 5,406 ms | 4,265 ms | -21% |
| windows | css-plain | 51 ms | 147 ms | +189% |
| windows | css-gradient | 50 ms | 44 ms | -11% |
| windows | css-opacity | 52 ms | 44 ms | -15% |
| windows | css-transform | 48 ms | 42 ms | -12% |
| windows | css-position-sticky | 50 ms | 44 ms | -12% |
| windows | layout-block | 50 ms | 44 ms | -11% |
| windows | layout-flex | 58 ms | 50 ms | -14% |
| windows | layout-grid | 66 ms | 58 ms | -12% |
| windows | js-loop | 577 ms | 464 ms | -20% |
| windows | js-calls | 55 ms | 47 ms | -15% |
| windows | js-array-sort | 179 ms | 150 ms | -17% |
| windows | js-strings | 92 ms | 78 ms | -15% |
| windows | js-regex | 192 ms | 159 ms | -17% |
| windows | js-json | 163 ms | 145 ms | -11% |
| windows | dom-create | 595 ms | 184 ms | -69% |
| windows | dom-query | 236 ms | 176 ms | -25% |
| windows | dom-style-reflow | 96 ms | 79 ms | -18% |


## android

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 344 ms | 378 ms | 91 ms | 90 ms | 315% slower than Chromium | 322% slower than Firefox | ok |
| github | 869 ms | 3,017 ms | 858 ms | 1,174 ms | 252% slower than Chromium | 157% slower than Firefox | ok |
| duckduckgo | 669 ms | 1,196 ms | 496 ms | 632 ms | 141% slower than Chromium | 89% slower than Firefox | ok |
| google | 657 ms | 730 ms | 1,332 ms | 1,388 ms | 82% faster than Chromium | 90% faster than Firefox | ok |
| stringmanolo | 789 ms | 4,654 ms | 3,435 ms | 3,464 ms | 35% slower than Chromium | 34% slower than Firefox | ok |
| kyanitechat | 739 ms | 2,345 ms | 224 ms | 235 ms | 948% slower than Chromium | 896% slower than Firefox | ok |
| w3schools-video | 881 ms | 3,249 ms | 44,628 ms | 45,105 ms | not comparable | not comparable | ok |
| youtube | 2,646 ms | 5,672 ms | 2,436 ms | 4,333 ms | 133% slower than Chromium | 31% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| css-position-sticky | 227 ms | 26 ms | 39 ms | 786% slower than Chromium | 478% slower than Firefox |
| layout-flex | 183 ms | 23 ms | 37 ms | 712% slower than Chromium | 400% slower than Firefox |
| layout-inline-block | 182 ms | 23 ms | 34 ms | 694% slower than Chromium | 432% slower than Firefox |
| css-text-shadow | 178 ms | 23 ms | 39 ms | 663% slower than Chromium | 360% slower than Firefox |
| layout-block | 156 ms | 21 ms | 38 ms | 645% slower than Chromium | 309% slower than Firefox |
| layout-grid | 162 ms | 25 ms | 36 ms | 551% slower than Chromium | 346% slower than Firefox |
| layout-table | 169 ms | 26 ms | 40 ms | 542% slower than Chromium | 319% slower than Firefox |
| css-transform | 168 ms | 26 ms | 38 ms | 534% slower than Chromium | 342% slower than Firefox |
| css-gradient | 138 ms | 22 ms | 37 ms | 531% slower than Chromium | 273% slower than Firefox |
| css-opacity | 162 ms | 26 ms | 36 ms | 525% slower than Chromium | 356% slower than Firefox |
| css-border-radius | 149 ms | 24 ms | 35 ms | 510% slower than Chromium | 325% slower than Firefox |
| css-box-shadow | 161 ms | 27 ms | 38 ms | 486% slower than Chromium | 323% slower than Firefox |
| css-filter-blur | 143 ms | 25 ms | 42 ms | 483% slower than Chromium | 238% slower than Firefox |
| css-plain | 146 ms | 26 ms | 37 ms | 467% slower than Chromium | 295% slower than Firefox |
| css-selectors | 208 ms | 37 ms | 40 ms | 462% slower than Chromium | 427% slower than Firefox |
| dom-create | 27 ms | 6 ms | 6 ms | 366% slower than Chromium | 350% slower than Firefox |
| js-regex | 46 ms | 10 ms | 11 ms | 355% slower than Chromium | 318% slower than Firefox |
| dom-query | 54 ms | 15 ms | 12 ms | 270% slower than Chromium | 350% slower than Firefox |
| js-calls | 4 ms | 1 ms | 3 ms | 186% slower than Chromium | 33% slower than Firefox |
| js-json | 35 ms | 13 ms | 17 ms | 178% slower than Chromium | 106% slower than Firefox |
| js-loop | 138 ms | 65 ms | 38 ms | 113% slower than Chromium | 263% slower than Firefox |
| js-array-sort | 35 ms | 21 ms | 9 ms | 67% slower than Chromium | 289% slower than Firefox |
| js-strings | 20 ms | 17 ms | 15 ms | 20% slower than Chromium | 33% slower than Firefox |
| dom-style-reflow | 21 ms | 25 ms | 10 ms | 18% faster than Chromium | 110% slower than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| net.headers | 68,743 ms |
| frame | 20,367 ms |
| js.turn | 12,980 ms |
| net.body | 8,524 ms |
| js.script | 5,461 ms |
| layout | 400 ms |
| style | 323 ms |
| text | 291 ms |
| parse | 189 ms |
| construct | 74 ms |
| media.decode.video | 48 ms |
| media.decode.audio | 1 ms |

<details><summary>example: 378 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 170 ms, summed 170 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| frame | 315 ms | 4 |
| net.headers | 170 ms | 2 |
| text | 12 ms | 8 |
| parse | 4 ms | 1 |
| style | 1 ms | 10 |
| js.turn | 1 ms | 10 |
| layout | 1 ms | 10 |
| js.script | 0 ms | 1 |
| construct | 0 ms | 10 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| frame | 167 ms | 177 ms |  |
| net.headers | 149 ms | 1 ms | https://example.com/ |
| frame | 75 ms | 432 ms |  |
| frame | 54 ms | 378 ms |  |
| net.headers | 21 ms | 177 ms | https://example.com/s.js |
| frame | 18 ms | 508 ms |  |
| text | 11 ms | 378 ms |  |
| parse | 4 ms | 172 ms | https://example.com/ |
| text | 0 ms | 0 ms |  |
| js.turn | 0 ms | 377 ms | https://example.com/ |
| js.script | 0 ms | 377 ms | https://example.com/s.js |
| style | 0 ms | -1 ms |  |
| text | 0 ms | 177 ms |  |
| style | 0 ms | 177 ms |  |
| style | 0 ms | 378 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 8 | 0 ms |
| __query | 9 | 0 ms |
| __root | 10 | 0 ms |
| __insert | 9 | 0 ms |
| __tag | 36 | 0 ms |
| __create | 2 | 0 ms |
| __connected | 9 | 0 ms |
| __setAttr | 1 | 0 ms |
| __kind | 15 | 0 ms |
| __document | 1 | 0 ms |
| __children | 5 | 0 ms |
| __queryOne | 1 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 3,017 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 1,879 ms, summed 8,485 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 7,538 ms | 108 |
| js.turn | 1,364 ms | 129 |
| frame | 1,076 ms | 40 |
| net.body | 947 ms | 108 |
| js.script | 774 ms | 6 |
| style | 77 ms | 78 |
| layout | 33 ms | 78 |
| parse | 11 ms | 1 |
| text | 8 ms | 47 |
| construct | 7 ms | 78 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 825 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| js.turn | 536 ms | 1,375 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 536 ms | 1,375 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 306 ms | 1,973 ms | timer |
| js.turn | 228 ms | 1,137 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 228 ms | 1,137 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| net.headers | 203 ms | 833 ms | https://github.githubassets.com/assets/38963.3fa46f47cc7b4aee.module.css |
| net.headers | 200 ms | 833 ms | https://github.githubassets.com/assets/dark_high_contrast-a35cd2e5c78dec3e.css |
| net.headers | 199 ms | 833 ms | https://github.githubassets.com/assets/app-runtime.ed000b05f7a16311.module.css |
| net.headers | 199 ms | 833 ms | https://github.githubassets.com/assets/code-view.bba9de0cc81e71ba.module.css |
| net.headers | 198 ms | 837 ms | https://github.githubassets.com/assets/81758.7390f6bcb74958e3.module.css |
| net.headers | 196 ms | 840 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| net.headers | 196 ms | 840 ms | https://github.githubassets.com/assets/high-contrast-cookie-9da5ef4cac650208.js |
| net.headers | 193 ms | 840 ms | https://github.githubassets.com/assets/codespaces-911eaded7305eb12.js |
| net.headers | 191 ms | 840 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 668 | 28 ms |
| __matches | 8619 | 10 ms |
| __parent | 26918 | 9 ms |
| __rect | 71 | 6 ms |
| __getAttr | 5641 | 4 ms |
| __queryOne | 274 | 4 ms |
| __tag | 5983 | 3 ms |
| __root | 5154 | 2 ms |
| __computed | 6 | 2 ms |
| __setAttr | 553 | 2 ms |
| __url | 256 | 1 ms |
| __namespace | 1503 | 1 ms |
| __cookieSet | 3 | 1 ms |
| __sibling | 1252 | 1 ms |
| __kind | 2246 | 1 ms |
| __child | 1166 | 1 ms |
| __getText | 353 | 1 ms |
| __insert | 202 | 1 ms |
| __create | 199 | 0 ms |
| __setText | 75 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 1,196 ms</summary>

68 requests, 3,415 KiB decoded, up to 23 at once; network busy 794 ms, summed 2,580 ms; protocols {'HTTP/2.0': 68}.

| step | total | times |
|---|---|---|
| net.headers | 2,386 ms | 68 |
| frame | 1,041 ms | 33 |
| js.turn | 550 ms | 138 |
| net.body | 195 ms | 68 |
| js.script | 70 ms | 32 |
| style | 15 ms | 82 |
| parse | 9 ms | 1 |
| layout | 6 ms | 82 |
| text | 3 ms | 56 |
| construct | 2 ms | 81 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 624 ms | 1 ms | https://duckduckgo.com/ |
| js.turn | 200 ms | 1,000 ms | timer |
| js.turn | 105 ms | 859 ms | timer |
| net.headers | 72 ms | 640 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/42h0ija1y7jtr.js |
| net.headers | 72 ms | 640 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/02_-1msjsdo9z.js |
| net.headers | 72 ms | 640 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/3yonsp2t5ktex.js |
| js.turn | 72 ms | 1,875 ms | timer |
| net.headers | 72 ms | 641 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/turbopack-296gdn0ck-4uf.js |
| net.headers | 72 ms | 641 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/3-ritli7rlsbp.js |
| net.headers | 72 ms | 641 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/2-i8to-o60gg6.js |
| net.headers | 72 ms | 641 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/O9ecqsH9VqjIIio6U6aIa/_ssgManifest.js |
| net.headers | 71 ms | 641 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/O9ecqsH9VqjIIio6U6aIa/_buildManifest.js |
| net.headers | 68 ms | 640 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/0l09rvjjdgm07.js |
| net.headers | 68 ms | 640 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/28h2dpajtk4rx.js |
| net.headers | 68 ms | 640 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/0lh15yqpou_nm.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 9 | 69 ms |
| __query | 211 | 8 ms |
| __computed | 39 | 8 ms |
| __setAttr | 4616 | 7 ms |
| __tag | 7926 | 4 ms |
| __parent | 9032 | 3 ms |
| __getAttr | 4505 | 3 ms |
| __insert | 1866 | 2 ms |
| __create | 1832 | 2 ms |
| __root | 6002 | 2 ms |
| __url | 701 | 2 ms |
| __queryOne | 201 | 1 ms |
| __matches | 185 | 1 ms |
| __kind | 2480 | 1 ms |
| __namespace | 1251 | 1 ms |
| __connected | 1948 | 1 ms |
| __outer | 318 | 0 ms |
| __viewport | 116 | 0 ms |
| __text | 205 | 0 ms |
| __child | 308 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 730 ms</summary>

4 requests, 522 KiB decoded, up to 3 at once; network busy 712 ms, summed 753 ms; protocols {'HTTP/2.0': 4}.

| step | total | times |
|---|---|---|
| frame | 4,198 ms | 194 |
| net.headers | 713 ms | 4 |
| js.turn | 165 ms | 979 |
| net.body | 41 ms | 4 |
| layout | 8 ms | 391 |
| style | 7 ms | 391 |
| parse | 4 ms | 1 |
| construct | 2 ms | 391 |
| text | 1 ms | 201 |
| js.script | 1 ms | 3 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 608 ms | 14 ms | https://www.google.com/ |
| js.turn | 111 ms | 658 ms | timer |
| frame | 43 ms | 123 ms |  |
| frame | 41 ms | 81 ms |  |
| net.body | 38 ms | 692 ms | https://www.google.com/xjs/_/js/k=xjs.mhp.en.x-7XP4w__2E.es5.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| frame | 36 ms | 3,548 ms |  |
| frame | 36 ms | 2,488 ms |  |
| net.headers | 36 ms | 628 ms | https://www.google.com/images/branding/searchlogo/1x/googlelogo_tablet_tier1_hp_color_183x64dp.png |
| frame | 35 ms | 1,406 ms |  |
| frame | 35 ms | 2,328 ms |  |
| net.headers | 35 ms | 628 ms | https://www.google.com/xjs/_/ss/k=xjs.mhp.c_7UhkrkQeQ.L.F4.O/am=IAAAAAAAAAAAAgAAAAAAIAAAAAAAAAAAAAYAAAAAAAAAAA |
| frame | 35 ms | 4,171 ms |  |
| frame | 34 ms | 2,253 ms |  |
| frame | 34 ms | 2,438 ms |  |
| net.headers | 34 ms | 658 ms | https://www.google.com/xjs/_/js/k=xjs.mhp.en.x-7XP4w__2E.es5.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 123 ms |
| __query | 4285 | 23 ms |
| __matches | 4278 | 16 ms |
| __root | 4298 | 10 ms |
| __value | 858 | 4 ms |
| __computed | 1 | 0 ms |
| __insert | 11 | 0 ms |
| __rect | 1 | 0 ms |
| __url | 21 | 0 ms |
| __tag | 77 | 0 ms |
| __getAttr | 73 | 0 ms |
| __queryOne | 12 | 0 ms |
| __setAttr | 24 | 0 ms |
| __create | 13 | 0 ms |
| __kind | 41 | 0 ms |
| __storeSet | 7 | 0 ms |
| __parent | 18 | 0 ms |
| __connected | 13 | 0 ms |
| __storeRemove | 4 | 0 ms |
| __document | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 4,654 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 1,647 ms, summed 1,898 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| net.headers | 1,802 ms | 6 |
| js.turn | 762 ms | 31 |
| frame | 349 ms | 15 |
| net.body | 96 ms | 6 |
| js.script | 27 ms | 2 |
| parse | 3 ms | 1 |
| style | 2 ms | 27 |
| layout | 1 ms | 27 |
| text | 1 ms | 19 |
| construct | 0 ms | 26 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 764 ms | 7 ms | https://stringmanolo.qzz.io/ |
| js.turn | 712 ms | 3,984 ms | timer |
| net.headers | 595 ms | 3,984 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 150 ms | 775 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 112 ms | 774 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| net.headers | 100 ms | 886 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 82 ms | 886 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| net.body | 75 ms | 4,579 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| frame | 47 ms | 86 ms |  |
| frame | 44 ms | 133 ms |  |
| frame | 30 ms | 1,002 ms |  |
| js.turn | 27 ms | 954 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 27 ms | 954 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| frame | 26 ms | 4,724 ms |  |
| frame | 24 ms | 1,056 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 653 ms |
| __cookieSet | 5 | 2 ms |
| __setAttr | 258 | 1 ms |
| __getAttr | 529 | 0 ms |
| __setText | 55 | 0 ms |
| __query | 40 | 0 ms |
| __tag | 400 | 0 ms |
| __matches | 50 | 0 ms |
| __url | 84 | 0 ms |
| __insert | 97 | 0 ms |
| __root | 363 | 0 ms |
| __create | 96 | 0 ms |
| __queryOne | 23 | 0 ms |
| __parent | 261 | 0 ms |
| __kind | 173 | 0 ms |
| __children | 110 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __connected | 103 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 2,345 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 2,245 ms, summed 2,476 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 4,720 ms | 500 |
| net.headers | 2,433 ms | 18 |
| js.script | 1,458 ms | 4 |
| frame | 300 ms | 10 |
| net.body | 43 ms | 18 |
| parse | 6 ms | 1 |
| style | 3 ms | 22 |
| layout | 2 ms | 23 |
| text | 1 ms | 16 |
| construct | 1 ms | 23 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 3,286 ms | 2,358 ms | __deliver |
| js.script | 1,457 ms | 850 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 1,388 ms | 850 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 716 ms | 1 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 182 ms | 1,978 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| net.headers | 126 ms | 1,847 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 116 ms | 721 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |
| net.headers | 114 ms | 1,733 ms | https://stringmanolo.github.io/KyaniteChat/modules/sas.js |
| net.headers | 112 ms | 1,465 ms | https://stringmanolo.github.io/KyaniteChat/modules/onion-transport.js |
| net.headers | 110 ms | 724 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 110 ms | 1,353 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |
| net.headers | 109 ms | 1,241 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 107 ms | 1,042 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| net.headers | 103 ms | 2,233 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 100 ms | 942 ms | https://stringmanolo.github.io/KyaniteChat/modules/vault.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 6,863 ms |
| __query | 22294 | 54 ms |
| __getAttr | 40944 | 23 ms |
| __matches | 2043 | 6 ms |
| __getText | 10460 | 6 ms |
| __root | 2882 | 3 ms |
| __rect | 9 | 2 ms |
| __computed | 1 | 2 ms |
| __setHtml | 25 | 1 ms |
| __wasmInstantiate | 7 | 1 ms |
| __parent | 2208 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __setText | 349 | 0 ms |
| __queryOne | 113 | 0 ms |
| __children | 911 | 0 ms |
| __wasmSpan | 422 | 0 ms |
| __crypto | 15 | 0 ms |
| __tag | 867 | 0 ms |
| __setAttr | 210 | 0 ms |
| __kind | 745 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 3,249 ms</summary>

64 requests, 6,363 KiB decoded, up to 35 at once; network busy 2,828 ms, summed 5,918 ms; protocols {'HTTP/2.0': 64}.

| step | total | times |
|---|---|---|
| net.headers | 5,384 ms | 64 |
| frame | 4,799 ms | 209 |
| js.turn | 2,306 ms | 317 |
| js.script | 1,338 ms | 23 |
| net.body | 534 ms | 64 |
| style | 54 ms | 419 |
| media.decode.video | 48 ms | 2 |
| layout | 34 ms | 419 |
| parse | 13 ms | 1 |
| construct | 11 ms | 419 |
| text | 4 ms | 218 |
| media.decode.audio | 1 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 990 ms | 1,203 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 990 ms | 1,203 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 828 ms | 8 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 621 ms | 1,203 ms | https://securepubads.g.doubleclick.net/tag/js/gpt.js |
| js.turn | 609 ms | 2,648 ms | timer |
| net.headers | 564 ms | 2,656 ms | https://sync.sparteo.com/crossfire.js |
| js.turn | 224 ms | 2,395 ms | __loaded |
| net.body | 175 ms | 1,954 ms | https://securepubads.g.doubleclick.net/pagead/managed/js/gpt/m202612100101/pubads_impl.js |
| net.headers | 163 ms | 856 ms | https://www.w3schools.com/lib/w3css/w3css.v6.0.8.css |
| js.script | 143 ms | 1,059 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| js.turn | 142 ms | 1,059 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 129 ms | 866 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| net.headers | 115 ms | 934 ms | https://www.w3schools.com/lib/fonts/freckle-face-v9-latin-regular.woff2 |
| net.headers | 115 ms | 860 ms | https://www.googletagmanager.com/ns.html?id=GTM-KTCFC3S |
| net.headers | 114 ms | 936 ms | https://www.w3schools.com/lib/fonts/W3HomeSSans-400.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 11 | 2,720 ms |
| __query | 1409 | 306 ms |
| __child | 107017 | 35 ms |
| __parent | 115913 | 31 ms |
| __sibling | 90465 | 31 ms |
| __rect | 323 | 26 ms |
| __tag | 51966 | 19 ms |
| __namespace | 44950 | 19 ms |
| __children | 4045 | 17 ms |
| __utf8Decode | 5 | 11 ms |
| __matches | 1321 | 10 ms |
| __getAttr | 17242 | 10 ms |
| __root | 14240 | 10 ms |
| __queryOne | 344 | 9 ms |
| __url | 2559 | 6 ms |
| __setHtml | 220 | 4 ms |
| __setAttr | 2587 | 3 ms |
| __kind | 8381 | 2 ms |
| __attrNames | 2982 | 2 ms |
| __create | 1715 | 2 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 5,672 ms</summary>

157 requests, 13,031 KiB decoded, up to 116 at once; network busy 5,110 ms, summed 54,605 ms; protocols {'HTTP/2.0': 157}.

| step | total | times |
|---|---|---|
| net.headers | 47,991 ms | 157 |
| net.body | 6,614 ms | 157 |
| frame | 4,689 ms | 174 |
| js.turn | 2,714 ms | 584 |
| js.script | 1,403 ms | 28 |
| style | 94 ms | 604 |
| layout | 65 ms | 609 |
| text | 25 ms | 232 |
| construct | 21 ms | 609 |
| parse | 6 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 1,936 ms | 1 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.script | 1,073 ms | 3,126 ms | https://m.youtube.com/s/_/ytmweb/_/js/k=ytmweb.c3_base.en_US.8Y8pSGmIg28.2021.O/am=AAAAAAAAAwQACMD-AQ/d=1/excm |
| js.turn | 1,062 ms | 3,137 ms | https://m.youtube.com/watch?v=Q340lUPsjqk |
| net.body | 687 ms | 1,937 ms | https://m.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 592 ms | 4,270 ms | timer |
| net.headers | 589 ms | 4,272 ms | https://static.doubleclick.net/instream/ad_status.js |
| net.headers | 552 ms | 3,624 ms | https://www.google.com/js/th/nKLRcHtW_TigpJtdLQ2WeF90rKv1zjHUtN6f6v7nnck.js |
| net.headers | 470 ms | 2,974 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2pQCIhM907-0x.woff2 |
| net.headers | 469 ms | 2,973 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2sgCIhM907-0x.woff2 |
| net.headers | 469 ms | 2,974 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2vQCIhM907-0x.woff2 |
| net.headers | 469 ms | 2,973 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2kQCIhM907-0x.woff2 |
| net.headers | 468 ms | 2,974 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2swCIhM907-0x.woff2 |
| net.headers | 467 ms | 2,973 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2sgCIhM907-0x.woff2 |
| net.headers | 465 ms | 2,973 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2oQCIhM907-0x.woff2 |
| net.headers | 451 ms | 2,964 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMa3yUBHMdazQ.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 10 | 1,396 ms |
| __query | 1923 | 57 ms |
| __rect | 396 | 26 ms |
| __matches | 1827 | 9 ms |
| __insert | 1313 | 7 ms |
| __setAttr | 2000 | 6 ms |
| __root | 2179 | 6 ms |
| __tag | 8931 | 4 ms |
| __getAttr | 4592 | 3 ms |
| __namespace | 4531 | 2 ms |
| __create | 1049 | 2 ms |
| __setHtml | 37 | 1 ms |
| __computed | 219 | 1 ms |
| __queryOne | 159 | 1 ms |
| __cookieSet | 3 | 1 ms |
| __connected | 2106 | 1 ms |
| __parent | 2133 | 1 ms |
| __url | 85 | 1 ms |
| __kind | 1621 | 1 ms |
| __removeAttr | 686 | 0 ms |

missing APIs the scripts mention: globalThis.EventSource, globalThis.WebGLRenderingContext, globalThis.caches, navigator.mediaCapabilities, navigator.mediaSession, navigator.serviceWorker

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | without debug | None | None | n/a | True |

### Errors

| site | errors | distinct | in Chromium | in Firefox |
|---|---|---|---|---|
| w3schools-video | 1 | 1 | 708 | 240 |

<details><summary>w3schools-video</summary>

```
1 x [js error] [FastCMP] EU CMP bootstrap wait failed: CMP status is in an error state.
```
</details>

## linux

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 81 ms | 113 ms | 91 ms | 90 ms | 24% slower than Chromium | 26% slower than Firefox | ok |
| github | 199 ms | 2,068 ms | 858 ms | 1,174 ms | 141% slower than Chromium | 76% slower than Firefox | ok |
| duckduckgo | 242 ms | 991 ms | 496 ms | 632 ms | 100% slower than Chromium | 57% slower than Firefox | ok |
| google | 151 ms | 1,030 ms | 1,332 ms | 1,388 ms | 29% faster than Chromium | 35% faster than Firefox | ok |
| stringmanolo | 83 ms | 3,347 ms | 3,435 ms | 3,464 ms | 3% faster than Chromium | 3% faster than Firefox | ok |
| kyanitechat | 71 ms | 428 ms | 224 ms | 235 ms | 91% slower than Chromium | 82% slower than Firefox | ok |
| w3schools-video | 304 ms | 4,695 ms | 44,628 ms | 45,105 ms | not comparable | not comparable | ok |
| youtube | 750 ms | 6,056 ms | 2,436 ms | 4,333 ms | 149% slower than Chromium | 40% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| js-regex | 86 ms | 10 ms | 11 ms | 751% slower than Chromium | 682% slower than Firefox |
| dom-create | 36 ms | 6 ms | 6 ms | 521% slower than Chromium | 500% slower than Firefox |
| js-json | 75 ms | 13 ms | 17 ms | 495% slower than Chromium | 341% slower than Firefox |
| dom-query | 73 ms | 15 ms | 12 ms | 400% slower than Chromium | 508% slower than Firefox |
| js-calls | 6 ms | 1 ms | 3 ms | 329% slower than Chromium | 100% slower than Firefox |
| js-loop | 271 ms | 65 ms | 38 ms | 318% slower than Chromium | 613% slower than Firefox |
| js-array-sort | 59 ms | 21 ms | 9 ms | 182% slower than Chromium | 556% slower than Firefox |
| layout-table | 51 ms | 26 ms | 40 ms | 94% slower than Chromium | 26% slower than Firefox |
| layout-grid | 47 ms | 25 ms | 36 ms | 89% slower than Chromium | 30% slower than Firefox |
| layout-flex | 42 ms | 23 ms | 37 ms | 87% slower than Chromium | 15% slower than Firefox |
| layout-block | 38 ms | 21 ms | 38 ms | 80% slower than Chromium | 1% faster than Firefox |
| css-gradient | 38 ms | 22 ms | 37 ms | 74% slower than Chromium | 3% slower than Firefox |
| layout-inline-block | 38 ms | 23 ms | 34 ms | 66% slower than Chromium | 11% slower than Firefox |
| css-text-shadow | 38 ms | 23 ms | 39 ms | 62% slower than Chromium | 2% faster than Firefox |
| js-strings | 27 ms | 17 ms | 15 ms | 62% slower than Chromium | 80% slower than Firefox |
| css-selectors | 59 ms | 37 ms | 40 ms | 58% slower than Chromium | 48% slower than Firefox |
| css-border-radius | 38 ms | 24 ms | 35 ms | 57% slower than Chromium | 9% slower than Firefox |
| css-filter-blur | 38 ms | 25 ms | 42 ms | 54% slower than Chromium | 12% faster than Firefox |
| css-position-sticky | 38 ms | 26 ms | 39 ms | 48% slower than Chromium | 3% faster than Firefox |
| css-opacity | 38 ms | 26 ms | 36 ms | 47% slower than Chromium | 7% slower than Firefox |
| css-plain | 38 ms | 26 ms | 37 ms | 46% slower than Chromium | 2% slower than Firefox |
| css-transform | 39 ms | 26 ms | 38 ms | 46% slower than Chromium | 2% slower than Firefox |
| css-box-shadow | 39 ms | 27 ms | 38 ms | 43% slower than Chromium | 3% slower than Firefox |
| dom-style-reflow | 26 ms | 25 ms | 10 ms | 5% slower than Chromium | 160% slower than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| js.turn | 18,773 ms |
| net.headers | 17,681 ms |
| frame | 10,535 ms |
| js.script | 4,949 ms |
| net.body | 2,919 ms |
| style | 601 ms |
| text | 584 ms |
| layout | 540 ms |
| parse | 313 ms |
| construct | 154 ms |
| media.decode.video | 8 ms |
| media.decode.audio | 0 ms |

<details><summary>example: 113 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 90 ms, summed 90 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 90 ms | 2 |
| frame | 22 ms | 7 |
| parse | 8 ms | 1 |
| text | 4 ms | 11 |
| construct | 1 ms | 12 |
| style | 1 ms | 14 |
| js.turn | 1 ms | 7 |
| layout | 0 ms | 14 |
| js.script | 0 ms | 1 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 70 ms | 0 ms | https://example.com/ |
| net.headers | 20 ms | 77 ms | https://example.com/s.js |
| parse | 8 ms | 70 ms | https://example.com/ |
| frame | 6 ms | 113 ms |  |
| frame | 4 ms | 0 ms |  |
| frame | 3 ms | 78 ms |  |
| frame | 3 ms | 120 ms |  |
| frame | 3 ms | 122 ms |  |
| text | 2 ms | 114 ms |  |
| frame | 1 ms | 81 ms |  |
| frame | 1 ms | 7 ms |  |
| text | 1 ms | 78 ms |  |
| construct | 1 ms | 0 ms |  |
| text | 1 ms | 1 ms |  |
| js.script | 0 ms | 113 ms | https://example.com/s.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 8 | 0 ms |
| __query | 9 | 0 ms |
| __insert | 9 | 0 ms |
| __tag | 36 | 0 ms |
| __root | 10 | 0 ms |
| __kind | 15 | 0 ms |
| __children | 5 | 0 ms |
| __create | 2 | 0 ms |
| __setAttr | 1 | 0 ms |
| __connected | 9 | 0 ms |
| __document | 1 | 0 ms |
| __queryOne | 1 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 2,068 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 982 ms, summed 3,218 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 2,586 ms | 108 |
| js.turn | 1,482 ms | 134 |
| js.script | 845 ms | 6 |
| net.body | 632 ms | 108 |
| frame | 376 ms | 55 |
| text | 90 ms | 75 |
| style | 65 ms | 93 |
| layout | 22 ms | 96 |
| parse | 16 ms | 1 |
| construct | 12 ms | 96 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 582 ms | 636 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 582 ms | 636 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 317 ms | 1,277 ms | timer |
| js.turn | 249 ms | 374 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 249 ms | 374 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 181 ms | 1,606 ms | timer |
| net.headers | 132 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| frame | 83 ms | 273 ms |  |
| net.headers | 69 ms | 188 ms | https://github.githubassets.com/assets/copilot-200a1ebea10c78ed.webp |
| net.headers | 68 ms | 188 ms | https://github.githubassets.com/assets/changelog-dark-8aa733db00350e61.webp |
| net.body | 66 ms | 224 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| net.headers | 63 ms | 186 ms | https://github.githubassets.com/assets/dark-501a487bcb1eb636.css |
| net.headers | 63 ms | 186 ms | https://github.githubassets.com/assets/light-8a97673f00e497fa.css |
| net.headers | 62 ms | 186 ms | https://github.githubassets.com/assets/repository-54cf2be067d15251.css |
| net.headers | 62 ms | 187 ms | https://github.githubassets.com/assets/primer-react-brand-css.8a0eee65c81a9278.module.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 682 | 30 ms |
| __parent | 26999 | 12 ms |
| __matches | 8652 | 10 ms |
| __queryOne | 274 | 5 ms |
| __getAttr | 5641 | 4 ms |
| __tag | 5984 | 3 ms |
| __root | 5171 | 3 ms |
| __rect | 54 | 2 ms |
| __cookieSet | 3 | 2 ms |
| __setAttr | 554 | 1 ms |
| __url | 256 | 1 ms |
| __namespace | 1504 | 1 ms |
| __kind | 2246 | 1 ms |
| __child | 1166 | 1 ms |
| __computed | 4 | 1 ms |
| __sibling | 1250 | 1 ms |
| __insert | 202 | 0 ms |
| __create | 199 | 0 ms |
| __setText | 75 | 0 ms |
| __getText | 353 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 991 ms</summary>

74 requests, 3,492 KiB decoded, up to 30 at once; network busy 523 ms, summed 3,732 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 4,617 ms | 702 |
| net.headers | 3,062 ms | 74 |
| js.turn | 876 ms | 1242 |
| net.body | 670 ms | 74 |
| style | 175 ms | 1408 |
| layout | 120 ms | 1408 |
| js.script | 108 ms | 35 |
| text | 81 ms | 858 |
| construct | 37 ms | 1408 |
| parse | 14 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 234 ms | 678 ms | timer |
| js.turn | 177 ms | 471 ms | timer |
| net.headers | 165 ms | 0 ms | https://duckduckgo.com/ |
| js.turn | 98 ms | 1,255 ms | timer |
| net.headers | 70 ms | 225 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/1c4o-bgoenv2s.js |
| net.headers | 70 ms | 225 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/turbopack-0ht9niwa8qmvc.js |
| net.headers | 70 ms | 225 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/1hw13uxi8czao.js |
| net.headers | 70 ms | 225 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/iNjP32Eapdc1ogYurrvFA/_clientMiddlewareManifest. |
| net.headers | 70 ms | 225 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/0oekt81zrw_hd.js |
| net.headers | 70 ms | 225 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2v4xsp43szarr.js |
| net.headers | 70 ms | 225 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| net.headers | 70 ms | 225 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/19cq-w-koedik.js |
| net.headers | 70 ms | 225 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2sxchxvxwhm13.js |
| net.headers | 70 ms | 225 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/0432-1z4_z0y4.js |
| net.headers | 70 ms | 225 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2tjqqzyhfma-a.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 5379 | 266 ms |
| __runScript | 4 | 131 ms |
| __matches | 5383 | 24 ms |
| __setAttr | 5421 | 23 ms |
| __root | 10688 | 14 ms |
| __parent | 14902 | 8 ms |
| __getAttr | 6219 | 7 ms |
| __tag | 7631 | 4 ms |
| __insert | 1679 | 3 ms |
| __create | 1715 | 3 ms |
| __url | 714 | 2 ms |
| __computed | 24 | 1 ms |
| __kind | 2330 | 1 ms |
| __namespace | 1487 | 1 ms |
| __connected | 1729 | 1 ms |
| __rect | 16 | 1 ms |
| __outer | 436 | 0 ms |
| __queryOne | 142 | 0 ms |
| __text | 197 | 0 ms |
| __setText | 92 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 1,030 ms</summary>

15 requests, 3,093 KiB decoded, up to 6 at once; network busy 438 ms, summed 749 ms; protocols {'HTTP/2.0': 15}.

| step | total | times |
|---|---|---|
| js.turn | 724 ms | 95 |
| net.headers | 644 ms | 15 |
| js.script | 223 ms | 16 |
| frame | 106 ms | 26 |
| net.body | 105 ms | 15 |
| parse | 14 ms | 1 |
| style | 13 ms | 54 |
| text | 12 ms | 40 |
| layout | 5 ms | 61 |
| construct | 2 ms | 61 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 306 ms | 640 ms | timer |
| js.script | 178 ms | 322 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 175 ms | 325 ms | https://www.google.com/ |
| net.headers | 128 ms | 0 ms | https://www.google.com/ |
| js.turn | 122 ms | 506 ms | timer |
| net.headers | 80 ms | 161 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| net.headers | 77 ms | 165 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| net.headers | 55 ms | 162 ms | https://fonts.gstatic.com/s/googlesans/v29/4UaGrENHsxJlGDuGo1OIlL3Owp4.woff2 |
| js.turn | 54 ms | 977 ms | response |
| net.headers | 44 ms | 159 ms | https://www.google.com/xjs/_/ss/k=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAAAACAAAAAAAAAAAQAAAAAAAAAAAAAAAAA |
| net.headers | 38 ms | 668 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 38 ms | 165 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.headers | 34 ms | 520 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| js.script | 34 ms | 285 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.turn | 33 ms | 286 ms | https://www.google.com/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 259 ms |
| __computed | 151 | 10 ms |
| __query | 383 | 8 ms |
| __getAttr | 9494 | 6 ms |
| __parent | 9076 | 4 ms |
| __insert | 31 | 3 ms |
| __rect | 95 | 3 ms |
| __matches | 479 | 1 ms |
| __url | 213 | 1 ms |
| __setHtml | 10 | 1 ms |
| __queryOne | 135 | 1 ms |
| __root | 965 | 1 ms |
| __setAttr | 192 | 1 ms |
| __tag | 861 | 0 ms |
| __connected | 596 | 0 ms |
| __setText | 2 | 0 ms |
| __kind | 494 | 0 ms |
| __namespace | 275 | 0 ms |
| __create | 35 | 0 ms |
| __removeAttr | 99 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,347 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 282 ms, summed 377 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| js.turn | 318 ms | 45 |
| net.headers | 284 ms | 6 |
| net.body | 93 ms | 6 |
| frame | 57 ms | 17 |
| js.script | 39 ms | 2 |
| text | 10 ms | 20 |
| parse | 8 ms | 1 |
| style | 2 ms | 30 |
| layout | 1 ms | 32 |
| construct | 1 ms | 29 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 214 ms | 3,194 ms | timer |
| net.headers | 89 ms | 3,194 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 71 ms | 0 ms | https://stringmanolo.qzz.io/ |
| net.body | 64 ms | 3,284 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| js.turn | 51 ms | 3,413 ms | timer |
| js.turn | 39 ms | 154 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 39 ms | 154 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 37 ms | 99 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| net.headers | 36 ms | 99 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 32 ms | 80 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.body | 26 ms | 112 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 19 ms | 80 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| frame | 16 ms | 206 ms |  |
| text | 9 ms | 207 ms |  |
| js.turn | 9 ms | 198 ms | timer |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 214 ms |
| __cookieSet | 5 | 1 ms |
| __setAttr | 258 | 1 ms |
| __getAttr | 529 | 0 ms |
| __query | 49 | 0 ms |
| __setText | 55 | 0 ms |
| __url | 84 | 0 ms |
| __matches | 64 | 0 ms |
| __insert | 97 | 0 ms |
| __root | 377 | 0 ms |
| __tag | 400 | 0 ms |
| __create | 96 | 0 ms |
| __queryOne | 28 | 0 ms |
| __parent | 261 | 0 ms |
| __kind | 173 | 0 ms |
| __children | 110 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __connected | 103 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 428 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 284 ms, summed 321 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 3,983 ms | 469 |
| js.script | 324 ms | 4 |
| net.headers | 304 ms | 18 |
| frame | 33 ms | 8 |
| net.body | 17 ms | 18 |
| parse | 9 ms | 1 |
| text | 8 ms | 18 |
| style | 3 ms | 21 |
| construct | 2 ms | 21 |
| layout | 2 ms | 21 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 3,625 ms | 456 ms | __deliver |
| js.script | 323 ms | 104 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 307 ms | 104 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 57 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 17 ms | 230 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-torrent.js |
| net.headers | 16 ms | 213 ms | https://stringmanolo.github.io/KyaniteChat/modules/onion-transport.js |
| net.headers | 16 ms | 278 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 16 ms | 411 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 15 ms | 197 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |
| net.headers | 15 ms | 66 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 15 ms | 404 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 14 ms | 65 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |
| net.headers | 14 ms | 148 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| net.headers | 14 ms | 249 ms | https://stringmanolo.github.io/KyaniteChat/admin.js |
| net.headers | 14 ms | 297 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 7,210 ms |
| __query | 21359 | 61 ms |
| __getAttr | 39244 | 27 ms |
| __getText | 10035 | 7 ms |
| __matches | 1958 | 6 ms |
| __computed | 1 | 4 ms |
| __root | 2797 | 3 ms |
| __rect | 9 | 3 ms |
| __parent | 2208 | 1 ms |
| __setHtml | 25 | 1 ms |
| __queryOne | 113 | 1 ms |
| __children | 911 | 1 ms |
| __setText | 349 | 1 ms |
| __crypto | 15 | 1 ms |
| __wasmCompile | 3 | 0 ms |
| __tag | 867 | 0 ms |
| __wasmSpan | 422 | 0 ms |
| __setValue | 3 | 0 ms |
| __setAttr | 210 | 0 ms |
| __kind | 745 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 4,695 ms</summary>

73 requests, 7,136 KiB decoded, up to 43 at once; network busy 2,855 ms, summed 5,339 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| net.headers | 4,760 ms | 73 |
| js.turn | 4,352 ms | 2020 |
| frame | 3,088 ms | 1440 |
| js.script | 1,304 ms | 23 |
| net.body | 579 ms | 73 |
| style | 160 ms | 2881 |
| layout | 118 ms | 2881 |
| text | 78 ms | 1583 |
| construct | 31 ms | 2881 |
| parse | 15 ms | 1 |
| media.decode.video | 8 ms | 2 |
| media.decode.audio | 0 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,084 ms | 3,750 ms | timer |
| js.turn | 847 ms | 2,894 ms | response |
| js.turn | 817 ms | 593 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 817 ms | 593 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 542 ms | 3,752 ms | https://sonar.viously.com/1596476891400/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 516 ms | 821 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 474 ms | 3,256 ms | https://cdn.viously.com/js/sdk/boot.js |
| js.turn | 333 ms | 4,840 ms | timer |
| js.turn | 324 ms | 1,720 ms | __loaded |
| net.body | 265 ms | 4,295 ms | https://sonar.viously.com/1596476891400/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 260 ms | 0 ms | https://www.w3schools.com/html/html5_video.asp |
| js.turn | 175 ms | 416 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 175 ms | 416 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| js.turn | 152 ms | 1,410 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 152 ms | 1,410 ms | https://www.w3schools.com/html/html5_video.asp#inline-6 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 2,848 ms |
| __query | 5678 | 926 ms |
| __parent | 173813 | 73 ms |
| __child | 151581 | 72 ms |
| __sibling | 128552 | 65 ms |
| __rect | 376 | 57 ms |
| __matches | 5627 | 38 ms |
| __namespace | 63030 | 36 ms |
| __tag | 72042 | 35 ms |
| __children | 5607 | 27 ms |
| __root | 24789 | 26 ms |
| __queryOne | 401 | 19 ms |
| __getAttr | 22715 | 16 ms |
| __utf8Decode | 6 | 13 ms |
| __url | 2581 | 7 ms |
| __setHtml | 227 | 5 ms |
| __setAttr | 3607 | 4 ms |
| __attrNames | 4248 | 4 ms |
| __kind | 9360 | 4 ms |
| __create | 2681 | 4 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 6,056 ms</summary>

120 requests, 21,603 KiB decoded, up to 42 at once; network busy 1,433 ms, summed 6,748 ms; protocols {'HTTP/2.0': 120}.

| step | total | times |
|---|---|---|
| js.turn | 6,360 ms | 1266 |
| net.headers | 5,929 ms | 120 |
| frame | 1,584 ms | 291 |
| js.script | 1,432 ms | 47 |
| net.body | 819 ms | 120 |
| style | 132 ms | 555 |
| layout | 104 ms | 763 |
| text | 83 ms | 470 |
| construct | 34 ms | 763 |
| parse | 11 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,145 ms | 2,936 ms | timer |
| js.script | 868 ms | 1,284 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 865 ms | 1,287 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| net.body | 461 ms | 196 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 309 ms | 4,094 ms | timer |
| js.script | 293 ms | 881 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 286 ms | 888 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 282 ms | 4,537 ms | response |
| js.turn | 252 ms | 6,468 ms | response |
| js.turn | 251 ms | 5,855 ms | timer |
| net.headers | 196 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 185 ms | 2,718 ms | timer |
| js.turn | 173 ms | 2,332 ms | timer |
| js.turn | 157 ms | 5,038 ms | timer |
| net.headers | 132 ms | 667 ms | https://fonts.googleapis.com/css2?family=Roboto:wght@300;400;500;700&family=YouTube+Marquee:opsz,wdth,wght@9.. |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 7730 | 2,007 ms |
| __runScript | 9 | 1,101 ms |
| __rect | 1731 | 181 ms |
| __tag | 75208 | 42 ms |
| __parent | 86926 | 41 ms |
| __matches | 18762 | 40 ms |
| __getAttr | 52272 | 39 ms |
| __setAttr | 9365 | 26 ms |
| __namespace | 42387 | 26 ms |
| __sibling | 33681 | 18 ms |
| __setHtml | 300 | 16 ms |
| __root | 16524 | 15 ms |
| __insert | 6857 | 14 ms |
| __computed | 537 | 14 ms |
| __connected | 22895 | 12 ms |
| __child | 17828 | 11 ms |
| __create | 3459 | 8 ms |
| __kind | 12299 | 6 ms |
| __utf8Decode | 262 | 6 ms |
| __queryOne | 198 | 5 ms |

missing APIs the scripts mention: document.createElement('div').showPopover, globalThis.EventSource, globalThis.WebGLRenderingContext, navigator.mediaCapabilities, navigator.mediaSession, navigator.serviceWorker

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | chromium | with debug | True | True | 21.0 | True |
| youtube | chromium | with debug | False | False | 0.0 | True |
| w3schools-video | firefox | with debug | True | True | 24.5 | True |
| youtube | firefox | with debug | False | False | 0.0 | True |
| w3schools-video | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | without debug | False | False | n/a | True |

### Errors

| site | errors | distinct | in Chromium | in Firefox |
|---|---|---|---|---|
| google | 2 | 2 | 0 | 0 |
| w3schools-video | 1 | 1 | 708 | 240 |

<details><summary>google</summary>

```
1 x [js error] TypeError: cannot read property 'insertRule' of undefined
1 x [js error] TypeError: cannot read property 'getBoundingClientRect' of null
```
</details>

<details><summary>w3schools-video</summary>

```
1 x [js error] [FastCMP] EU CMP bootstrap wait failed: CMP status is in an error state.
```
</details>

## linux-arm64

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 41 ms | 58 ms | 80 ms | 87 ms | 39% faster than Chromium | 52% faster than Firefox | ok |
| github | 391 ms | 1,836 ms | 1,002 ms | 1,236 ms | 83% slower than Chromium | 49% slower than Firefox | ok |
| duckduckgo | 114 ms | 749 ms | 543 ms | 542 ms | 38% slower than Chromium | 38% slower than Firefox | ok |
| google | 159 ms | 1,079 ms | 1,580 ms | 1,333 ms | 46% faster than Chromium | 24% faster than Firefox | ok |
| stringmanolo | 49 ms | 3,201 ms | 3,312 ms | 3,411 ms | 3% faster than Chromium | 7% faster than Firefox | ok |
| kyanitechat | 29 ms | 236 ms | 218 ms | 216 ms | 8% slower than Chromium | 9% slower than Firefox | ok |
| w3schools-video | 98 ms | 4,303 ms | 45,079 ms | 45,050 ms | not comparable | not comparable | ok |
| youtube | 717 ms | 6,761 ms | 2,683 ms | 4,729 ms | 152% slower than Chromium | 43% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| js-regex | 91 ms | 9 ms | 13 ms | 878% slower than Chromium | 600% slower than Firefox |
| dom-create | 42 ms | 5 ms | 10 ms | 757% slower than Chromium | 320% slower than Firefox |
| dom-query | 84 ms | 11 ms | 14 ms | 664% slower than Chromium | 500% slower than Firefox |
| js-loop | 307 ms | 45 ms | 29 ms | 588% slower than Chromium | 959% slower than Firefox |
| js-json | 74 ms | 15 ms | 16 ms | 381% slower than Chromium | 362% slower than Firefox |
| js-calls | 8 ms | 2 ms | 0 ms | 344% slower than Chromium | n/a |
| js-array-sort | 72 ms | 25 ms | 6 ms | 185% slower than Chromium | 1100% slower than Firefox |
| js-strings | 27 ms | 13 ms | 12 ms | 101% slower than Chromium | 125% slower than Firefox |
| layout-table | 58 ms | 38 ms | 46 ms | 54% slower than Chromium | 25% slower than Firefox |
| css-border-radius | 42 ms | 28 ms | 45 ms | 47% slower than Chromium | 7% faster than Firefox |
| css-selectors | 59 ms | 41 ms | 48 ms | 45% slower than Chromium | 22% slower than Firefox |
| layout-inline-block | 43 ms | 30 ms | 45 ms | 41% slower than Chromium | 4% faster than Firefox |
| layout-grid | 52 ms | 40 ms | 45 ms | 32% slower than Chromium | 16% slower than Firefox |
| layout-flex | 47 ms | 36 ms | 44 ms | 30% slower than Chromium | 7% slower than Firefox |
| css-text-shadow | 42 ms | 33 ms | 48 ms | 28% slower than Chromium | 14% faster than Firefox |
| css-transform | 42 ms | 33 ms | 51 ms | 27% slower than Chromium | 21% faster than Firefox |
| layout-block | 42 ms | 33 ms | 42 ms | 26% slower than Chromium | 1% faster than Firefox |
| css-filter-blur | 42 ms | 34 ms | 51 ms | 24% slower than Chromium | 22% faster than Firefox |
| css-gradient | 42 ms | 34 ms | 45 ms | 23% slower than Chromium | 8% faster than Firefox |
| dom-style-reflow | 39 ms | 32 ms | 14 ms | 22% slower than Chromium | 179% slower than Firefox |
| css-position-sticky | 42 ms | 34 ms | 50 ms | 22% slower than Chromium | 19% faster than Firefox |
| css-box-shadow | 44 ms | 37 ms | 50 ms | 17% slower than Chromium | 15% faster than Firefox |
| css-opacity | 42 ms | 38 ms | 46 ms | 10% slower than Chromium | 9% faster than Firefox |
| css-plain | 42 ms | 38 ms | 46 ms | 10% slower than Chromium | 10% faster than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| js.turn | 19,326 ms |
| net.headers | 13,441 ms |
| frame | 9,289 ms |
| js.script | 4,571 ms |
| net.body | 2,281 ms |
| text | 733 ms |
| style | 589 ms |
| layout | 545 ms |
| parse | 378 ms |
| construct | 193 ms |
| media.decode.video | 5 ms |
| media.decode.audio | 0 ms |

<details><summary>example: 58 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 33 ms, summed 33 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 33 ms | 2 |
| frame | 23 ms | 7 |
| parse | 9 ms | 1 |
| text | 5 ms | 11 |
| style | 1 ms | 14 |
| construct | 1 ms | 13 |
| js.turn | 1 ms | 7 |
| layout | 0 ms | 14 |
| js.script | 0 ms | 1 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 23 ms | 0 ms | https://example.com/ |
| net.headers | 10 ms | 33 ms | https://example.com/s.js |
| parse | 9 ms | 23 ms | https://example.com/ |
| frame | 7 ms | 58 ms |  |
| frame | 4 ms | 0 ms |  |
| frame | 4 ms | 37 ms |  |
| text | 3 ms | 58 ms |  |
| frame | 3 ms | 65 ms |  |
| frame | 3 ms | 68 ms |  |
| frame | 2 ms | 41 ms |  |
| frame | 1 ms | 6 ms |  |
| text | 1 ms | 38 ms |  |
| construct | 1 ms | 0 ms |  |
| text | 1 ms | 1 ms |  |
| js.turn | 0 ms | 57 ms | https://example.com/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 8 | 0 ms |
| __query | 9 | 0 ms |
| __insert | 9 | 0 ms |
| __tag | 36 | 0 ms |
| __root | 10 | 0 ms |
| __kind | 15 | 0 ms |
| __children | 5 | 0 ms |
| __create | 2 | 0 ms |
| __document | 1 | 0 ms |
| __setAttr | 1 | 0 ms |
| __connected | 9 | 0 ms |
| __queryOne | 1 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 1,836 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 626 ms, summed 2,163 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 1,792 ms | 108 |
| js.turn | 1,039 ms | 127 |
| js.script | 534 ms | 6 |
| frame | 406 ms | 53 |
| net.body | 372 ms | 108 |
| text | 117 ms | 73 |
| style | 70 ms | 92 |
| layout | 23 ms | 92 |
| parse | 16 ms | 1 |
| construct | 14 ms | 92 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 338 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| js.turn | 320 ms | 784 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 320 ms | 784 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 198 ms | 570 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 198 ms | 570 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 190 ms | 1,354 ms | timer |
| js.turn | 168 ms | 1,174 ms | timer |
| frame | 96 ms | 458 ms |  |
| frame | 61 ms | 1,111 ms |  |
| text | 58 ms | 483 ms |  |
| frame | 53 ms | 1,545 ms |  |
| net.headers | 53 ms | 380 ms | https://github.githubassets.com/assets/github-ce3043acec3c407e.css |
| net.headers | 51 ms | 380 ms | https://github.githubassets.com/assets/light_high_contrast-7a378cbb4cdfd17c.css |
| net.headers | 50 ms | 381 ms | https://github.githubassets.com/assets/code-view.bba9de0cc81e71ba.module.css |
| net.headers | 50 ms | 381 ms | https://github.githubassets.com/assets/primer-react-brand-css.8a0eee65c81a9278.module.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 674 | 47 ms |
| __parent | 26999 | 14 ms |
| __matches | 8644 | 14 ms |
| __queryOne | 274 | 7 ms |
| __getAttr | 5641 | 5 ms |
| __tag | 5984 | 4 ms |
| __root | 5163 | 3 ms |
| __rect | 51 | 3 ms |
| __setAttr | 554 | 2 ms |
| __url | 256 | 2 ms |
| __cookieSet | 3 | 2 ms |
| __namespace | 1504 | 1 ms |
| __kind | 2246 | 1 ms |
| __child | 1166 | 1 ms |
| __computed | 4 | 1 ms |
| __sibling | 1250 | 1 ms |
| __insert | 202 | 1 ms |
| __create | 199 | 1 ms |
| __getText | 353 | 1 ms |
| __setText | 75 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 749 ms</summary>

74 requests, 3,492 KiB decoded, up to 30 at once; network busy 222 ms, summed 1,312 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 3,619 ms | 493 |
| net.headers | 1,056 ms | 74 |
| js.turn | 885 ms | 1044 |
| net.body | 256 ms | 74 |
| style | 167 ms | 990 |
| layout | 112 ms | 990 |
| js.script | 107 ms | 35 |
| text | 83 ms | 914 |
| construct | 40 ms | 990 |
| parse | 15 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 240 ms | 434 ms | timer |
| js.turn | 124 ms | 280 ms | timer |
| js.turn | 95 ms | 1,055 ms | timer |
| frame | 80 ms | 675 ms |  |
| net.headers | 60 ms | 0 ms | https://duckduckgo.com/ |
| text | 49 ms | 690 ms |  |
| js.script | 26 ms | 169 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| js.turn | 24 ms | 171 ms | https://duckduckgo.com/ |
| js.turn | 22 ms | 906 ms | timer |
| frame | 21 ms | 259 ms |  |
| frame | 20 ms | 114 ms |  |
| frame | 20 ms | 94 ms |  |
| net.headers | 19 ms | 93 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/187szxdtjwt-d.js |
| net.headers | 19 ms | 94 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/iNjP32Eapdc1ogYurrvFA/_buildManifest.js |
| net.headers | 19 ms | 93 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/28-kyxhsh6gh2.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 5355 | 524 ms |
| __runScript | 4 | 78 ms |
| __setAttr | 5494 | 42 ms |
| __matches | 5359 | 37 ms |
| __root | 10664 | 16 ms |
| __parent | 15340 | 12 ms |
| __getAttr | 6365 | 9 ms |
| __tag | 7628 | 5 ms |
| __insert | 1679 | 4 ms |
| __create | 1715 | 4 ms |
| __url | 714 | 2 ms |
| __kind | 2330 | 1 ms |
| __computed | 24 | 1 ms |
| __connected | 1726 | 1 ms |
| __namespace | 1483 | 1 ms |
| __rect | 16 | 1 ms |
| __queryOne | 142 | 1 ms |
| __outer | 436 | 1 ms |
| __text | 197 | 0 ms |
| __getText | 77 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 1,079 ms</summary>

15 requests, 3,095 KiB decoded, up to 6 at once; network busy 438 ms, summed 540 ms; protocols {'HTTP/2.0': 15}.

| step | total | times |
|---|---|---|
| js.turn | 827 ms | 98 |
| net.headers | 428 ms | 15 |
| js.script | 228 ms | 16 |
| net.body | 112 ms | 15 |
| frame | 99 ms | 24 |
| parse | 15 ms | 1 |
| style | 14 ms | 56 |
| text | 13 ms | 38 |
| layout | 4 ms | 56 |
| construct | 3 ms | 56 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 400 ms | 618 ms | timer |
| js.script | 178 ms | 259 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 173 ms | 263 ms | https://www.google.com/ |
| js.turn | 156 ms | 442 ms | timer |
| net.headers | 120 ms | 0 ms | https://www.google.com/ |
| net.body | 47 ms | 696 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 45 ms | 651 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 41 ms | 457 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 34 ms | 910 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| js.script | 33 ms | 215 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| net.headers | 32 ms | 972 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| js.turn | 31 ms | 217 ms | https://www.google.com/ |
| net.headers | 28 ms | 151 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| net.headers | 28 ms | 149 ms | https://www.google.com/xjs/_/ss/k=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAAAACAAAAAAAAAAAQAAAAAAAAAAAAAAAAA |
| net.headers | 27 ms | 550 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 190 ms |
| __query | 460 | 13 ms |
| __computed | 151 | 10 ms |
| __rect | 95 | 8 ms |
| __getAttr | 10679 | 7 ms |
| __parent | 10473 | 5 ms |
| __insert | 32 | 4 ms |
| __matches | 677 | 2 ms |
| __queryOne | 140 | 2 ms |
| __url | 215 | 1 ms |
| __setHtml | 10 | 1 ms |
| __setAttr | 194 | 1 ms |
| __root | 1119 | 1 ms |
| __tag | 877 | 1 ms |
| __connected | 661 | 0 ms |
| __kind | 505 | 0 ms |
| __setText | 2 | 0 ms |
| __namespace | 277 | 0 ms |
| __create | 36 | 0 ms |
| __getHtml | 66 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,201 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 153 ms, summed 203 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| js.turn | 191 ms | 43 |
| net.headers | 166 ms | 6 |
| frame | 57 ms | 16 |
| js.script | 38 ms | 2 |
| net.body | 36 ms | 6 |
| text | 12 ms | 20 |
| parse | 9 ms | 1 |
| style | 2 ms | 30 |
| layout | 1 ms | 30 |
| construct | 1 ms | 29 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 123 ms | 3,137 ms | timer |
| js.script | 38 ms | 98 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.turn | 38 ms | 98 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 37 ms | 0 ms | https://stringmanolo.qzz.io/ |
| net.headers | 33 ms | 3,137 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.body | 31 ms | 3,170 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 31 ms | 46 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 27 ms | 72 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| net.headers | 25 ms | 46 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| frame | 17 ms | 149 ms |  |
| js.turn | 16 ms | 3,263 ms | timer |
| net.headers | 14 ms | 72 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| text | 11 ms | 149 ms |  |
| parse | 9 ms | 37 ms | https://stringmanolo.qzz.io/ |
| js.turn | 8 ms | 140 ms | timer |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 120 ms |
| __setAttr | 258 | 1 ms |
| __cookieSet | 5 | 1 ms |
| __getAttr | 529 | 0 ms |
| __url | 84 | 0 ms |
| __query | 45 | 0 ms |
| __matches | 55 | 0 ms |
| __setText | 55 | 0 ms |
| __insert | 97 | 0 ms |
| __root | 368 | 0 ms |
| __tag | 400 | 0 ms |
| __create | 96 | 0 ms |
| __parent | 261 | 0 ms |
| __kind | 173 | 0 ms |
| __queryOne | 23 | 0 ms |
| __children | 110 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __connected | 103 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 236 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 81 ms, summed 86 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 4,333 ms | 483 |
| js.script | 182 ms | 4 |
| net.headers | 80 ms | 18 |
| frame | 28 ms | 8 |
| parse | 10 ms | 1 |
| text | 9 ms | 18 |
| net.body | 7 ms | 18 |
| style | 3 ms | 21 |
| construct | 2 ms | 21 |
| layout | 1 ms | 21 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 4,082 ms | 262 ms | __deliver |
| js.script | 181 ms | 54 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 176 ms | 54 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 16 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| parse | 10 ms | 16 ms | https://stringmanolo.github.io/KyaniteChat/ |
| frame | 7 ms | 31 ms |  |
| frame | 5 ms | 236 ms |  |
| net.headers | 5 ms | 230 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 5 ms | 222 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| frame | 4 ms | 0 ms |  |
| net.headers | 4 ms | 58 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |
| net.headers | 4 ms | 75 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| net.headers | 4 ms | 114 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 4 ms | 122 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| net.headers | 4 ms | 25 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 8,160 ms |
| __query | 21227 | 98 ms |
| __getAttr | 39004 | 33 ms |
| __matches | 1946 | 14 ms |
| __getText | 9975 | 10 ms |
| __root | 2785 | 8 ms |
| __computed | 1 | 5 ms |
| __rect | 9 | 3 ms |
| __parent | 2208 | 1 ms |
| __setHtml | 25 | 1 ms |
| __queryOne | 113 | 1 ms |
| __setText | 349 | 1 ms |
| __children | 911 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __tag | 867 | 1 ms |
| __crypto | 15 | 1 ms |
| __setAttr | 210 | 0 ms |
| __kind | 745 | 0 ms |
| __wasmSpan | 422 | 0 ms |
| __insert | 150 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 4,303 ms</summary>

73 requests, 7,132 KiB decoded, up to 37 at once; network busy 2,387 ms, summed 5,619 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| net.headers | 5,160 ms | 73 |
| js.turn | 4,221 ms | 1916 |
| frame | 3,086 ms | 1308 |
| js.script | 1,182 ms | 23 |
| net.body | 458 ms | 73 |
| style | 138 ms | 2623 |
| text | 133 ms | 1352 |
| layout | 101 ms | 2623 |
| construct | 41 ms | 2623 |
| parse | 17 ms | 1 |
| media.decode.video | 5 ms | 2 |
| media.decode.audio | 0 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,006 ms | 3,443 ms | timer |
| js.turn | 862 ms | 2,571 ms | response |
| js.turn | 723 ms | 412 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 723 ms | 412 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 516 ms | 586 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 473 ms | 2,949 ms | https://cdn.viously.com/js/sdk/boot.js |
| net.headers | 472 ms | 3,445 ms | https://sonar.viously.com/9781170115474/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 355 ms | 4,454 ms | timer |
| js.turn | 280 ms | 1,437 ms | __loaded |
| net.body | 246 ms | 3,917 ms | https://sonar.viously.com/9781170115474/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 162 ms | 98 ms | https://www.w3schools.com/html/mov_bbb.mp4 |
| js.turn | 155 ms | 255 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 155 ms | 255 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| js.script | 118 ms | 1,135 ms | https://www.w3schools.com/html/html5_video.asp#inline-6 |
| js.turn | 118 ms | 1,135 ms | https://www.w3schools.com/html/html5_video.asp |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 2,456 ms |
| __query | 5170 | 976 ms |
| __child | 151581 | 88 ms |
| __parent | 173813 | 84 ms |
| __sibling | 128552 | 78 ms |
| __rect | 376 | 72 ms |
| __tag | 72338 | 42 ms |
| __namespace | 63030 | 42 ms |
| __matches | 5114 | 39 ms |
| __children | 5607 | 35 ms |
| __queryOne | 396 | 24 ms |
| __root | 24276 | 24 ms |
| __getAttr | 22937 | 18 ms |
| __url | 2581 | 8 ms |
| __setAttr | 3755 | 6 ms |
| __setHtml | 227 | 6 ms |
| __attrNames | 4248 | 5 ms |
| __kind | 9508 | 5 ms |
| __create | 2829 | 4 ms |
| __insert | 220 | 2 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 6,761 ms</summary>

120 requests, 21,574 KiB decoded, up to 42 at once; network busy 1,235 ms, summed 5,735 ms; protocols {'HTTP/2.0': 120}.

| step | total | times |
|---|---|---|
| js.turn | 7,070 ms | 939 |
| net.headers | 4,699 ms | 120 |
| js.script | 1,542 ms | 47 |
| frame | 1,267 ms | 225 |
| net.body | 1,036 ms | 120 |
| style | 143 ms | 613 |
| layout | 126 ms | 613 |
| text | 110 ms | 414 |
| construct | 54 ms | 613 |
| parse | 12 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,459 ms | 3,298 ms | timer |
| js.script | 1,011 ms | 1,361 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 1,006 ms | 1,366 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| net.body | 636 ms | 118 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 372 ms | 5,292 ms | response |
| js.turn | 348 ms | 4,843 ms | timer |
| js.turn | 348 ms | 6,962 ms | response |
| js.turn | 300 ms | 6,513 ms | timer |
| js.script | 293 ms | 974 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 283 ms | 984 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 243 ms | 2,540 ms | timer |
| js.turn | 238 ms | 3,042 ms | timer |
| net.headers | 118 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| net.body | 94 ms | 813 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 92 ms | 6,870 ms | response |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 7357 | 2,661 ms |
| __runScript | 9 | 1,030 ms |
| __rect | 1602 | 254 ms |
| __tag | 72317 | 52 ms |
| __matches | 18005 | 50 ms |
| __parent | 76777 | 48 ms |
| __getAttr | 50797 | 43 ms |
| __setAttr | 9067 | 42 ms |
| __namespace | 40279 | 28 ms |
| __insert | 6753 | 28 ms |
| __sibling | 32887 | 20 ms |
| __setHtml | 294 | 20 ms |
| __root | 14424 | 18 ms |
| __computed | 520 | 18 ms |
| __connected | 22493 | 16 ms |
| __child | 17525 | 12 ms |
| __create | 3390 | 12 ms |
| __queryOne | 199 | 10 ms |
| __kind | 12172 | 8 ms |
| __clone | 611 | 7 ms |

missing APIs the scripts mention: document.createElement('div').showPopover, globalThis.EventSource, globalThis.WebGLRenderingContext, navigator.mediaCapabilities, navigator.mediaSession, navigator.serviceWorker

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | chromium | with debug | True | True | 21.2 | True |
| youtube | chromium | with debug | False | False | 0.0 | True |
| w3schools-video | firefox | with debug | True | True | 24.6 | True |
| youtube | firefox | with debug | False | False | 0.0 | True |
| w3schools-video | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | without debug | False | False | n/a | True |

### Errors

| site | errors | distinct | in Chromium | in Firefox |
|---|---|---|---|---|
| google | 2 | 2 | 0 | 0 |
| w3schools-video | 1 | 1 | 792 | 438 |

<details><summary>google</summary>

```
1 x [js error] TypeError: cannot read property 'insertRule' of undefined
1 x [js error] TypeError: cannot read property 'getBoundingClientRect' of null
```
</details>

<details><summary>w3schools-video</summary>

```
1 x [js error] [FastCMP] EU CMP bootstrap wait failed: CMP status is in an error state.
```
</details>

## windows

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 89 ms | 114 ms | 91 ms | 90 ms | 26% slower than Chromium | 28% slower than Firefox | ok |
| github | 118 ms | 2,500 ms | 858 ms | 1,174 ms | 191% slower than Chromium | 113% slower than Firefox | ok |
| duckduckgo | 122 ms | 944 ms | 496 ms | 632 ms | 90% slower than Chromium | 49% slower than Firefox | ok |
| google | 190 ms | 1,460 ms | 1,332 ms | 1,388 ms | 10% slower than Chromium | 5% slower than Firefox | ok |
| stringmanolo | 109 ms | 3,324 ms | 3,435 ms | 3,464 ms | 3% faster than Chromium | 4% faster than Firefox | ok |
| kyanitechat | 102 ms | 547 ms | 224 ms | 235 ms | 144% slower than Chromium | 133% slower than Firefox | ok |
| w3schools-video | 175 ms | 4,265 ms | 44,628 ms | 45,105 ms | not comparable | not comparable | ok |
| youtube | 730 ms | 9,986 ms | 2,436 ms | 4,333 ms | 310% slower than Chromium | 130% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| js-regex | 121 ms | 10 ms | 11 ms | 1098% slower than Chromium | 1000% slower than Firefox |
| dom-create | 65 ms | 6 ms | 6 ms | 1021% slower than Chromium | 983% slower than Firefox |
| js-json | 101 ms | 13 ms | 17 ms | 702% slower than Chromium | 494% slower than Firefox |
| dom-query | 115 ms | 15 ms | 12 ms | 688% slower than Chromium | 858% slower than Firefox |
| js-calls | 10 ms | 1 ms | 3 ms | 614% slower than Chromium | 233% slower than Firefox |
| js-loop | 428 ms | 65 ms | 38 ms | 560% slower than Chromium | 1026% slower than Firefox |
| css-plain | 147 ms | 26 ms | 37 ms | 474% slower than Chromium | 299% slower than Firefox |
| js-array-sort | 112 ms | 21 ms | 9 ms | 436% slower than Chromium | 1144% slower than Firefox |
| layout-table | 65 ms | 26 ms | 40 ms | 149% slower than Chromium | 62% slower than Firefox |
| layout-grid | 58 ms | 25 ms | 36 ms | 135% slower than Chromium | 61% slower than Firefox |
| js-strings | 39 ms | 17 ms | 15 ms | 134% slower than Chromium | 160% slower than Firefox |
| css-box-shadow | 61 ms | 27 ms | 38 ms | 122% slower than Chromium | 60% slower than Firefox |
| layout-flex | 50 ms | 23 ms | 37 ms | 120% slower than Chromium | 35% slower than Firefox |
| layout-inline-block | 49 ms | 23 ms | 34 ms | 113% slower than Chromium | 42% slower than Firefox |
| layout-block | 44 ms | 21 ms | 38 ms | 110% slower than Chromium | 15% slower than Firefox |
| css-text-shadow | 48 ms | 23 ms | 39 ms | 105% slower than Chromium | 23% slower than Firefox |
| css-gradient | 44 ms | 22 ms | 37 ms | 103% slower than Chromium | 20% slower than Firefox |
| css-selectors | 69 ms | 37 ms | 40 ms | 86% slower than Chromium | 74% slower than Firefox |
| css-filter-blur | 45 ms | 25 ms | 42 ms | 83% slower than Chromium | 6% slower than Firefox |
| css-border-radius | 44 ms | 24 ms | 35 ms | 80% slower than Chromium | 26% slower than Firefox |
| css-position-sticky | 44 ms | 26 ms | 39 ms | 74% slower than Chromium | 14% slower than Firefox |
| css-opacity | 44 ms | 26 ms | 36 ms | 70% slower than Chromium | 24% slower than Firefox |
| css-transform | 42 ms | 26 ms | 38 ms | 59% slower than Chromium | 11% slower than Firefox |
| dom-style-reflow | 38 ms | 25 ms | 10 ms | 53% slower than Chromium | 280% slower than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| js.turn | 20,820 ms |
| net.headers | 14,901 ms |
| frame | 10,425 ms |
| js.script | 5,884 ms |
| net.body | 2,071 ms |
| layout | 625 ms |
| style | 600 ms |
| text | 369 ms |
| construct | 170 ms |
| parse | 128 ms |
| media.decode.video | 6 ms |
| media.decode.audio | 1 ms |

<details><summary>example: 114 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 92 ms, summed 92 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 92 ms | 2 |
| frame | 24 ms | 6 |
| text | 4 ms | 10 |
| construct | 2 ms | 12 |
| style | 2 ms | 13 |
| js.turn | 1 ms | 8 |
| layout | 1 ms | 13 |
| js.script | 0 ms | 1 |
| parse | 0 ms | 1 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 79 ms | 0 ms | https://example.com/ |
| net.headers | 13 ms | 80 ms | https://example.com/s.js |
| frame | 8 ms | 115 ms |  |
| frame | 5 ms | 84 ms |  |
| frame | 4 ms | 123 ms |  |
| frame | 4 ms | 127 ms |  |
| frame | 2 ms | 11 ms |  |
| frame | 2 ms | 89 ms |  |
| text | 2 ms | 116 ms |  |
| construct | 1 ms | 1 ms |  |
| text | 1 ms | 3 ms |  |
| text | 1 ms | 84 ms |  |
| style | 1 ms | -2 ms |  |
| parse | 0 ms | 80 ms | https://example.com/ |
| js.turn | 0 ms | 114 ms | https://example.com/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 9 | 0 ms |
| __insert | 9 | 0 ms |
| __query | 10 | 0 ms |
| __tag | 36 | 0 ms |
| __root | 11 | 0 ms |
| __kind | 15 | 0 ms |
| __children | 5 | 0 ms |
| __document | 1 | 0 ms |
| __create | 2 | 0 ms |
| __connected | 9 | 0 ms |
| __sibling | 6 | 0 ms |
| __setAttr | 1 | 0 ms |
| __parent | 6 | 0 ms |
| __queryOne | 1 | 0 ms |
| __getAttr | 1 | 0 ms |
| __child | 3 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 2,500 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 726 ms, summed 3,270 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 2,840 ms | 108 |
| js.turn | 1,889 ms | 167 |
| js.script | 904 ms | 6 |
| frame | 458 ms | 61 |
| net.body | 430 ms | 108 |
| style | 76 ms | 109 |
| layout | 30 ms | 110 |
| text | 20 ms | 75 |
| construct | 13 ms | 110 |
| parse | 12 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 599 ms | 546 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 599 ms | 546 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 378 ms | 1,331 ms | timer |
| js.turn | 294 ms | 1,812 ms | timer |
| js.turn | 289 ms | 242 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 289 ms | 242 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| frame | 96 ms | 1,232 ms |  |
| net.headers | 90 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| js.turn | 82 ms | 1,146 ms | __loaded |
| net.headers | 79 ms | 100 ms | https://github.githubassets.com/assets/primer-react-brand-css.8a0eee65c81a9278.module.css |
| net.headers | 76 ms | 98 ms | https://github.githubassets.com/assets/app-runtime.ed000b05f7a16311.module.css |
| net.headers | 75 ms | 104 ms | https://avatars.githubusercontent.com/u/56775178?s=60&v=4 |
| net.headers | 75 ms | 97 ms | https://github.githubassets.com/assets/light-8a97673f00e497fa.css |
| net.headers | 74 ms | 101 ms | https://github.githubassets.com/assets/changelog-f3cfe2d3a6b4818b.webp |
| net.headers | 73 ms | 103 ms | https://github.githubassets.com/assets/81758.7390f6bcb74958e3.module.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 35947 | 65 ms |
| __parent | 55051 | 46 ms |
| __query | 543 | 45 ms |
| __getAttr | 14209 | 18 ms |
| __root | 19203 | 16 ms |
| __tag | 8515 | 8 ms |
| __queryOne | 496 | 7 ms |
| __cookieSet | 3 | 7 ms |
| __setAttr | 2089 | 6 ms |
| __rect | 74 | 3 ms |
| __insert | 784 | 3 ms |
| __kind | 3036 | 2 ms |
| __connected | 2111 | 2 ms |
| __create | 740 | 2 ms |
| __url | 259 | 2 ms |
| __children | 854 | 1 ms |
| __namespace | 949 | 1 ms |
| __setHtml | 16 | 1 ms |
| __getText | 656 | 1 ms |
| __child | 693 | 1 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 944 ms</summary>

74 requests, 3,501 KiB decoded, up to 27 at once; network busy 205 ms, summed 1,128 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 4,486 ms | 308 |
| js.turn | 1,159 ms | 755 |
| net.headers | 1,028 ms | 74 |
| js.script | 144 ms | 35 |
| style | 116 ms | 621 |
| net.body | 100 ms | 74 |
| layout | 99 ms | 621 |
| construct | 28 ms | 621 |
| text | 15 ms | 457 |
| parse | 10 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 381 ms | 524 ms | timer |
| js.turn | 157 ms | 1,686 ms | timer |
| js.turn | 149 ms | 328 ms | timer |
| net.headers | 75 ms | 0 ms | https://duckduckgo.com/ |
| frame | 55 ms | 909 ms |  |
| js.script | 35 ms | 188 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| js.turn | 34 ms | 189 ms | https://duckduckgo.com/ |
| net.headers | 27 ms | 93 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/1jwmc8_yq71s-.js |
| net.headers | 26 ms | 93 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/0oekt81zrw_hd.js |
| net.headers | 26 ms | 93 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/1hw13uxi8czao.js |
| net.headers | 26 ms | 93 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/07kn9ek3n9kxe.js |
| net.headers | 26 ms | 92 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2v4xsp43szarr.js |
| net.headers | 26 ms | 92 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/iNjP32Eapdc1ogYurrvFA/_clientMiddlewareManifest. |
| net.headers | 26 ms | 92 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2okbg92wcq8hn.js |
| net.headers | 25 ms | 92 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/0432-1z4_z0y4.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 4406 | 245 ms |
| __runScript | 4 | 71 ms |
| __setAttr | 5122 | 36 ms |
| __matches | 4412 | 25 ms |
| __root | 9744 | 17 ms |
| __parent | 14361 | 14 ms |
| __getAttr | 5987 | 11 ms |
| __tag | 7205 | 7 ms |
| __create | 1666 | 4 ms |
| __insert | 1693 | 4 ms |
| __url | 713 | 3 ms |
| __kind | 2287 | 2 ms |
| __connected | 1737 | 2 ms |
| __computed | 24 | 2 ms |
| __namespace | 1143 | 1 ms |
| __rect | 18 | 1 ms |
| __queryOne | 136 | 1 ms |
| __outer | 318 | 1 ms |
| __text | 201 | 0 ms |
| __getText | 76 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 1,460 ms</summary>

18 requests, 3,898 KiB decoded, up to 8 at once; network busy 621 ms, summed 937 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 997 ms | 82 |
| net.headers | 697 ms | 18 |
| js.script | 317 ms | 18 |
| net.body | 240 ms | 18 |
| frame | 112 ms | 23 |
| style | 21 ms | 58 |
| parse | 9 ms | 1 |
| layout | 8 ms | 59 |
| construct | 5 ms | 59 |
| text | 4 ms | 41 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 432 ms | 933 ms | timer |
| js.script | 253 ms | 492 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 248 ms | 497 ms | https://www.google.com/ |
| js.turn | 165 ms | 753 ms | timer |
| net.headers | 158 ms | 0 ms | https://www.google.com/ |
| net.body | 131 ms | 274 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.headers | 95 ms | 179 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 58 ms | 1,403 ms | response |
| net.headers | 54 ms | 177 ms | https://fonts.gstatic.com/s/googlesans/v29/4UaGrENHsxJlGDuGo1OIlL3Owp4.woff2 |
| net.headers | 54 ms | 172 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| js.script | 46 ms | 441 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.turn | 44 ms | 442 ms | https://www.google.com/ |
| net.headers | 39 ms | 982 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 35 ms | 177 ms | https://fonts.gstatic.com/l/font?kit=Yq6P-KqIXTD0t4D9z1ESnKM3-HpFabt0B9NCbApLdGkN-Le66x_YHo73OOwmFCzY9mNlm3ynx |
| net.headers | 34 ms | 179 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 271 ms |
| __computed | 147 | 13 ms |
| __getAttr | 10129 | 12 ms |
| __query | 448 | 10 ms |
| __parent | 9870 | 8 ms |
| __insert | 32 | 4 ms |
| __matches | 648 | 2 ms |
| __url | 219 | 2 ms |
| __setHtml | 10 | 1 ms |
| __setAttr | 190 | 1 ms |
| __rect | 93 | 1 ms |
| __queryOne | 138 | 1 ms |
| __root | 1094 | 1 ms |
| __tag | 866 | 1 ms |
| __connected | 631 | 1 ms |
| __kind | 497 | 0 ms |
| __setText | 2 | 0 ms |
| __namespace | 274 | 0 ms |
| __removeAttr | 102 | 0 ms |
| __create | 36 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,324 ms</summary>

6 requests, 986 KiB decoded, up to 3 at once; network busy 251 ms, summed 312 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| js.turn | 293 ms | 41 |
| net.headers | 258 ms | 6 |
| frame | 62 ms | 15 |
| net.body | 54 ms | 6 |
| js.script | 52 ms | 2 |
| text | 2 ms | 20 |
| construct | 2 ms | 27 |
| style | 2 ms | 29 |
| layout | 2 ms | 29 |
| parse | 1 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 191 ms | 3,210 ms | timer |
| net.headers | 85 ms | 1 ms | https://stringmanolo.qzz.io/ |
| net.headers | 70 ms | 3,211 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| js.script | 52 ms | 158 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.turn | 52 ms | 158 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.body | 44 ms | 3,281 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 38 ms | 88 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.turn | 28 ms | 3,407 ms | timer |
| net.headers | 25 ms | 87 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| net.headers | 25 ms | 113 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| js.turn | 15 ms | 214 ms | timer |
| net.headers | 14 ms | 113 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| frame | 11 ms | 229 ms |  |
| net.body | 10 ms | 126 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| frame | 6 ms | 249 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 182 ms |
| __cookieSet | 5 | 2 ms |
| __setAttr | 258 | 1 ms |
| __getAttr | 529 | 1 ms |
| __setText | 55 | 1 ms |
| __url | 84 | 0 ms |
| __tag | 400 | 0 ms |
| __query | 43 | 0 ms |
| __root | 366 | 0 ms |
| __insert | 97 | 0 ms |
| __matches | 53 | 0 ms |
| __create | 96 | 0 ms |
| __parent | 261 | 0 ms |
| __queryOne | 23 | 0 ms |
| __kind | 173 | 0 ms |
| __children | 110 | 0 ms |
| __connected | 103 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __namespace | 19 | 0 ms |
| __child | 52 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 547 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 350 ms, summed 364 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.script | 420 ms | 4 |
| js.turn | 367 ms | 434 |
| net.headers | 348 ms | 18 |
| frame | 22 ms | 4 |
| net.body | 16 ms | 18 |
| text | 4 ms | 11 |
| style | 3 ms | 11 |
| construct | 3 ms | 11 |
| parse | 3 ms | 1 |
| layout | 2 ms | 11 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 418 ms | 127 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 300 ms | 127 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 118 ms | 427 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 89 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 25 ms | 240 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| frame | 10 ms | 552 ms |  |
| net.headers | 10 ms | 92 ms | https://stringmanolo.github.io/KyaniteChat/invite.js |
| net.headers | 9 ms | 155 ms | https://stringmanolo.github.io/KyaniteChat/modules/vault.js |
| net.headers | 9 ms | 204 ms | https://stringmanolo.github.io/KyaniteChat/modules/onion-transport.js |
| net.headers | 8 ms | 269 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| net.headers | 8 ms | 232 ms | https://stringmanolo.github.io/KyaniteChat/modules/sas.js |
| net.headers | 8 ms | 415 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 8 ms | 175 ms | https://stringmanolo.github.io/KyaniteChat/i18n.js |
| net.headers | 8 ms | 92 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 8 ms | 214 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-torrent.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 8,632 ms |
| __query | 20545 | 84 ms |
| __getAttr | 37764 | 48 ms |
| __getText | 9665 | 13 ms |
| __matches | 1884 | 9 ms |
| __root | 2723 | 6 ms |
| __rect | 9 | 4 ms |
| __computed | 1 | 2 ms |
| __parent | 2208 | 2 ms |
| __setText | 349 | 1 ms |
| __children | 911 | 1 ms |
| __setHtml | 25 | 1 ms |
| __tag | 867 | 1 ms |
| __queryOne | 113 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __wasmSpan | 422 | 1 ms |
| __crypto | 15 | 1 ms |
| __kind | 745 | 1 ms |
| __setAttr | 210 | 1 ms |
| __create | 149 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 4,265 ms</summary>

73 requests, 7,141 KiB decoded, up to 39 at once; network busy 2,087 ms, summed 4,436 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| js.turn | 4,512 ms | 1583 |
| net.headers | 4,047 ms | 73 |
| frame | 3,228 ms | 1035 |
| js.script | 1,231 ms | 23 |
| net.body | 389 ms | 73 |
| layout | 129 ms | 2079 |
| style | 120 ms | 2079 |
| construct | 26 ms | 2079 |
| text | 14 ms | 1081 |
| parse | 11 ms | 1 |
| media.decode.video | 6 ms | 2 |
| media.decode.audio | 1 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 953 ms | 3,544 ms | timer |
| js.turn | 933 ms | 2,599 ms | response |
| js.turn | 686 ms | 488 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 686 ms | 488 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| js.turn | 550 ms | 4,502 ms | timer |
| net.headers | 417 ms | 714 ms | https://sync.sparteo.com/crossfire.js |
| js.turn | 406 ms | 1,506 ms | __loaded |
| net.headers | 405 ms | 3,546 ms | https://sonar.viously.com/6607494990326/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 357 ms | 3,166 ms | https://cdn.viously.com/js/sdk/boot.js |
| js.script | 211 ms | 274 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| js.turn | 211 ms | 274 ms | https://www.w3schools.com/html/html5_video.asp |
| net.body | 202 ms | 3,951 ms | https://sonar.viously.com/6607494990326/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 154 ms | 0 ms | https://www.w3schools.com/html/html5_video.asp |
| js.turn | 137 ms | 1,174 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 137 ms | 1,174 ms | https://www.w3schools.com/html/html5_video.asp#inline-6 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 2,313 ms |
| __query | 4321 | 749 ms |
| __parent | 173901 | 134 ms |
| __child | 151581 | 134 ms |
| __sibling | 128552 | 117 ms |
| __tag | 70626 | 65 ms |
| __namespace | 63030 | 64 ms |
| __children | 5607 | 44 ms |
| __matches | 4265 | 33 ms |
| __root | 23435 | 32 ms |
| __rect | 376 | 29 ms |
| __getAttr | 21658 | 28 ms |
| __queryOne | 396 | 17 ms |
| __utf8Decode | 6 | 13 ms |
| __url | 2581 | 10 ms |
| __setHtml | 227 | 9 ms |
| __setAttr | 2899 | 7 ms |
| __attrNames | 4248 | 7 ms |
| __kind | 8652 | 7 ms |
| __create | 1973 | 4 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 9,986 ms</summary>

132 requests, 21,853 KiB decoded, up to 42 at once; network busy 1,488 ms, summed 6,212 ms; protocols {'HTTP/2.0': 132}.

| step | total | times |
|---|---|---|
| js.turn | 10,548 ms | 781 |
| net.headers | 5,382 ms | 132 |
| js.script | 1,770 ms | 47 |
| frame | 1,216 ms | 165 |
| net.body | 830 ms | 132 |
| style | 181 ms | 469 |
| layout | 118 ms | 543 |
| construct | 28 ms | 544 |
| text | 24 ms | 365 |
| parse | 5 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,874 ms | 3,511 ms | timer |
| js.script | 1,116 ms | 1,443 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 1,112 ms | 1,447 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 908 ms | 8,904 ms | response |
| js.turn | 742 ms | 8,161 ms | response |
| net.body | 531 ms | 201 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 428 ms | 5,473 ms | timer |
| js.turn | 380 ms | 10,072 ms | response |
| js.turn | 374 ms | 6,044 ms | response |
| js.script | 353 ms | 967 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 345 ms | 975 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 306 ms | 7,850 ms | timer |
| js.turn | 261 ms | 3,243 ms | timer |
| js.turn | 241 ms | 2,763 ms | timer |
| net.headers | 201 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 7057 | 2,188 ms |
| __runScript | 9 | 1,286 ms |
| __rect | 2152 | 188 ms |
| __parent | 125446 | 111 ms |
| __tag | 105151 | 110 ms |
| __getAttr | 70940 | 100 ms |
| __namespace | 60709 | 68 ms |
| __setAttr | 14177 | 65 ms |
| __matches | 19372 | 48 ms |
| __insert | 10836 | 39 ms |
| __sibling | 37693 | 36 ms |
| __connected | 37288 | 35 ms |
| __root | 29435 | 30 ms |
| __setHtml | 400 | 24 ms |
| __create | 5588 | 21 ms |
| __child | 20082 | 21 ms |
| __kind | 16629 | 16 ms |
| __computed | 911 | 15 ms |
| __removeAttr | 4583 | 10 ms |
| __utf8Decode | 371 | 8 ms |

missing APIs the scripts mention: document.createElement('div').showPopover, globalThis.EventSource, globalThis.WebGLRenderingContext, navigator.mediaCapabilities, navigator.mediaSession, navigator.serviceWorker

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | without debug | None | None | n/a | True |

### Errors

| site | errors | distinct | in Chromium | in Firefox |
|---|---|---|---|---|
| google | 2 | 2 | 0 | 0 |
| w3schools-video | 2 | 2 | 708 | 240 |

<details><summary>google</summary>

```
1 x [js error] TypeError: cannot read property 'insertRule' of undefined
1 x [js error] TypeError: cannot read property 'getBoundingClientRect' of null
```
</details>

<details><summary>w3schools-video</summary>

```
1 x [js error] [FastCMP] EU CMP bootstrap wait failed: CMP status is in an error state.
1 x media: no sound, no sound device (waveOut error N)
```
</details>

## Compression speed (codecs-linux-arm64)

The same decoder libraries the browser uses, on 4 MiB of HTML-like text. Requests are not compressed by any browser tested.

```
gzip compress          55.5 ms      68 MB/s  result 427112 bytes
gzip decompress         7.1 ms     535 MB/s  result 3776065 bytes
brotli compress        67.0 ms      56 MB/s  result 277731 bytes
brotli decompress       3.3 ms    1151 MB/s  result 3776065 bytes
```

## Compression speed (codecs-linux)

The same decoder libraries the browser uses, on 4 MiB of HTML-like text. Requests are not compressed by any browser tested.

```
gzip compress          69.9 ms      54 MB/s  result 427112 bytes
gzip decompress         4.9 ms     767 MB/s  result 3776065 bytes
brotli compress        67.4 ms      56 MB/s  result 277731 bytes
brotli decompress       3.7 ms    1020 MB/s  result 3776065 bytes
```

