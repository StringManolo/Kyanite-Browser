# Kyanite Browser: performance and errors

A load is complete at the last network or script activity before 4 s of quiet. Times are the median of the runs. Public sites change and CI machines vary, so compare trends and large gaps, not small differences.

Chromium and Firefox run on the Linux runner of the same architecture; for Windows and Android they are a reference from another machine, not a like for like comparison.
## Since the previous report

0 new errors, 0 gone.

| platform | site | before | now | change over 10% |
|---|---|---|---|---|
| android | example | 378 ms | 782 ms | +107% |
| android | github | 3,017 ms | 4,626 ms | +53% |
| android | duckduckgo | 1,196 ms | 1,811 ms | +51% |
| android | w3schools-video | 3,249 ms | 5,726 ms | +76% |
| android | css-plain | 146 ms | 232 ms | +59% |
| android | css-box-shadow | 161 ms | 302 ms | +88% |
| android | css-border-radius | 149 ms | 254 ms | +71% |
| android | css-gradient | 138 ms | 256 ms | +86% |
| android | css-opacity | 162 ms | 251 ms | +55% |
| android | css-transform | 168 ms | 280 ms | +67% |
| android | css-filter-blur | 143 ms | 289 ms | +102% |
| android | css-text-shadow | 178 ms | 241 ms | +35% |
| android | layout-block | 156 ms | 239 ms | +53% |
| android | layout-inline-block | 182 ms | 350 ms | +93% |
| android | layout-flex | 183 ms | 233 ms | +27% |
| android | layout-grid | 162 ms | 253 ms | +56% |
| android | layout-table | 169 ms | 351 ms | +108% |
| android | css-selectors | 208 ms | 287 ms | +38% |
| android | js-loop | 291 ms | 492 ms | +69% |
| android | js-calls | 170 ms | 295 ms | +73% |
| android | js-array-sort | 206 ms | 288 ms | +40% |
| android | js-strings | 156 ms | 297 ms | +90% |
| android | js-regex | 182 ms | 342 ms | +88% |
| android | js-json | 189 ms | 353 ms | +86% |
| android | dom-create | 235 ms | 416 ms | +77% |
| android | dom-query | 213 ms | 353 ms | +66% |
| android | dom-style-reflow | 172 ms | 346 ms | +102% |
| linux-arm64 | example | 58 ms | 134 ms | +133% |
| linux-arm64 | github | 1,836 ms | 2,858 ms | +56% |
| linux-arm64 | duckduckgo | 749 ms | 977 ms | +31% |
| linux-arm64 | google | 1,079 ms | 1,201 ms | +11% |
| linux-arm64 | kyanitechat | 236 ms | 607 ms | +157% |
| linux-arm64 | w3schools-video | 4,303 ms | 5,241 ms | +22% |
| linux | example | 113 ms | 92 ms | -18% |
| linux | duckduckgo | 991 ms | 1,160 ms | +17% |
| linux | kyanitechat | 428 ms | 2,406 ms | +462% |
| linux | css-plain | 38 ms | 42 ms | +13% |
| linux | css-box-shadow | 39 ms | 45 ms | +13% |
| linux | css-border-radius | 38 ms | 44 ms | +14% |
| linux | css-gradient | 38 ms | 43 ms | +12% |
| linux | css-opacity | 38 ms | 43 ms | +14% |
| linux | css-transform | 39 ms | 43 ms | +10% |
| linux | css-filter-blur | 38 ms | 42 ms | +12% |
| linux | css-text-shadow | 38 ms | 43 ms | +13% |
| linux | css-position-sticky | 38 ms | 43 ms | +13% |
| linux | layout-grid | 47 ms | 53 ms | +12% |
| linux | layout-table | 51 ms | 58 ms | +14% |
| linux | dom-create | 112 ms | 129 ms | +16% |
| windows | example | 114 ms | 100 ms | -12% |
| windows | github | 2,500 ms | 1,452 ms | -42% |
| windows | duckduckgo | 944 ms | 671 ms | -29% |
| windows | google | 1,460 ms | 999 ms | -32% |
| windows | kyanitechat | 547 ms | 239 ms | -56% |
| windows | youtube | 9,986 ms | 5,744 ms | -42% |
| windows | css-plain | 147 ms | 36 ms | -76% |
| windows | css-box-shadow | 61 ms | 43 ms | -29% |
| windows | css-border-radius | 44 ms | 35 ms | -20% |
| windows | css-gradient | 44 ms | 34 ms | -23% |
| windows | css-transform | 42 ms | 36 ms | -14% |
| windows | css-filter-blur | 45 ms | 34 ms | -26% |
| windows | css-text-shadow | 48 ms | 36 ms | -24% |
| windows | css-position-sticky | 44 ms | 38 ms | -16% |
| windows | layout-block | 44 ms | 37 ms | -16% |
| windows | layout-inline-block | 49 ms | 41 ms | -15% |
| windows | layout-flex | 50 ms | 43 ms | -14% |
| windows | layout-grid | 58 ms | 49 ms | -15% |
| windows | layout-table | 65 ms | 57 ms | -13% |
| windows | css-selectors | 69 ms | 60 ms | -13% |
| windows | js-loop | 464 ms | 391 ms | -16% |
| windows | js-calls | 47 ms | 39 ms | -17% |
| windows | js-array-sort | 150 ms | 125 ms | -17% |
| windows | js-strings | 78 ms | 60 ms | -23% |
| windows | js-regex | 159 ms | 120 ms | -25% |
| windows | js-json | 145 ms | 116 ms | -20% |
| windows | dom-create | 184 ms | 149 ms | -19% |
| windows | dom-query | 176 ms | 140 ms | -21% |
| windows | dom-style-reflow | 79 ms | 59 ms | -26% |


## android

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 730 ms | 782 ms | 93 ms | 87 ms | 740% slower than Chromium | 801% slower than Firefox | ok |
| github | 1,071 ms | 4,626 ms | 1,148 ms | 1,264 ms | 303% slower than Chromium | 266% slower than Firefox | ok |
| duckduckgo | 776 ms | 1,811 ms | 628 ms | 722 ms | 189% slower than Chromium | 151% slower than Firefox | ok |
| google | 686 ms | 737 ms | 1,267 ms | 1,329 ms | 72% faster than Chromium | 80% faster than Firefox | ok |
| stringmanolo | 781 ms | 4,561 ms | 3,328 ms | 3,399 ms | 37% slower than Chromium | 34% slower than Firefox | ok |
| kyanitechat | 718 ms | 2,145 ms | 731 ms | 845 ms | 194% slower than Chromium | 154% slower than Firefox | ok |
| w3schools-video | 822 ms | 5,726 ms | 45,130 ms | 45,093 ms | not comparable | not comparable | ok |
| youtube | 1,802 ms | 5,245 ms | 2,434 ms | 4,318 ms | 116% slower than Chromium | 21% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| layout-inline-block | 350 ms | 27 ms | 37 ms | 1183% slower than Chromium | 839% slower than Firefox |
| css-border-radius | 254 ms | 21 ms | 42 ms | 1092% slower than Chromium | 499% slower than Firefox |
| layout-table | 351 ms | 30 ms | 47 ms | 1078% slower than Chromium | 645% slower than Firefox |
| css-box-shadow | 302 ms | 32 ms | 40 ms | 856% slower than Chromium | 650% slower than Firefox |
| layout-grid | 253 ms | 26 ms | 45 ms | 853% slower than Chromium | 466% slower than Firefox |
| css-position-sticky | 231 ms | 24 ms | 40 ms | 842% slower than Chromium | 477% slower than Firefox |
| css-opacity | 251 ms | 28 ms | 45 ms | 809% slower than Chromium | 454% slower than Firefox |
| css-gradient | 256 ms | 28 ms | 39 ms | 805% slower than Chromium | 554% slower than Firefox |
| css-filter-blur | 289 ms | 32 ms | 40 ms | 804% slower than Chromium | 624% slower than Firefox |
| css-transform | 280 ms | 31 ms | 40 ms | 801% slower than Chromium | 606% slower than Firefox |
| dom-create | 71 ms | 8 ms | 7 ms | 788% slower than Chromium | 914% slower than Firefox |
| layout-block | 239 ms | 27 ms | 41 ms | 787% slower than Chromium | 482% slower than Firefox |
| layout-flex | 233 ms | 28 ms | 37 ms | 731% slower than Chromium | 531% slower than Firefox |
| css-selectors | 287 ms | 35 ms | 50 ms | 722% slower than Chromium | 476% slower than Firefox |
| js-regex | 87 ms | 11 ms | 16 ms | 713% slower than Chromium | 444% slower than Firefox |
| js-calls | 12 ms | 2 ms | 3 ms | 700% slower than Chromium | 300% slower than Firefox |
| css-text-shadow | 241 ms | 31 ms | 41 ms | 677% slower than Chromium | 493% slower than Firefox |
| css-plain | 232 ms | 37 ms | 46 ms | 525% slower than Chromium | 404% slower than Firefox |
| dom-query | 87 ms | 16 ms | 12 ms | 447% slower than Chromium | 625% slower than Firefox |
| js-json | 74 ms | 19 ms | 20 ms | 289% slower than Chromium | 270% slower than Firefox |
| js-loop | 252 ms | 83 ms | 35 ms | 205% slower than Chromium | 620% slower than Firefox |
| js-array-sort | 65 ms | 30 ms | 9 ms | 119% slower than Chromium | 622% slower than Firefox |
| js-strings | 27 ms | 15 ms | 15 ms | 78% slower than Chromium | 80% slower than Firefox |
| dom-style-reflow | 40 ms | 23 ms | 9 ms | 75% slower than Chromium | 344% slower than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| net.headers | 62,146 ms |
| frame | 26,208 ms |
| js.turn | 12,825 ms |
| js.script | 7,753 ms |
| net.body | 6,912 ms |
| layout | 547 ms |
| text | 512 ms |
| style | 471 ms |
| parse | 421 ms |
| construct | 165 ms |
| media.decode.video | 90 ms |
| media.decode.audio | 1 ms |

<details><summary>example: 782 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 636 ms, summed 636 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 636 ms | 2 |
| frame | 626 ms | 5 |
| parse | 51 ms | 1 |
| construct | 20 ms | 11 |
| text | 14 ms | 11 |
| style | 2 ms | 11 |
| js.turn | 2 ms | 7 |
| js.script | 2 ms | 1 |
| layout | 1 ms | 11 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 623 ms | 0 ms | https://example.com/ |
| frame | 370 ms | 265 ms |  |
| frame | 81 ms | 782 ms |  |
| frame | 78 ms | 863 ms |  |
| frame | 55 ms | 942 ms |  |
| parse | 51 ms | 635 ms | https://example.com/ |
| frame | 41 ms | 688 ms |  |
| construct | 17 ms | 2 ms |  |
| net.headers | 13 ms | 688 ms | https://example.com/s.js |
| text | 10 ms | 782 ms |  |
| text | 4 ms | 19 ms |  |
| construct | 3 ms | 689 ms |  |
| js.script | 2 ms | 780 ms | https://example.com/s.js |
| js.turn | 2 ms | 780 ms | https://example.com/ |
| style | 1 ms | -1 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 8 | 0 ms |
| __query | 9 | 0 ms |
| __insert | 9 | 0 ms |
| __root | 10 | 0 ms |
| __tag | 36 | 0 ms |
| __document | 1 | 0 ms |
| __create | 2 | 0 ms |
| __children | 5 | 0 ms |
| __connected | 9 | 0 ms |
| __kind | 15 | 0 ms |
| __queryOne | 1 | 0 ms |
| __setAttr | 1 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 4,626 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 2,649 ms, summed 13,719 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 12,324 ms | 108 |
| frame | 2,214 ms | 47 |
| js.turn | 1,480 ms | 146 |
| net.body | 1,395 ms | 108 |
| js.script | 779 ms | 6 |
| style | 124 ms | 94 |
| layout | 62 ms | 94 |
| parse | 24 ms | 1 |
| text | 15 ms | 87 |
| construct | 12 ms | 94 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 955 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| js.turn | 479 ms | 1,802 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 479 ms | 1,802 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| net.headers | 445 ms | 4,181 ms | https://avatars.githubusercontent.com/u/56775178?s=64&v=4 |
| net.headers | 346 ms | 995 ms | https://github.githubassets.com/assets/dark_high_contrast-a35cd2e5c78dec3e.css |
| net.headers | 345 ms | 996 ms | https://github.githubassets.com/assets/code-639d4a8523d29a91.css |
| net.headers | 338 ms | 996 ms | https://github.githubassets.com/assets/repository-54cf2be067d15251.css |
| net.headers | 337 ms | 1,000 ms | https://github.githubassets.com/assets/code-view.bba9de0cc81e71ba.module.css |
| net.headers | 330 ms | 995 ms | https://github.githubassets.com/assets/light-8a97673f00e497fa.css |
| net.headers | 327 ms | 1,013 ms | https://github.githubassets.com/assets/code-menu-91342f3f84416186.js |
| net.headers | 327 ms | 996 ms | https://github.githubassets.com/assets/app-runtime.ed000b05f7a16311.module.css |
| net.headers | 325 ms | 1,002 ms | https://github.githubassets.com/assets/copilot-200a1ebea10c78ed.webp |
| net.headers | 323 ms | 1,002 ms | https://github.githubassets.com/assets/34019.bd7879412e763660.module.css |
| net.headers | 322 ms | 1,002 ms | https://github.githubassets.com/assets/copilot-dark-16171b0d3080e70f.webp |
| net.headers | 321 ms | 1,002 ms | https://github.githubassets.com/assets/changelog-f3cfe2d3a6b4818b.webp |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 461 | 57 ms |
| __matches | 9299 | 19 ms |
| __parent | 27488 | 16 ms |
| __root | 17323 | 10 ms |
| __rect | 91 | 9 ms |
| __getAttr | 7230 | 8 ms |
| __queryOne | 271 | 8 ms |
| __tag | 8515 | 7 ms |
| __setAttr | 2089 | 6 ms |
| __insert | 784 | 3 ms |
| __create | 740 | 3 ms |
| __url | 264 | 3 ms |
| __kind | 3023 | 2 ms |
| __setHtml | 16 | 2 ms |
| __computed | 6 | 2 ms |
| __namespace | 949 | 1 ms |
| __cookieSet | 3 | 1 ms |
| __connected | 1661 | 1 ms |
| __clone | 23 | 1 ms |
| __child | 693 | 1 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 1,811 ms</summary>

68 requests, 3,415 KiB decoded, up to 23 at once; network busy 1,138 ms, summed 3,945 ms; protocols {'HTTP/2.0': 68}.

| step | total | times |
|---|---|---|
| net.headers | 3,075 ms | 68 |
| frame | 2,463 ms | 43 |
| js.turn | 1,152 ms | 170 |
| net.body | 870 ms | 68 |
| js.script | 107 ms | 32 |
| style | 16 ms | 102 |
| parse | 15 ms | 1 |
| layout | 12 ms | 102 |
| text | 6 ms | 69 |
| construct | 4 ms | 102 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 677 ms | 11 ms | https://duckduckgo.com/ |
| js.turn | 384 ms | 1,423 ms | timer |
| js.turn | 326 ms | 1,032 ms | timer |
| js.turn | 124 ms | 3,864 ms | timer |
| net.body | 69 ms | 768 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Bold.woff2 |
| frame | 68 ms | 3,540 ms |  |
| frame | 66 ms | 161 ms |  |
| frame | 66 ms | 2,670 ms |  |
| frame | 65 ms | 2,473 ms |  |
| frame | 65 ms | 1,872 ms |  |
| net.body | 64 ms | 768 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Medium.woff2 |
| frame | 63 ms | 227 ms |  |
| frame | 62 ms | 3,055 ms |  |
| frame | 62 ms | 3,801 ms |  |
| frame | 61 ms | 2,988 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 9 | 259 ms |
| __query | 243 | 18 ms |
| __setAttr | 4616 | 10 ms |
| __root | 6036 | 6 ms |
| __create | 1832 | 6 ms |
| __tag | 7929 | 6 ms |
| __computed | 39 | 6 ms |
| __parent | 9032 | 5 ms |
| __insert | 1866 | 5 ms |
| __getAttr | 4506 | 5 ms |
| __url | 691 | 3 ms |
| __matches | 217 | 3 ms |
| __queryOne | 203 | 2 ms |
| __kind | 2480 | 2 ms |
| __namespace | 1255 | 2 ms |
| __connected | 1949 | 1 ms |
| __outer | 318 | 1 ms |
| __text | 205 | 0 ms |
| __getText | 73 | 0 ms |
| __children | 224 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 737 ms</summary>

4 requests, 522 KiB decoded, up to 2 at once; network busy 681 ms, summed 688 ms; protocols {'HTTP/2.0': 4}.

| step | total | times |
|---|---|---|
| frame | 4,250 ms | 126 |
| net.headers | 668 ms | 4 |
| js.turn | 157 ms | 375 |
| net.body | 20 ms | 4 |
| style | 8 ms | 255 |
| parse | 7 ms | 1 |
| layout | 6 ms | 255 |
| construct | 2 ms | 255 |
| js.script | 2 ms | 3 |
| text | 2 ms | 167 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 623 ms | 4 ms | https://www.google.com/ |
| js.turn | 115 ms | 687 ms | timer |
| frame | 62 ms | 152 ms |  |
| frame | 54 ms | 215 ms |  |
| frame | 45 ms | 3,812 ms |  |
| frame | 44 ms | 891 ms |  |
| frame | 44 ms | 3,036 ms |  |
| frame | 44 ms | 4,636 ms |  |
| frame | 43 ms | 3,436 ms |  |
| frame | 42 ms | 2,584 ms |  |
| frame | 41 ms | 1,670 ms |  |
| frame | 41 ms | 1,909 ms |  |
| frame | 41 ms | 2,275 ms |  |
| frame | 41 ms | 2,926 ms |  |
| frame | 40 ms | 4,524 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 102 ms |
| __query | 1686 | 20 ms |
| __matches | 1679 | 16 ms |
| __root | 1699 | 8 ms |
| __value | 556 | 2 ms |
| __insert | 11 | 0 ms |
| __computed | 1 | 0 ms |
| __rect | 1 | 0 ms |
| __getAttr | 73 | 0 ms |
| __url | 21 | 0 ms |
| __setAttr | 24 | 0 ms |
| __queryOne | 12 | 0 ms |
| __tag | 77 | 0 ms |
| __create | 13 | 0 ms |
| __kind | 41 | 0 ms |
| __storeSet | 7 | 0 ms |
| __parent | 18 | 0 ms |
| __document | 1 | 0 ms |
| __connected | 13 | 0 ms |
| __storeRemove | 4 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 4,561 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 1,484 ms, summed 1,672 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| net.headers | 1,629 ms | 6 |
| js.turn | 768 ms | 31 |
| frame | 594 ms | 15 |
| js.script | 48 ms | 2 |
| net.body | 43 ms | 6 |
| parse | 6 ms | 1 |
| style | 3 ms | 27 |
| layout | 2 ms | 27 |
| text | 2 ms | 23 |
| construct | 1 ms | 27 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 748 ms | 2 ms | https://stringmanolo.qzz.io/ |
| js.turn | 670 ms | 3,968 ms | timer |
| net.headers | 569 ms | 3,968 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 92 ms | 758 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 79 ms | 820 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 78 ms | 820 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| frame | 69 ms | 137 ms |  |
| frame | 66 ms | 206 ms |  |
| net.headers | 63 ms | 757 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| frame | 52 ms | 1,001 ms |  |
| js.script | 48 ms | 920 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.turn | 48 ms | 920 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| frame | 42 ms | 1,055 ms |  |
| frame | 40 ms | 4,638 ms |  |
| frame | 39 ms | 4,780 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 622 ms |
| __cookieSet | 5 | 5 ms |
| __setAttr | 258 | 2 ms |
| __getAttr | 529 | 1 ms |
| __url | 84 | 1 ms |
| __matches | 50 | 1 ms |
| __insert | 97 | 1 ms |
| __query | 40 | 0 ms |
| __setText | 55 | 0 ms |
| __root | 363 | 0 ms |
| __create | 96 | 0 ms |
| __tag | 400 | 0 ms |
| __parent | 261 | 0 ms |
| __queryOne | 23 | 0 ms |
| __children | 110 | 0 ms |
| __kind | 173 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __connected | 103 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 2,145 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 1,950 ms, summed 2,148 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| net.headers | 2,105 ms | 18 |
| js.turn | 1,368 ms | 491 |
| js.script | 1,357 ms | 4 |
| frame | 356 ms | 7 |
| net.body | 43 ms | 18 |
| parse | 12 ms | 1 |
| text | 9 ms | 12 |
| style | 4 ms | 13 |
| layout | 2 ms | 13 |
| construct | 1 ms | 13 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 1,355 ms | 789 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 1,281 ms | 789 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 657 ms | 2 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 187 ms | 1,757 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| net.headers | 133 ms | 1,619 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 118 ms | 796 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |
| net.headers | 107 ms | 1,266 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |
| net.headers | 105 ms | 1,156 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 103 ms | 964 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| net.headers | 85 ms | 1,418 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-torrent.js |
| net.headers | 83 ms | 1,071 ms | https://stringmanolo.github.io/KyaniteChat/i18n.js |
| net.headers | 82 ms | 670 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |
| frame | 78 ms | 2,146 ms |  |
| net.headers | 75 ms | 1,543 ms | https://stringmanolo.github.io/KyaniteChat/modules/sas.js |
| net.headers | 74 ms | 2,069 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 9,512 ms |
| __query | 21216 | 100 ms |
| __getAttr | 38984 | 43 ms |
| __matches | 1945 | 17 ms |
| __getText | 9970 | 11 ms |
| __root | 2780 | 10 ms |
| __rect | 8 | 4 ms |
| __setText | 348 | 4 ms |
| __computed | 1 | 4 ms |
| __queryOne | 110 | 2 ms |
| __wasmInstantiate | 7 | 1 ms |
| __parent | 2198 | 1 ms |
| __setHtml | 23 | 1 ms |
| __children | 903 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __crypto | 15 | 1 ms |
| __wasmSpan | 422 | 1 ms |
| __setAttr | 210 | 1 ms |
| __tag | 859 | 1 ms |
| __clone | 2 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 5,726 ms</summary>

68 requests, 6,660 KiB decoded, up to 35 at once; network busy 3,878 ms, summed 10,199 ms; protocols {'HTTP/2.0': 68}.

| step | total | times |
|---|---|---|
| net.headers | 9,832 ms | 68 |
| frame | 5,146 ms | 131 |
| js.turn | 4,020 ms | 412 |
| js.script | 3,174 ms | 23 |
| net.body | 368 ms | 68 |
| media.decode.video | 90 ms | 2 |
| style | 76 ms | 264 |
| layout | 41 ms | 264 |
| parse | 26 ms | 1 |
| text | 26 ms | 233 |
| construct | 13 ms | 264 |
| media.decode.audio | 1 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 2,722 ms | 1,304 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 2,722 ms | 1,304 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 1,080 ms | 1,305 ms | https://www.flashb.id/universal/55f786fc-6e0e-5368-ade6-451e5d54251d.js |
| net.headers | 865 ms | 2,617 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 756 ms | 2 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 535 ms | 3,489 ms | https://assets.sparteo.com/dependencies.js |
| js.turn | 332 ms | 5,398 ms | response |
| js.turn | 312 ms | 4,282 ms | __loaded |
| net.headers | 266 ms | 777 ms | https://www.w3schools.com/lib/topnav/adventure-app/images/screen-map.png |
| js.script | 193 ms | 1,108 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| js.turn | 193 ms | 1,108 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 176 ms | 792 ms | https://www.w3schools.com/lib/uic_prov.v1.5.6.js |
| frame | 157 ms | 909 ms |  |
| net.headers | 152 ms | 792 ms | https://www.w3schools.com/lib/w3schools_features.js?update=20261201 |
| net.headers | 152 ms | 792 ms | https://www.w3schools.com/adventure/pixel.js?v=20261217-1 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 11 | 2,608 ms |
| __query | 1012 | 230 ms |
| __child | 107017 | 68 ms |
| __sibling | 90465 | 58 ms |
| __parent | 115913 | 56 ms |
| __rect | 323 | 48 ms |
| __namespace | 44950 | 34 ms |
| __tag | 51966 | 32 ms |
| __children | 4045 | 27 ms |
| __utf8Decode | 5 | 25 ms |
| __getAttr | 17242 | 19 ms |
| __queryOne | 344 | 17 ms |
| __matches | 924 | 12 ms |
| __root | 13843 | 11 ms |
| __url | 2559 | 10 ms |
| __setHtml | 220 | 10 ms |
| __setAttr | 2587 | 8 ms |
| __attrNames | 2982 | 5 ms |
| __kind | 8381 | 4 ms |
| __create | 1715 | 4 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 5,245 ms</summary>

159 requests, 13,009 KiB decoded, up to 101 at once; network busy 3,797 ms, summed 34,885 ms; protocols {'HTTP/2.0': 159}.

| step | total | times |
|---|---|---|
| net.headers | 30,814 ms | 159 |
| frame | 5,214 ms | 110 |
| net.body | 4,071 ms | 159 |
| js.turn | 3,132 ms | 416 |
| js.script | 1,552 ms | 28 |
| style | 122 ms | 429 |
| layout | 63 ms | 429 |
| construct | 24 ms | 429 |
| parse | 16 ms | 1 |
| text | 10 ms | 339 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 1,189 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.script | 978 ms | 2,399 ms | https://m.youtube.com/s/_/ytmweb/_/js/k=ytmweb.c3_base.en_US.8Y8pSGmIg28.2021.O/am=AAAAAAAAAwQACMD-AQ/d=1/excm |
| js.turn | 957 ms | 2,420 ms | https://m.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 560 ms | 3,476 ms | timer |
| net.headers | 548 ms | 3,488 ms | https://static.doubleclick.net/instream/ad_status.js |
| net.headers | 520 ms | 2,839 ms | https://www.google.com/js/th/iLfiYfjkdIQdGp_7TtfRuXwQcJWq2o3zpYxxhlDeC6w.js |
| net.body | 491 ms | 1,190 ms | https://m.youtube.com/watch?v=Q340lUPsjqk |
| net.headers | 365 ms | 2,299 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2tQCIhM907-0x.woff2 |
| net.headers | 358 ms | 2,299 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2vACIhM907-0x.woff2 |
| net.headers | 358 ms | 2,306 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2tQCIhM907-0x.woff2 |
| net.headers | 357 ms | 2,302 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2tQCIhM907-0x.woff2 |
| net.headers | 356 ms | 2,302 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2vACIhM907-0x.woff2 |
| net.headers | 354 ms | 2,306 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2vACIhM907-0x.woff2 |
| js.turn | 288 ms | 4,113 ms | timer |
| js.turn | 282 ms | 2,100 ms | https://m.youtube.com/watch?v=Q340lUPsjqk |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 10 | 1,240 ms |
| __query | 1179 | 43 ms |
| __rect | 400 | 33 ms |
| __setAttr | 2014 | 12 ms |
| __insert | 1331 | 11 ms |
| __create | 1064 | 10 ms |
| __matches | 1083 | 10 ms |
| __tag | 9067 | 7 ms |
| __getAttr | 4630 | 6 ms |
| __root | 1444 | 5 ms |
| __kind | 1640 | 4 ms |
| __namespace | 4601 | 4 ms |
| __setHtml | 37 | 2 ms |
| __computed | 231 | 2 ms |
| __connected | 2151 | 2 ms |
| __parent | 2201 | 2 ms |
| __url | 87 | 2 ms |
| __queryOne | 159 | 2 ms |
| __cookieSet | 3 | 1 ms |
| __removeAttr | 686 | 1 ms |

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
| w3schools-video | 1 | 1 | 1737 | 275 |

<details><summary>w3schools-video</summary>

```
1 x [js error] [FastCMP] EU CMP bootstrap wait failed: CMP status is in an error state.
```
</details>

## linux

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 60 ms | 92 ms | 93 ms | 87 ms | 1% faster than Chromium | 7% slower than Firefox | ok |
| github | 617 ms | 1,992 ms | 1,148 ms | 1,264 ms | 73% slower than Chromium | 58% slower than Firefox | ok |
| duckduckgo | 268 ms | 1,160 ms | 628 ms | 722 ms | 85% slower than Chromium | 61% slower than Firefox | CRASH |
| google | 119 ms | 948 ms | 1,267 ms | 1,329 ms | 34% faster than Chromium | 40% faster than Firefox | ok |
| stringmanolo | 98 ms | 3,254 ms | 3,328 ms | 3,399 ms | 2% faster than Chromium | 4% faster than Firefox | ok |
| kyanitechat | 250 ms | 2,406 ms | 731 ms | 845 ms | 229% slower than Chromium | 185% slower than Firefox | ok |
| w3schools-video | 187 ms | 4,816 ms | 45,130 ms | 45,093 ms | not comparable | not comparable | ok |
| youtube | 737 ms | 6,251 ms | 2,434 ms | 4,318 ms | 157% slower than Chromium | 45% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| js-regex | 80 ms | 11 ms | 16 ms | 648% slower than Chromium | 400% slower than Firefox |
| dom-create | 43 ms | 8 ms | 7 ms | 438% slower than Chromium | 514% slower than Firefox |
| dom-query | 73 ms | 16 ms | 12 ms | 359% slower than Chromium | 508% slower than Firefox |
| js-calls | 6 ms | 2 ms | 3 ms | 300% slower than Chromium | 100% slower than Firefox |
| js-json | 75 ms | 19 ms | 20 ms | 295% slower than Chromium | 275% slower than Firefox |
| js-loop | 256 ms | 83 ms | 35 ms | 210% slower than Chromium | 631% slower than Firefox |
| js-array-sort | 63 ms | 30 ms | 9 ms | 112% slower than Chromium | 600% slower than Firefox |
| css-border-radius | 44 ms | 21 ms | 42 ms | 104% slower than Chromium | 3% slower than Firefox |
| layout-grid | 53 ms | 26 ms | 45 ms | 99% slower than Chromium | 18% slower than Firefox |
| layout-table | 58 ms | 30 ms | 47 ms | 95% slower than Chromium | 24% slower than Firefox |
| css-position-sticky | 43 ms | 24 ms | 40 ms | 75% slower than Chromium | 7% slower than Firefox |
| css-selectors | 60 ms | 35 ms | 50 ms | 72% slower than Chromium | 20% slower than Firefox |
| js-strings | 26 ms | 15 ms | 15 ms | 71% slower than Chromium | 73% slower than Firefox |
| layout-flex | 45 ms | 28 ms | 37 ms | 60% slower than Chromium | 22% slower than Firefox |
| css-opacity | 43 ms | 28 ms | 45 ms | 57% slower than Chromium | 4% faster than Firefox |
| layout-block | 41 ms | 27 ms | 41 ms | 54% slower than Chromium | 1% slower than Firefox |
| layout-inline-block | 41 ms | 27 ms | 37 ms | 52% slower than Chromium | 11% slower than Firefox |
| css-gradient | 43 ms | 28 ms | 39 ms | 51% slower than Chromium | 9% slower than Firefox |
| css-box-shadow | 45 ms | 32 ms | 40 ms | 41% slower than Chromium | 11% slower than Firefox |
| css-text-shadow | 43 ms | 31 ms | 41 ms | 39% slower than Chromium | 6% slower than Firefox |
| css-transform | 43 ms | 31 ms | 40 ms | 37% slower than Chromium | 7% slower than Firefox |
| dom-style-reflow | 31 ms | 23 ms | 9 ms | 35% slower than Chromium | 244% slower than Firefox |
| css-filter-blur | 42 ms | 32 ms | 40 ms | 32% slower than Chromium | 6% slower than Firefox |
| css-plain | 42 ms | 37 ms | 46 ms | 14% slower than Chromium | 9% faster than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| net.headers | 22,457 ms |
| js.turn | 16,227 ms |
| frame | 10,486 ms |
| js.script | 6,232 ms |
| net.body | 4,087 ms |
| layout | 736 ms |
| style | 600 ms |
| text | 584 ms |
| parse | 349 ms |
| construct | 202 ms |
| media.decode.video | 6 ms |
| media.decode.audio | 0 ms |

<details><summary>example: 92 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 68 ms, summed 68 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 68 ms | 2 |
| frame | 31 ms | 7 |
| parse | 9 ms | 1 |
| text | 4 ms | 10 |
| construct | 4 ms | 13 |
| style | 1 ms | 13 |
| js.turn | 1 ms | 7 |
| layout | 0 ms | 14 |
| js.script | 0 ms | 1 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 48 ms | 0 ms | https://example.com/ |
| net.headers | 20 ms | 57 ms | https://example.com/s.js |
| frame | 10 ms | 0 ms |  |
| parse | 9 ms | 48 ms | https://example.com/ |
| frame | 8 ms | 93 ms |  |
| construct | 4 ms | 0 ms |  |
| frame | 3 ms | 57 ms |  |
| frame | 3 ms | 101 ms |  |
| frame | 3 ms | 104 ms |  |
| text | 2 ms | 93 ms |  |
| frame | 2 ms | 13 ms |  |
| frame | 2 ms | 60 ms |  |
| text | 1 ms | 58 ms |  |
| text | 1 ms | 4 ms |  |
| js.turn | 0 ms | 92 ms | https://example.com/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 8 | 0 ms |
| __query | 9 | 0 ms |
| __insert | 9 | 0 ms |
| __tag | 36 | 0 ms |
| __root | 10 | 0 ms |
| __create | 2 | 0 ms |
| __kind | 15 | 0 ms |
| __children | 5 | 0 ms |
| __setAttr | 1 | 0 ms |
| __document | 1 | 0 ms |
| __connected | 9 | 0 ms |
| __queryOne | 1 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 1,992 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 915 ms, summed 2,417 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 1,398 ms | 108 |
| net.body | 1,020 ms | 108 |
| js.turn | 1,010 ms | 130 |
| js.script | 535 ms | 6 |
| frame | 348 ms | 54 |
| text | 74 ms | 61 |
| style | 42 ms | 93 |
| layout | 24 ms | 93 |
| parse | 18 ms | 1 |
| construct | 11 ms | 93 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 519 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| js.script | 322 ms | 948 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 322 ms | 948 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 198 ms | 735 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 198 ms | 735 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 177 ms | 1,542 ms | timer |
| js.turn | 165 ms | 1,362 ms | timer |
| net.body | 100 ms | 519 ms | https://github.com/stringmanolo/kyanite-browser |
| net.headers | 85 ms | 633 ms | https://avatars.githubusercontent.com/u/56775178?s=60&v=4 |
| frame | 85 ms | 1,275 ms |  |
| net.body | 70 ms | 645 ms | https://github.githubassets.com/assets/github-ce3043acec3c407e.css |
| net.body | 68 ms | 644 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| net.body | 62 ms | 645 ms | https://github.githubassets.com/assets/universe-9af583553ea01049.webp |
| net.body | 59 ms | 644 ms | https://github.githubassets.com/assets/primer-react-css.504a90865dc6e2e0.module.css |
| net.body | 57 ms | 645 ms | https://github.githubassets.com/assets/copilot-dark-16171b0d3080e70f.webp |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 672 | 37 ms |
| __matches | 8642 | 12 ms |
| __parent | 26999 | 12 ms |
| __queryOne | 274 | 5 ms |
| __getAttr | 5641 | 4 ms |
| __tag | 5984 | 3 ms |
| __root | 5161 | 3 ms |
| __rect | 51 | 2 ms |
| __setAttr | 554 | 2 ms |
| __cookieSet | 3 | 1 ms |
| __url | 256 | 1 ms |
| __namespace | 1504 | 1 ms |
| __kind | 2246 | 1 ms |
| __computed | 4 | 1 ms |
| __child | 1166 | 1 ms |
| __sibling | 1250 | 1 ms |
| __insert | 202 | 1 ms |
| __create | 199 | 0 ms |
| __setText | 75 | 0 ms |
| __getText | 353 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 1,160 ms</summary>

74 requests, 3,492 KiB decoded, up to 30 at once; network busy 719 ms, summed 5,370 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 4,362 ms | 694 |
| net.headers | 4,137 ms | 74 |
| net.body | 1,234 ms | 74 |
| js.turn | 1,010 ms | 1197 |
| style | 229 ms | 1392 |
| layout | 216 ms | 1392 |
| js.script | 106 ms | 35 |
| text | 73 ms | 953 |
| construct | 65 ms | 1392 |
| parse | 15 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 242 ms | 559 ms | timer |
| js.turn | 238 ms | 829 ms | timer |
| net.headers | 198 ms | 0 ms | https://duckduckgo.com/ |
| js.turn | 100 ms | 1,429 ms | timer |
| net.headers | 79 ms | 252 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Medium.woff2 |
| net.headers | 79 ms | 252 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Regular.woff2 |
| net.headers | 79 ms | 252 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Regular.woff2 |
| net.headers | 79 ms | 252 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Bold.woff2 |
| net.headers | 79 ms | 252 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Medium.woff2 |
| net.headers | 79 ms | 252 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/0432-1z4_z0y4.js |
| net.headers | 79 ms | 252 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2okbg92wcq8hn.js |
| net.headers | 79 ms | 252 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/iNjP32Eapdc1ogYurrvFA/_ssgManifest.js |
| net.headers | 79 ms | 252 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/turbopack-0k602o5mrymuu.js |
| net.headers | 79 ms | 252 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/turbopack-0ht9niwa8qmvc.js |
| net.headers | 79 ms | 252 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/19cq-w-koedik.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 5331 | 346 ms |
| __runScript | 4 | 194 ms |
| __setAttr | 5413 | 37 ms |
| __matches | 5335 | 25 ms |
| __root | 10640 | 14 ms |
| __parent | 14854 | 11 ms |
| __getAttr | 6203 | 8 ms |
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

<details><summary>google: 948 ms</summary>

15 requests, 3,090 KiB decoded, up to 6 at once; network busy 337 ms, summed 558 ms; protocols {'HTTP/2.0': 15}.

| step | total | times |
|---|---|---|
| js.turn | 717 ms | 97 |
| net.headers | 438 ms | 15 |
| js.script | 227 ms | 16 |
| net.body | 120 ms | 15 |
| frame | 103 ms | 27 |
| parse | 15 ms | 1 |
| style | 13 ms | 59 |
| text | 10 ms | 36 |
| layout | 5 ms | 62 |
| construct | 2 ms | 62 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 312 ms | 565 ms | timer |
| js.script | 182 ms | 248 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 178 ms | 252 ms | https://www.google.com/ |
| js.turn | 120 ms | 435 ms | timer |
| net.headers | 90 ms | 0 ms | https://www.google.com/ |
| net.body | 56 ms | 128 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.headers | 52 ms | 111 ms | https://fonts.gstatic.com/s/googlesans/v29/4UaGrENHsxJlGDuGo1OIlL3Owp4.woff2 |
| net.headers | 45 ms | 110 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| net.headers | 43 ms | 130 ms | https://fonts.gstatic.com/s/e/notoemoji/17.0/2744/emoji.svg |
| net.headers | 42 ms | 115 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.turn | 40 ms | 910 ms | response |
| js.script | 34 ms | 211 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.turn | 33 ms | 212 ms | https://www.google.com/ |
| net.headers | 29 ms | 592 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 25 ms | 448 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 293 ms |
| __computed | 147 | 11 ms |
| __query | 378 | 9 ms |
| __getAttr | 8900 | 6 ms |
| __parent | 8454 | 4 ms |
| __insert | 31 | 4 ms |
| __rect | 93 | 3 ms |
| __queryOne | 133 | 1 ms |
| __matches | 458 | 1 ms |
| __setHtml | 10 | 1 ms |
| __url | 213 | 1 ms |
| __setAttr | 188 | 1 ms |
| __root | 946 | 1 ms |
| __tag | 857 | 0 ms |
| __setText | 2 | 0 ms |
| __connected | 566 | 0 ms |
| __kind | 493 | 0 ms |
| __namespace | 272 | 0 ms |
| __create | 35 | 0 ms |
| __removeAttr | 102 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,254 ms</summary>

6 requests, 986 KiB decoded, up to 3 at once; network busy 191 ms, summed 253 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| net.headers | 219 ms | 6 |
| js.turn | 187 ms | 43 |
| frame | 55 ms | 16 |
| js.script | 39 ms | 2 |
| net.body | 33 ms | 6 |
| text | 10 ms | 14 |
| parse | 9 ms | 1 |
| style | 2 ms | 28 |
| layout | 1 ms | 30 |
| construct | 1 ms | 27 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 120 ms | 3,196 ms | timer |
| net.headers | 69 ms | 0 ms | https://stringmanolo.qzz.io/ |
| net.headers | 52 ms | 78 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.turn | 39 ms | 156 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 39 ms | 156 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 37 ms | 3,196 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.body | 22 ms | 3,233 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 21 ms | 98 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| net.headers | 20 ms | 78 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| net.headers | 20 ms | 98 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| js.turn | 16 ms | 3,319 ms | timer |
| frame | 16 ms | 207 ms |  |
| net.body | 11 ms | 130 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| parse | 9 ms | 69 ms | https://stringmanolo.qzz.io/ |
| text | 8 ms | 208 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 102 ms |
| __setAttr | 258 | 1 ms |
| __cookieSet | 5 | 1 ms |
| __query | 49 | 0 ms |
| __getAttr | 529 | 0 ms |
| __setText | 55 | 0 ms |
| __matches | 59 | 0 ms |
| __insert | 97 | 0 ms |
| __url | 84 | 0 ms |
| __root | 372 | 0 ms |
| __tag | 400 | 0 ms |
| __create | 96 | 0 ms |
| __queryOne | 23 | 0 ms |
| __parent | 261 | 0 ms |
| __connected | 103 | 0 ms |
| __kind | 173 | 0 ms |
| __children | 110 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 2,406 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 2,264 ms, summed 2,586 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| net.headers | 2,563 ms | 18 |
| js.script | 1,836 ms | 4 |
| js.turn | 1,828 ms | 473 |
| frame | 23 ms | 7 |
| net.body | 23 ms | 18 |
| parse | 10 ms | 1 |
| text | 4 ms | 8 |
| style | 2 ms | 14 |
| construct | 2 ms | 14 |
| layout | 1 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 1,835 ms | 430 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 1,745 ms | 430 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 273 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 236 ms | 2,168 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 172 ms | 687 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| net.headers | 170 ms | 1,800 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 168 ms | 1,007 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 144 ms | 862 ms | https://stringmanolo.github.io/KyaniteChat/i18n.js |
| net.headers | 143 ms | 544 ms | https://stringmanolo.github.io/KyaniteChat/modules/vault.js |
| net.headers | 135 ms | 282 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |
| net.headers | 130 ms | 284 ms | https://stringmanolo.github.io/KyaniteChat/invite.js |
| net.headers | 130 ms | 1,295 ms | https://stringmanolo.github.io/KyaniteChat/modules/onion-transport.js |
| net.headers | 129 ms | 1,555 ms | https://stringmanolo.github.io/KyaniteChat/admin.js |
| net.headers | 127 ms | 1,426 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-torrent.js |
| net.headers | 116 ms | 1,179 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 10,221 ms |
| __query | 21007 | 84 ms |
| __getAttr | 38604 | 34 ms |
| __matches | 1926 | 15 ms |
| __getText | 9875 | 10 ms |
| __root | 2761 | 9 ms |
| __computed | 1 | 4 ms |
| __rect | 8 | 3 ms |
| __parent | 2198 | 1 ms |
| __setText | 348 | 1 ms |
| __queryOne | 110 | 1 ms |
| __children | 903 | 1 ms |
| __crypto | 15 | 1 ms |
| __setHtml | 23 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __tag | 859 | 0 ms |
| __wasmSpan | 422 | 0 ms |
| __setAttr | 210 | 0 ms |
| __kind | 738 | 0 ms |
| __setValue | 3 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 4,816 ms</summary>

73 requests, 7,135 KiB decoded, up to 38 at once; network busy 2,949 ms, summed 6,744 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| net.headers | 6,141 ms | 73 |
| js.turn | 4,432 ms | 1919 |
| frame | 3,269 ms | 1342 |
| js.script | 1,313 ms | 23 |
| net.body | 604 ms | 73 |
| layout | 143 ms | 2691 |
| style | 131 ms | 2691 |
| text | 71 ms | 1171 |
| construct | 33 ms | 2691 |
| parse | 17 ms | 1 |
| media.decode.video | 6 ms | 2 |
| media.decode.audio | 0 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,198 ms | 3,761 ms | timer |
| js.turn | 945 ms | 2,808 ms | response |
| js.turn | 877 ms | 499 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 877 ms | 499 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 594 ms | 3,763 ms | https://sonar.viously.com/9729843715140/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 592 ms | 726 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 551 ms | 3,189 ms | https://cdn.viously.com/js/sdk/boot.js |
| js.turn | 330 ms | 4,964 ms | timer |
| net.body | 305 ms | 4,357 ms | https://sonar.viously.com/9729843715140/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 268 ms | 1,622 ms | __loaded |
| js.script | 189 ms | 309 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| js.turn | 189 ms | 309 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 162 ms | 0 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 140 ms | 188 ms | https://www.w3schools.com/html/mov_bbb.mp4 |
| net.headers | 138 ms | 240 ms | https://www.w3schools.com/lib/fonts/freckle-face-v9-latin-regular.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 3,040 ms |
| __query | 4828 | 757 ms |
| __child | 151581 | 81 ms |
| __parent | 173901 | 72 ms |
| __sibling | 128552 | 70 ms |
| __rect | 376 | 56 ms |
| __namespace | 63030 | 40 ms |
| __tag | 72042 | 37 ms |
| __children | 5607 | 31 ms |
| __matches | 4772 | 27 ms |
| __root | 23942 | 23 ms |
| __queryOne | 396 | 19 ms |
| __getAttr | 22720 | 18 ms |
| __utf8Decode | 6 | 15 ms |
| __url | 2581 | 7 ms |
| __setHtml | 227 | 6 ms |
| __setAttr | 3607 | 5 ms |
| __attrNames | 4248 | 5 ms |
| __kind | 9360 | 4 ms |
| __create | 2681 | 4 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 6,251 ms</summary>

120 requests, 21,624 KiB decoded, up to 42 at once; network busy 1,401 ms, summed 8,523 ms; protocols {'HTTP/2.0': 120}.

| step | total | times |
|---|---|---|
| net.headers | 7,472 ms | 120 |
| js.turn | 6,375 ms | 1131 |
| frame | 1,552 ms | 250 |
| js.script | 1,512 ms | 47 |
| net.body | 1,050 ms | 120 |
| layout | 139 ms | 684 |
| style | 132 ms | 678 |
| text | 88 ms | 368 |
| construct | 47 ms | 684 |
| parse | 12 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,208 ms | 3,084 ms | timer |
| js.script | 951 ms | 1,343 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 948 ms | 1,346 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| net.body | 517 ms | 164 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 366 ms | 4,306 ms | timer |
| js.turn | 328 ms | 4,796 ms | response |
| js.script | 300 ms | 922 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 293 ms | 928 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 255 ms | 6,589 ms | response |
| js.turn | 192 ms | 2,854 ms | timer |
| js.turn | 185 ms | 2,450 ms | timer |
| net.headers | 164 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 164 ms | 6,015 ms | timer |
| js.turn | 164 ms | 6,190 ms | timer |
| net.body | 130 ms | 716 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 7512 | 1,844 ms |
| __runScript | 9 | 998 ms |
| __rect | 1710 | 182 ms |
| __tag | 75288 | 42 ms |
| __getAttr | 52454 | 40 ms |
| __parent | 81140 | 39 ms |
| __matches | 18240 | 37 ms |
| __setAttr | 9399 | 30 ms |
| __namespace | 42449 | 26 ms |
| __sibling | 33148 | 18 ms |
| __insert | 6888 | 16 ms |
| __setHtml | 299 | 16 ms |
| __root | 14961 | 15 ms |
| __computed | 537 | 15 ms |
| __connected | 22993 | 12 ms |
| __child | 17613 | 11 ms |
| __create | 3465 | 8 ms |
| __queryOne | 198 | 8 ms |
| __kind | 12329 | 6 ms |
| __utf8Decode | 261 | 6 ms |

missing APIs the scripts mention: document.createElement('div').showPopover, globalThis.EventSource, globalThis.WebGLRenderingContext, navigator.mediaCapabilities, navigator.mediaSession, navigator.serviceWorker

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | chromium | with debug | True | True | 21.3 | True |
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
| w3schools-video | 1 | 1 | 1737 | 275 |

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
| example | 99 ms | 134 ms | 120 ms | 124 ms | 12% slower than Chromium | 8% slower than Firefox | ok |
| github | 272 ms | 2,858 ms | 1,095 ms | 1,050 ms | 161% slower than Chromium | 172% slower than Firefox | ok |
| duckduckgo | 216 ms | 977 ms | 598 ms | 672 ms | 63% slower than Chromium | 45% slower than Firefox | ok |
| google | 178 ms | 1,201 ms | 1,362 ms | 1,432 ms | 13% faster than Chromium | 19% faster than Firefox | ok |
| stringmanolo | 124 ms | 3,347 ms | 3,419 ms | 3,490 ms | 2% faster than Chromium | 4% faster than Firefox | ok |
| kyanitechat | 100 ms | 607 ms | 300 ms | 319 ms | 102% slower than Chromium | 90% slower than Firefox | ok |
| w3schools-video | 235 ms | 5,241 ms | 44,896 ms | 45,067 ms | not comparable | not comparable | ok |
| youtube | 893 ms | 6,911 ms | 2,821 ms | 4,745 ms | 145% slower than Chromium | 46% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| js-regex | 89 ms | 9 ms | 15 ms | 923% slower than Chromium | 493% slower than Firefox |
| dom-query | 84 ms | 10 ms | 12 ms | 708% slower than Chromium | 600% slower than Firefox |
| js-loop | 307 ms | 40 ms | 32 ms | 662% slower than Chromium | 859% slower than Firefox |
| dom-create | 43 ms | 7 ms | 9 ms | 552% slower than Chromium | 378% slower than Firefox |
| js-json | 74 ms | 17 ms | 18 ms | 346% slower than Chromium | 311% slower than Firefox |
| js-array-sort | 72 ms | 26 ms | 9 ms | 182% slower than Chromium | 700% slower than Firefox |
| js-calls | 8 ms | 3 ms | 2 ms | 150% slower than Chromium | 300% slower than Firefox |
| js-strings | 27 ms | 16 ms | 11 ms | 72% slower than Chromium | 145% slower than Firefox |
| layout-grid | 52 ms | 31 ms | 48 ms | 68% slower than Chromium | 7% slower than Firefox |
| layout-table | 56 ms | 38 ms | 48 ms | 49% slower than Chromium | 15% slower than Firefox |
| layout-flex | 47 ms | 33 ms | 44 ms | 43% slower than Chromium | 8% slower than Firefox |
| layout-inline-block | 43 ms | 30 ms | 43 ms | 41% slower than Chromium | 0% slower than Firefox |
| css-opacity | 43 ms | 32 ms | 46 ms | 36% slower than Chromium | 7% faster than Firefox |
| css-gradient | 44 ms | 32 ms | 48 ms | 36% slower than Chromium | 9% faster than Firefox |
| css-filter-blur | 42 ms | 32 ms | 49 ms | 34% slower than Chromium | 16% faster than Firefox |
| css-border-radius | 42 ms | 32 ms | 48 ms | 31% slower than Chromium | 14% faster than Firefox |
| css-selectors | 58 ms | 45 ms | 49 ms | 31% slower than Chromium | 19% slower than Firefox |
| dom-style-reflow | 39 ms | 30 ms | 14 ms | 29% slower than Chromium | 179% slower than Firefox |
| css-transform | 42 ms | 33 ms | 52 ms | 27% slower than Chromium | 23% faster than Firefox |
| css-box-shadow | 44 ms | 35 ms | 46 ms | 26% slower than Chromium | 4% faster than Firefox |
| css-plain | 42 ms | 33 ms | 46 ms | 25% slower than Chromium | 9% faster than Firefox |
| layout-block | 42 ms | 34 ms | 42 ms | 24% slower than Chromium | 1% faster than Firefox |
| css-text-shadow | 43 ms | 38 ms | 46 ms | 14% slower than Chromium | 8% faster than Firefox |
| css-position-sticky | 42 ms | 40 ms | 45 ms | 4% slower than Chromium | 6% faster than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| net.headers | 22,381 ms |
| js.turn | 21,418 ms |
| frame | 10,118 ms |
| js.script | 6,052 ms |
| net.body | 3,958 ms |
| text | 662 ms |
| style | 632 ms |
| layout | 563 ms |
| parse | 378 ms |
| construct | 208 ms |
| media.decode.video | 8 ms |
| media.decode.audio | 0 ms |

<details><summary>example: 134 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 110 ms, summed 110 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 110 ms | 2 |
| frame | 22 ms | 7 |
| parse | 9 ms | 1 |
| text | 4 ms | 10 |
| style | 1 ms | 14 |
| construct | 1 ms | 13 |
| js.turn | 1 ms | 7 |
| layout | 0 ms | 14 |
| js.script | 0 ms | 1 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 86 ms | 0 ms | https://example.com/ |
| net.headers | 24 ms | 95 ms | https://example.com/s.js |
| parse | 9 ms | 86 ms | https://example.com/ |
| frame | 6 ms | 134 ms |  |
| frame | 4 ms | 0 ms |  |
| frame | 4 ms | 96 ms |  |
| frame | 3 ms | 141 ms |  |
| text | 3 ms | 135 ms |  |
| frame | 3 ms | 144 ms |  |
| frame | 2 ms | 100 ms |  |
| frame | 1 ms | 6 ms |  |
| text | 1 ms | 96 ms |  |
| construct | 1 ms | 0 ms |  |
| text | 1 ms | 1 ms |  |
| js.script | 0 ms | 134 ms | https://example.com/s.js |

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
| __queryOne | 1 | 0 ms |
| __document | 1 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 2,858 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 1,711 ms, summed 5,371 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 4,390 ms | 108 |
| js.turn | 2,104 ms | 129 |
| js.script | 1,250 ms | 6 |
| net.body | 981 ms | 108 |
| frame | 408 ms | 55 |
| text | 118 ms | 84 |
| style | 66 ms | 96 |
| layout | 23 ms | 96 |
| parse | 17 ms | 1 |
| construct | 14 ms | 96 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 899 ms | 861 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 899 ms | 861 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 494 ms | 1,830 ms | timer |
| js.script | 335 ms | 510 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 335 ms | 510 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| net.headers | 212 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| js.turn | 187 ms | 2,336 ms | timer |
| net.headers | 100 ms | 261 ms | https://github.githubassets.com/assets/light-8a97673f00e497fa.css |
| net.headers | 100 ms | 261 ms | https://github.githubassets.com/assets/dark-501a487bcb1eb636.css |
| net.headers | 100 ms | 261 ms | https://github.githubassets.com/assets/light_high_contrast-7a378cbb4cdfd17c.css |
| net.headers | 100 ms | 261 ms | https://github.githubassets.com/assets/dark_high_contrast-a35cd2e5c78dec3e.css |
| net.headers | 98 ms | 264 ms | https://github.githubassets.com/assets/34019.bd7879412e763660.module.css |
| net.headers | 98 ms | 264 ms | https://github.githubassets.com/assets/platform-025c223913033b6d.webp |
| net.headers | 97 ms | 264 ms | https://github.githubassets.com/assets/changelog-f3cfe2d3a6b4818b.webp |
| net.headers | 97 ms | 264 ms | https://github.githubassets.com/assets/changelog-dark-8aa733db00350e61.webp |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 440 | 46 ms |
| __matches | 9279 | 14 ms |
| __parent | 27488 | 14 ms |
| __root | 17303 | 9 ms |
| __queryOne | 271 | 7 ms |
| __getAttr | 7223 | 6 ms |
| __tag | 8515 | 6 ms |
| __setAttr | 2089 | 5 ms |
| __rect | 70 | 5 ms |
| __insert | 784 | 4 ms |
| __cookieSet | 3 | 2 ms |
| __create | 740 | 2 ms |
| __kind | 3023 | 2 ms |
| __url | 259 | 2 ms |
| __setHtml | 16 | 1 ms |
| __connected | 1661 | 1 ms |
| __computed | 4 | 1 ms |
| __namespace | 949 | 1 ms |
| __setText | 127 | 1 ms |
| __child | 693 | 1 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 977 ms</summary>

74 requests, 3,492 KiB decoded, up to 30 at once; network busy 492 ms, summed 3,373 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 4,326 ms | 570 |
| net.headers | 2,548 ms | 74 |
| js.turn | 1,003 ms | 1195 |
| net.body | 825 ms | 74 |
| style | 232 ms | 1144 |
| layout | 146 ms | 1144 |
| js.script | 108 ms | 35 |
| text | 81 ms | 944 |
| construct | 63 ms | 1144 |
| parse | 16 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 240 ms | 648 ms | timer |
| js.turn | 181 ms | 435 ms | timer |
| net.headers | 134 ms | 0 ms | https://duckduckgo.com/ |
| js.turn | 98 ms | 1,269 ms | timer |
| frame | 80 ms | 890 ms |  |
| text | 49 ms | 904 ms |  |
| net.headers | 48 ms | 196 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Medium.woff2 |
| net.headers | 48 ms | 196 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Regular.woff2 |
| net.headers | 48 ms | 196 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Bold.woff2 |
| net.headers | 48 ms | 196 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Medium.woff2 |
| net.headers | 48 ms | 196 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Bold.woff2 |
| net.headers | 48 ms | 196 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/1jwmc8_yq71s-.js |
| net.headers | 48 ms | 196 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/187szxdtjwt-d.js |
| net.headers | 48 ms | 196 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/1c4o-bgoenv2s.js |
| net.headers | 48 ms | 196 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/1hw13uxi8czao.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 5253 | 480 ms |
| __runScript | 4 | 134 ms |
| __setAttr | 5478 | 42 ms |
| __matches | 5257 | 37 ms |
| __root | 10562 | 18 ms |
| __parent | 15244 | 12 ms |
| __getAttr | 6333 | 9 ms |
| __tag | 7631 | 5 ms |
| __insert | 1679 | 4 ms |
| __create | 1715 | 4 ms |
| __url | 714 | 2 ms |
| __kind | 2330 | 2 ms |
| __computed | 24 | 1 ms |
| __connected | 1729 | 1 ms |
| __namespace | 1487 | 1 ms |
| __rect | 16 | 1 ms |
| __outer | 436 | 1 ms |
| __queryOne | 142 | 1 ms |
| __text | 197 | 0 ms |
| __getText | 77 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 1,201 ms</summary>

17 requests, 3,120 KiB decoded, up to 8 at once; network busy 578 ms, summed 935 ms; protocols {'HTTP/2.0': 17}.

| step | total | times |
|---|---|---|
| js.turn | 810 ms | 94 |
| net.headers | 668 ms | 17 |
| net.body | 267 ms | 17 |
| js.script | 225 ms | 18 |
| frame | 90 ms | 26 |
| style | 16 ms | 62 |
| parse | 15 ms | 1 |
| text | 13 ms | 40 |
| layout | 5 ms | 62 |
| construct | 3 ms | 62 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 360 ms | 746 ms | timer |
| js.script | 178 ms | 402 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 173 ms | 407 ms | https://www.google.com/ |
| js.turn | 149 ms | 586 ms | timer |
| net.body | 140 ms | 199 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.headers | 126 ms | 0 ms | https://www.google.com/ |
| net.headers | 81 ms | 160 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| net.headers | 60 ms | 160 ms | https://fonts.gstatic.com/s/googlesans/v29/4UaGrENHsxJlGDuGo1OIlL3Owp4.woff2 |
| js.turn | 57 ms | 1,145 ms | response |
| net.headers | 54 ms | 164 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| net.headers | 47 ms | 777 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 41 ms | 158 ms | https://www.google.com/xjs/_/ss/k=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAAAACAAAAAAAAAAAQAAAAAAAAAAAAAAAAA |
| net.headers | 34 ms | 164 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.headers | 34 ms | 598 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| js.script | 33 ms | 365 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 363 ms |
| __query | 445 | 12 ms |
| __computed | 147 | 11 ms |
| __getAttr | 10115 | 7 ms |
| __parent | 9843 | 5 ms |
| __insert | 31 | 4 ms |
| __rect | 93 | 3 ms |
| __matches | 644 | 2 ms |
| __queryOne | 137 | 2 ms |
| __setHtml | 10 | 1 ms |
| __url | 205 | 1 ms |
| __setAttr | 188 | 1 ms |
| __root | 1086 | 1 ms |
| __tag | 863 | 1 ms |
| __connected | 627 | 0 ms |
| __kind | 499 | 0 ms |
| __setText | 2 | 0 ms |
| __namespace | 272 | 0 ms |
| __create | 35 | 0 ms |
| __removeAttr | 102 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,347 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 295 ms, summed 394 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| net.headers | 335 ms | 6 |
| js.turn | 236 ms | 45 |
| net.body | 59 ms | 6 |
| frame | 56 ms | 16 |
| js.script | 38 ms | 2 |
| text | 12 ms | 20 |
| parse | 9 ms | 1 |
| style | 2 ms | 30 |
| layout | 1 ms | 30 |
| construct | 1 ms | 29 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 168 ms | 3,238 ms | timer |
| net.headers | 111 ms | 0 ms | https://stringmanolo.qzz.io/ |
| net.headers | 79 ms | 3,238 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 38 ms | 121 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.turn | 38 ms | 200 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 38 ms | 200 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 38 ms | 157 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 36 ms | 121 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| net.headers | 33 ms | 157 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| net.body | 30 ms | 3,317 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.body | 26 ms | 159 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| frame | 17 ms | 250 ms |  |
| js.turn | 17 ms | 3,410 ms | timer |
| text | 11 ms | 251 ms |  |
| parse | 9 ms | 112 ms | https://stringmanolo.qzz.io/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 190 ms |
| __cookieSet | 5 | 1 ms |
| __setAttr | 258 | 1 ms |
| __getAttr | 529 | 0 ms |
| __query | 44 | 0 ms |
| __setText | 55 | 0 ms |
| __url | 84 | 0 ms |
| __matches | 54 | 0 ms |
| __insert | 97 | 0 ms |
| __root | 367 | 0 ms |
| __tag | 400 | 0 ms |
| __create | 96 | 0 ms |
| __parent | 261 | 0 ms |
| __queryOne | 23 | 0 ms |
| __kind | 173 | 0 ms |
| __children | 110 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __connected | 103 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 607 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 459 ms, summed 538 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 4,614 ms | 446 |
| net.headers | 497 ms | 18 |
| js.script | 464 ms | 4 |
| net.body | 41 ms | 18 |
| frame | 28 ms | 8 |
| parse | 11 ms | 1 |
| text | 9 ms | 18 |
| style | 3 ms | 21 |
| construct | 2 ms | 21 |
| layout | 1 ms | 21 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 4,114 ms | 633 ms | __deliver |
| js.script | 463 ms | 143 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 424 ms | 143 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 85 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 40 ms | 273 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |
| net.headers | 32 ms | 567 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 32 ms | 559 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 26 ms | 314 ms | https://stringmanolo.github.io/KyaniteChat/modules/onion-transport.js |
| net.headers | 26 ms | 432 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| net.headers | 24 ms | 404 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 24 ms | 95 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |
| net.headers | 23 ms | 97 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 23 ms | 97 ms | https://stringmanolo.github.io/KyaniteChat/invite.js |
| net.headers | 22 ms | 248 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 21 ms | 341 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-torrent.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 8,184 ms |
| __query | 20842 | 98 ms |
| __getAttr | 38304 | 33 ms |
| __matches | 1911 | 14 ms |
| __getText | 9800 | 10 ms |
| __root | 2750 | 8 ms |
| __computed | 1 | 5 ms |
| __rect | 9 | 3 ms |
| __parent | 2208 | 1 ms |
| __setText | 349 | 1 ms |
| __queryOne | 113 | 1 ms |
| __setHtml | 25 | 1 ms |
| __children | 911 | 1 ms |
| __crypto | 15 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __tag | 867 | 0 ms |
| __wasmSpan | 422 | 0 ms |
| __setAttr | 210 | 0 ms |
| __kind | 745 | 0 ms |
| __wasmInstantiate | 7 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 5,241 ms</summary>

73 requests, 7,131 KiB decoded, up to 38 at once; network busy 3,208 ms, summed 7,316 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| net.headers | 6,735 ms | 73 |
| js.turn | 4,907 ms | 2032 |
| frame | 3,281 ms | 1440 |
| js.script | 1,478 ms | 23 |
| net.body | 581 ms | 73 |
| style | 133 ms | 2888 |
| layout | 105 ms | 2888 |
| text | 94 ms | 1416 |
| construct | 40 ms | 2888 |
| parse | 17 ms | 1 |
| media.decode.video | 8 ms | 2 |
| media.decode.audio | 0 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,264 ms | 4,127 ms | timer |
| js.turn | 1,015 ms | 3,101 ms | response |
| js.turn | 984 ms | 564 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 984 ms | 564 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 643 ms | 4,130 ms | https://sonar.viously.com/6277358300814/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 608 ms | 842 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 598 ms | 3,506 ms | https://cdn.viously.com/js/sdk/boot.js |
| js.turn | 360 ms | 5,396 ms | timer |
| net.body | 309 ms | 4,773 ms | https://sonar.viously.com/6277358300814/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 284 ms | 1,834 ms | __loaded |
| net.headers | 208 ms | 0 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 206 ms | 356 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| js.turn | 206 ms | 356 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 133 ms | 5,097 ms | https://cdn.viously.com/js/sdk/meta.js |
| net.headers | 111 ms | 235 ms | https://www.w3schools.com/html/mov_bbb.mp4 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 3,283 ms |
| __query | 5092 | 877 ms |
| __child | 151581 | 88 ms |
| __parent | 173901 | 84 ms |
| __sibling | 128552 | 77 ms |
| __rect | 376 | 70 ms |
| __tag | 72338 | 42 ms |
| __namespace | 63030 | 42 ms |
| __matches | 5041 | 35 ms |
| __children | 5607 | 34 ms |
| __root | 24211 | 23 ms |
| __queryOne | 401 | 23 ms |
| __getAttr | 22942 | 19 ms |
| __url | 2581 | 8 ms |
| __setAttr | 3755 | 6 ms |
| __setHtml | 227 | 6 ms |
| __kind | 9508 | 5 ms |
| __attrNames | 4248 | 5 ms |
| __create | 2829 | 4 ms |
| __insert | 220 | 2 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 6,911 ms</summary>

120 requests, 21,609 KiB decoded, up to 42 at once; network busy 1,865 ms, summed 8,273 ms; protocols {'HTTP/2.0': 120}.

| step | total | times |
|---|---|---|
| net.headers | 7,072 ms | 120 |
| js.turn | 6,986 ms | 924 |
| js.script | 1,735 ms | 47 |
| frame | 1,212 ms | 201 |
| net.body | 1,200 ms | 120 |
| style | 128 ms | 582 |
| layout | 110 ms | 582 |
| text | 82 ms | 388 |
| construct | 48 ms | 582 |
| parse | 12 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,429 ms | 3,595 ms | timer |
| js.script | 1,124 ms | 1,529 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 1,120 ms | 1,533 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| net.body | 653 ms | 223 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 358 ms | 5,550 ms | response |
| js.turn | 343 ms | 5,108 ms | timer |
| js.turn | 327 ms | 7,160 ms | response |
| js.script | 295 ms | 1,114 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 284 ms | 1,125 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 230 ms | 2,869 ms | timer |
| js.turn | 226 ms | 3,363 ms | timer |
| net.headers | 223 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 213 ms | 6,750 ms | timer |
| net.body | 169 ms | 1,657 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| net.headers | 138 ms | 981 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMa3OUBGEe.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 7376 | 2,374 ms |
| __runScript | 9 | 1,138 ms |
| __rect | 1596 | 137 ms |
| __tag | 72699 | 51 ms |
| __parent | 82813 | 50 ms |
| __matches | 18325 | 48 ms |
| __getAttr | 50881 | 43 ms |
| __setAttr | 9088 | 38 ms |
| __namespace | 40543 | 28 ms |
| __insert | 6825 | 25 ms |
| __sibling | 33443 | 20 ms |
| __root | 15884 | 18 ms |
| __setHtml | 294 | 17 ms |
| __computed | 538 | 17 ms |
| __connected | 22736 | 15 ms |
| __child | 17750 | 12 ms |
| __create | 3412 | 11 ms |
| __queryOne | 197 | 9 ms |
| __kind | 12234 | 8 ms |
| __cookieSet | 8 | 7 ms |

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
| w3schools-video | 1 | 1 | 1240 | 272 |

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
| example | 83 ms | 100 ms | 93 ms | 87 ms | 8% slower than Chromium | 16% slower than Firefox | ok |
| github | 208 ms | 1,452 ms | 1,148 ms | 1,264 ms | 26% slower than Chromium | 15% slower than Firefox | ok |
| duckduckgo | 134 ms | 671 ms | 628 ms | 722 ms | 7% slower than Chromium | 8% faster than Firefox | ok |
| google | 285 ms | 999 ms | 1,267 ms | 1,329 ms | 27% faster than Chromium | 33% faster than Firefox | ok |
| stringmanolo | 88 ms | 3,305 ms | 3,328 ms | 3,399 ms | 1% faster than Chromium | 3% faster than Firefox | ok |
| kyanitechat | 63 ms | 239 ms | 731 ms | 845 ms | 206% faster than Chromium | 253% faster than Firefox | ok |
| w3schools-video | 144 ms | 4,008 ms | 45,130 ms | 45,093 ms | not comparable | not comparable | ok |
| youtube | 809 ms | 5,744 ms | 2,434 ms | 4,318 ms | 136% slower than Chromium | 33% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| js-regex | 86 ms | 11 ms | 16 ms | 704% slower than Chromium | 438% slower than Firefox |
| dom-create | 49 ms | 8 ms | 7 ms | 512% slower than Chromium | 600% slower than Firefox |
| dom-query | 87 ms | 16 ms | 12 ms | 447% slower than Chromium | 625% slower than Firefox |
| js-calls | 8 ms | 2 ms | 3 ms | 433% slower than Chromium | 167% slower than Firefox |
| js-json | 81 ms | 19 ms | 20 ms | 326% slower than Chromium | 305% slower than Firefox |
| js-loop | 351 ms | 83 ms | 35 ms | 324% slower than Chromium | 903% slower than Firefox |
| js-array-sort | 93 ms | 30 ms | 9 ms | 213% slower than Chromium | 933% slower than Firefox |
| js-strings | 31 ms | 15 ms | 15 ms | 104% slower than Chromium | 107% slower than Firefox |
| layout-table | 57 ms | 30 ms | 47 ms | 92% slower than Chromium | 21% slower than Firefox |
| layout-grid | 49 ms | 26 ms | 45 ms | 86% slower than Chromium | 10% slower than Firefox |
| css-selectors | 60 ms | 35 ms | 50 ms | 72% slower than Chromium | 21% slower than Firefox |
| css-border-radius | 35 ms | 21 ms | 42 ms | 66% slower than Chromium | 20% faster than Firefox |
| css-position-sticky | 38 ms | 24 ms | 40 ms | 53% slower than Chromium | 7% faster than Firefox |
| layout-flex | 43 ms | 28 ms | 37 ms | 53% slower than Chromium | 16% slower than Firefox |
| layout-inline-block | 41 ms | 27 ms | 37 ms | 51% slower than Chromium | 11% slower than Firefox |
| css-opacity | 41 ms | 28 ms | 45 ms | 47% slower than Chromium | 11% faster than Firefox |
| layout-block | 37 ms | 27 ms | 41 ms | 37% slower than Chromium | 11% faster than Firefox |
| css-box-shadow | 43 ms | 32 ms | 40 ms | 37% slower than Chromium | 7% slower than Firefox |
| css-gradient | 34 ms | 28 ms | 39 ms | 22% slower than Chromium | 14% faster than Firefox |
| css-text-shadow | 36 ms | 31 ms | 41 ms | 18% slower than Chromium | 11% faster than Firefox |
| css-transform | 36 ms | 31 ms | 40 ms | 16% slower than Chromium | 10% faster than Firefox |
| dom-style-reflow | 25 ms | 23 ms | 9 ms | 9% slower than Chromium | 178% slower than Firefox |
| css-filter-blur | 34 ms | 32 ms | 40 ms | 5% slower than Chromium | 19% faster than Firefox |
| css-plain | 36 ms | 37 ms | 46 ms | 4% faster than Chromium | 29% faster than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| js.turn | 16,278 ms |
| net.headers | 14,436 ms |
| frame | 9,199 ms |
| js.script | 4,083 ms |
| net.body | 2,627 ms |
| layout | 610 ms |
| style | 554 ms |
| text | 271 ms |
| construct | 166 ms |
| parse | 84 ms |
| media.decode.video | 6 ms |
| media.decode.audio | 0 ms |

<details><summary>example: 100 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 85 ms, summed 85 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 85 ms | 2 |
| frame | 18 ms | 6 |
| text | 3 ms | 8 |
| style | 2 ms | 12 |
| construct | 2 ms | 10 |
| js.turn | 1 ms | 8 |
| layout | 1 ms | 13 |
| parse | 0 ms | 1 |
| js.script | 0 ms | 1 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 74 ms | 0 ms | https://example.com/ |
| net.headers | 10 ms | 76 ms | https://example.com/s.js |
| frame | 6 ms | 100 ms |  |
| frame | 4 ms | 79 ms |  |
| frame | 3 ms | 109 ms |  |
| frame | 2 ms | 106 ms |  |
| text | 1 ms | 101 ms |  |
| construct | 1 ms | 1 ms |  |
| frame | 1 ms | 83 ms |  |
| frame | 1 ms | 8 ms |  |
| text | 1 ms | 2 ms |  |
| text | 1 ms | 80 ms |  |
| style | 1 ms | -2 ms |  |
| parse | 0 ms | 75 ms | https://example.com/ |
| style | 0 ms | 1 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 11 | 0 ms |
| __query | 12 | 0 ms |
| __insert | 9 | 0 ms |
| __tag | 36 | 0 ms |
| __root | 13 | 0 ms |
| __kind | 15 | 0 ms |
| __create | 2 | 0 ms |
| __children | 5 | 0 ms |
| __document | 1 | 0 ms |
| __setAttr | 1 | 0 ms |
| __connected | 9 | 0 ms |
| __sibling | 6 | 0 ms |
| __queryOne | 1 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 1,452 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 449 ms, summed 2,392 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 2,056 ms | 108 |
| js.turn | 949 ms | 137 |
| js.script | 468 ms | 6 |
| net.body | 337 ms | 108 |
| frame | 282 ms | 58 |
| style | 64 ms | 99 |
| layout | 25 ms | 100 |
| text | 12 ms | 46 |
| construct | 10 ms | 97 |
| parse | 8 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 277 ms | 524 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 277 ms | 524 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 180 ms | 333 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 180 ms | 333 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 176 ms | 1,029 ms | timer |
| net.headers | 166 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| js.turn | 154 ms | 849 ms | timer |
| net.headers | 72 ms | 195 ms | https://github.githubassets.com/assets/universe-9af583553ea01049.webp |
| net.headers | 68 ms | 195 ms | https://github.githubassets.com/assets/changelog-dark-8aa733db00350e61.webp |
| net.headers | 63 ms | 192 ms | https://github.githubassets.com/assets/primer-tailwind-compatible-09ca927096c4fa66.css |
| net.headers | 62 ms | 204 ms | https://github.githubassets.com/assets/codespaces-911eaded7305eb12.js |
| net.headers | 62 ms | 194 ms | https://github.githubassets.com/assets/copilot-200a1ebea10c78ed.webp |
| net.headers | 60 ms | 193 ms | https://github.githubassets.com/assets/react-core.909cf0d8da539007.module.css |
| net.headers | 60 ms | 194 ms | https://github.githubassets.com/assets/code-view.bba9de0cc81e71ba.module.css |
| net.headers | 60 ms | 194 ms | https://github.githubassets.com/assets/38963.3fa46f47cc7b4aee.module.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 680 | 36 ms |
| __parent | 26999 | 15 ms |
| __cookieSet | 3 | 13 ms |
| __matches | 8650 | 12 ms |
| __getAttr | 5641 | 5 ms |
| __queryOne | 274 | 5 ms |
| __tag | 5984 | 4 ms |
| __root | 5169 | 3 ms |
| __rect | 54 | 3 ms |
| __setAttr | 554 | 2 ms |
| __computed | 4 | 2 ms |
| __namespace | 1504 | 2 ms |
| __kind | 2246 | 1 ms |
| __url | 256 | 1 ms |
| __child | 1166 | 1 ms |
| __sibling | 1250 | 1 ms |
| __insert | 202 | 1 ms |
| __create | 199 | 0 ms |
| __setText | 75 | 0 ms |
| __getText | 353 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 671 ms</summary>

74 requests, 3,501 KiB decoded, up to 31 at once; network busy 275 ms, summed 1,703 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 3,857 ms | 456 |
| net.headers | 1,231 ms | 74 |
| js.turn | 791 ms | 970 |
| net.body | 472 ms | 74 |
| style | 155 ms | 917 |
| layout | 131 ms | 916 |
| js.script | 85 ms | 35 |
| construct | 34 ms | 917 |
| text | 9 ms | 433 |
| parse | 6 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 227 ms | 415 ms | timer |
| js.turn | 116 ms | 270 ms | timer |
| js.turn | 100 ms | 949 ms | timer |
| net.headers | 82 ms | 0 ms | https://duckduckgo.com/ |
| frame | 30 ms | 644 ms |  |
| net.body | 29 ms | 131 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Medium.woff2 |
| net.headers | 28 ms | 111 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2okbg92wcq8hn.js |
| net.headers | 28 ms | 111 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/iNjP32Eapdc1ogYurrvFA/_ssgManifest.js |
| net.headers | 28 ms | 111 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/iNjP32Eapdc1ogYurrvFA/_buildManifest.js |
| net.body | 25 ms | 128 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Regular.woff2 |
| net.body | 22 ms | 128 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Medium.woff2 |
| net.body | 22 ms | 131 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Regular.woff2 |
| net.headers | 22 ms | 109 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Medium.woff2 |
| net.body | 21 ms | 82 ms | https://duckduckgo.com/ |
| net.headers | 21 ms | 109 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Regular.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 5135 | 254 ms |
| __runScript | 4 | 84 ms |
| __setAttr | 5247 | 48 ms |
| __matches | 5141 | 23 ms |
| __root | 10473 | 17 ms |
| __parent | 15111 | 12 ms |
| __getAttr | 6237 | 9 ms |
| __tag | 7205 | 5 ms |
| __insert | 1693 | 3 ms |
| __create | 1666 | 3 ms |
| __url | 714 | 2 ms |
| __kind | 2287 | 1 ms |
| __computed | 24 | 1 ms |
| __connected | 1737 | 1 ms |
| __namespace | 1143 | 1 ms |
| __rect | 18 | 1 ms |
| __queryOne | 136 | 0 ms |
| __outer | 318 | 0 ms |
| __text | 201 | 0 ms |
| __child | 283 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 999 ms</summary>

16 requests, 3,655 KiB decoded, up to 8 at once; network busy 483 ms, summed 664 ms; protocols {'HTTP/2.0': 16}.

| step | total | times |
|---|---|---|
| js.turn | 628 ms | 104 |
| net.headers | 501 ms | 16 |
| js.script | 216 ms | 17 |
| net.body | 163 ms | 16 |
| frame | 76 ms | 26 |
| style | 15 ms | 61 |
| parse | 6 ms | 1 |
| layout | 5 ms | 71 |
| text | 4 ms | 32 |
| construct | 3 ms | 71 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 203 ms | 712 ms | response |
| js.script | 171 ms | 353 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.headers | 170 ms | 0 ms | https://www.google.com/ |
| js.turn | 168 ms | 355 ms | https://www.google.com/ |
| js.turn | 96 ms | 530 ms | timer |
| net.body | 82 ms | 170 ms | https://www.google.com/ |
| net.headers | 43 ms | 713 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 38 ms | 651 ms | timer |
| net.body | 37 ms | 756 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.headers | 35 ms | 253 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| net.headers | 34 ms | 254 ms | https://fonts.gstatic.com/s/googlesans/v29/4UaGrENHsxJlGDuGo1OIlL3Owp4.woff2 |
| net.headers | 32 ms | 539 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| js.script | 30 ms | 317 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.turn | 30 ms | 318 ms | https://www.google.com/ |
| net.headers | 28 ms | 258 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 6 | 157 ms |
| __computed | 121 | 9 ms |
| __query | 320 | 6 ms |
| __getAttr | 6290 | 5 ms |
| __parent | 5983 | 3 ms |
| __rect | 81 | 3 ms |
| __insert | 60 | 2 ms |
| __matches | 505 | 2 ms |
| __url | 212 | 1 ms |
| __queryOne | 118 | 1 ms |
| __setAttr | 161 | 1 ms |
| __root | 881 | 1 ms |
| __setHtml | 7 | 1 ms |
| __tag | 814 | 1 ms |
| __setText | 2 | 0 ms |
| __kind | 437 | 0 ms |
| __connected | 399 | 0 ms |
| __namespace | 238 | 0 ms |
| __create | 56 | 0 ms |
| __removeAttr | 59 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,305 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 258 ms, summed 301 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| js.turn | 269 ms | 46 |
| net.headers | 222 ms | 6 |
| net.body | 80 ms | 6 |
| frame | 41 ms | 16 |
| js.script | 32 ms | 2 |
| construct | 2 ms | 28 |
| text | 2 ms | 14 |
| style | 2 ms | 27 |
| layout | 1 ms | 30 |
| parse | 0 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 206 ms | 3,147 ms | timer |
| net.headers | 85 ms | 3,147 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.body | 73 ms | 3,232 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 70 ms | 0 ms | https://stringmanolo.qzz.io/ |
| js.script | 32 ms | 114 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.turn | 32 ms | 114 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 25 ms | 71 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.turn | 16 ms | 3,357 ms | timer |
| net.headers | 15 ms | 70 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| net.headers | 13 ms | 86 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| net.headers | 13 ms | 86 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| js.turn | 10 ms | 151 ms | timer |
| frame | 8 ms | 160 ms |  |
| net.body | 4 ms | 96 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| frame | 3 ms | 177 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 129 ms |
| __cookieSet | 5 | 2 ms |
| __setAttr | 258 | 1 ms |
| __getAttr | 529 | 0 ms |
| __setText | 55 | 0 ms |
| __query | 48 | 0 ms |
| __url | 84 | 0 ms |
| __tag | 400 | 0 ms |
| __root | 371 | 0 ms |
| __insert | 97 | 0 ms |
| __matches | 58 | 0 ms |
| __create | 96 | 0 ms |
| __parent | 261 | 0 ms |
| __kind | 173 | 0 ms |
| __children | 110 | 0 ms |
| __queryOne | 23 | 0 ms |
| __connected | 103 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 239 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 111 ms, summed 116 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 3,261 ms | 479 |
| js.script | 163 ms | 4 |
| net.headers | 112 ms | 18 |
| frame | 17 ms | 6 |
| net.body | 5 ms | 18 |
| text | 3 ms | 11 |
| style | 2 ms | 16 |
| construct | 2 ms | 19 |
| parse | 2 ms | 1 |
| layout | 1 ms | 19 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 3,056 ms | 256 ms | __deliver |
| js.script | 162 ms | 76 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 159 ms | 76 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 55 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| frame | 5 ms | 242 ms |  |
| net.headers | 5 ms | 228 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 4 ms | 113 ms | https://stringmanolo.github.io/KyaniteChat/modules/onion-transport.js |
| net.headers | 4 ms | 128 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 4 ms | 79 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |
| net.headers | 4 ms | 94 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| js.turn | 4 ms | 256 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 4 ms | 56 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |
| js.turn | 4 ms | 253 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 3 ms | 109 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |
| net.headers | 3 ms | 117 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-torrent.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 6,163 ms |
| __query | 21117 | 51 ms |
| __getAttr | 38804 | 31 ms |
| __getText | 9925 | 8 ms |
| __matches | 1936 | 5 ms |
| __computed | 1 | 3 ms |
| __root | 2775 | 3 ms |
| __rect | 9 | 2 ms |
| __parent | 2208 | 1 ms |
| __setText | 349 | 1 ms |
| __children | 911 | 1 ms |
| __setHtml | 25 | 1 ms |
| __tag | 867 | 1 ms |
| __crypto | 15 | 0 ms |
| __wasmCompile | 3 | 0 ms |
| __queryOne | 113 | 0 ms |
| __setAttr | 210 | 0 ms |
| __kind | 745 | 0 ms |
| __wasmSpan | 422 | 0 ms |
| __create | 149 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 4,008 ms</summary>

73 requests, 7,132 KiB decoded, up to 45 at once; network busy 2,381 ms, summed 5,004 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| net.headers | 4,477 ms | 73 |
| js.turn | 3,902 ms | 2108 |
| frame | 3,018 ms | 1538 |
| js.script | 994 ms | 23 |
| net.body | 527 ms | 73 |
| style | 129 ms | 3085 |
| layout | 107 ms | 3085 |
| construct | 26 ms | 3085 |
| text | 12 ms | 295 |
| parse | 7 ms | 1 |
| media.decode.video | 6 ms | 2 |
| media.decode.audio | 0 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,036 ms | 3,121 ms | timer |
| js.turn | 852 ms | 2,261 ms | response |
| js.script | 631 ms | 378 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| js.turn | 631 ms | 378 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 496 ms | 3,122 ms | https://sonar.viously.com/6546144338914/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 461 ms | 2,640 ms | https://cdn.viously.com/js/sdk/boot.js |
| net.headers | 450 ms | 520 ms | https://sync.sparteo.com/crossfire.js |
| js.turn | 372 ms | 4,160 ms | timer |
| js.turn | 282 ms | 1,221 ms | __loaded |
| net.body | 254 ms | 3,618 ms | https://sonar.viously.com/6546144338914/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 149 ms | 228 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 149 ms | 228 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| net.headers | 130 ms | 0 ms | https://www.w3schools.com/html/html5_video.asp |
| net.body | 126 ms | 191 ms | https://www.w3schools.com/html/mov_bbb.mp4 |
| net.headers | 113 ms | 3,885 ms | https://cdn.viously.com/js/sdk/meta.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 2,426 ms |
| __query | 7286 | 659 ms |
| __child | 151581 | 94 ms |
| __parent | 173901 | 94 ms |
| __sibling | 128552 | 84 ms |
| __tag | 70626 | 45 ms |
| __namespace | 63030 | 45 ms |
| __children | 5607 | 30 ms |
| __matches | 7235 | 26 ms |
| __root | 26405 | 25 ms |
| __rect | 376 | 22 ms |
| __getAttr | 21658 | 19 ms |
| __queryOne | 401 | 12 ms |
| __utf8Decode | 6 | 11 ms |
| __url | 2581 | 6 ms |
| __setHtml | 227 | 5 ms |
| __setAttr | 2899 | 5 ms |
| __attrNames | 4248 | 5 ms |
| __kind | 8652 | 4 ms |
| __create | 1973 | 2 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 5,744 ms</summary>

120 requests, 21,568 KiB decoded, up to 42 at once; network busy 1,365 ms, summed 6,640 ms; protocols {'HTTP/2.0': 120}.

| step | total | times |
|---|---|---|
| js.turn | 5,650 ms | 1201 |
| net.headers | 5,622 ms | 120 |
| js.script | 1,304 ms | 47 |
| frame | 1,224 ms | 258 |
| net.body | 1,018 ms | 120 |
| layout | 116 ms | 700 |
| style | 115 ms | 661 |
| construct | 30 ms | 700 |
| text | 14 ms | 286 |
| parse | 3 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,101 ms | 2,924 ms | timer |
| js.script | 863 ms | 1,295 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 861 ms | 1,298 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| net.body | 648 ms | 153 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 365 ms | 4,042 ms | timer |
| js.script | 239 ms | 977 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 238 ms | 6,210 ms | response |
| js.turn | 234 ms | 982 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 182 ms | 2,709 ms | timer |
| js.turn | 180 ms | 4,486 ms | response |
| js.turn | 165 ms | 2,308 ms | timer |
| js.turn | 156 ms | 5,524 ms | timer |
| net.headers | 153 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 142 ms | 4,667 ms | response |
| js.turn | 119 ms | 5,689 ms | timer |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 7913 | 1,296 ms |
| __runScript | 9 | 843 ms |
| __rect | 1683 | 94 ms |
| __tag | 72882 | 48 ms |
| __parent | 79978 | 47 ms |
| __getAttr | 51017 | 44 ms |
| __matches | 18769 | 32 ms |
| __namespace | 40982 | 29 ms |
| __setAttr | 8986 | 25 ms |
| __sibling | 33231 | 21 ms |
| __computed | 510 | 14 ms |
| __insert | 6559 | 14 ms |
| __root | 15024 | 14 ms |
| __connected | 21798 | 13 ms |
| __child | 17683 | 12 ms |
| __setHtml | 291 | 12 ms |
| __cookieSet | 8 | 7 ms |
| __kind | 11972 | 7 ms |
| __create | 3280 | 6 ms |
| __queryOne | 199 | 5 ms |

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
| w3schools-video | 2 | 2 | 1737 | 275 |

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
gzip compress          55.8 ms      68 MB/s  result 427112 bytes
gzip decompress         7.1 ms     529 MB/s  result 3776065 bytes
brotli compress        67.7 ms      56 MB/s  result 277731 bytes
brotli decompress       3.3 ms    1138 MB/s  result 3776065 bytes
```

## Compression speed (codecs-linux)

The same decoder libraries the browser uses, on 4 MiB of HTML-like text. Requests are not compressed by any browser tested.

```
gzip compress          75.0 ms      50 MB/s  result 427112 bytes
gzip decompress         4.4 ms     856 MB/s  result 3776065 bytes
brotli compress        56.6 ms      67 MB/s  result 277731 bytes
brotli decompress       3.2 ms    1173 MB/s  result 3776065 bytes
```

