# Kyanite Browser: performance and errors

A load is complete at the last network or script activity before 4 s of quiet. Times are the median of the runs. Public sites change and CI machines vary, so compare trends and large gaps, not small differences.

Chromium and Firefox run on the Linux runner of the same architecture; for Windows and Android they are a reference from another machine, not a like for like comparison.
## Since the previous report

0 new errors, 3 gone.

| platform | site | before | now | change over 10% |
|---|---|---|---|---|
| android | example | 782 ms | 372 ms | -52% |
| android | github | 4,626 ms | 2,542 ms | -45% |
| android | duckduckgo | 1,811 ms | 1,548 ms | -15% |
| android | google | 737 ms | 658 ms | -11% |
| android | kyanitechat | 2,145 ms | 2,574 ms | +20% |
| android | w3schools-video | 5,726 ms | 5,127 ms | -10% |
| android | css-plain | 232 ms | 146 ms | -37% |
| android | css-box-shadow | 302 ms | 176 ms | -42% |
| android | css-border-radius | 254 ms | 141 ms | -44% |
| android | css-gradient | 256 ms | 153 ms | -40% |
| android | css-opacity | 251 ms | 154 ms | -38% |
| android | css-transform | 280 ms | 170 ms | -39% |
| android | css-filter-blur | 289 ms | 161 ms | -44% |
| android | layout-block | 239 ms | 165 ms | -31% |
| android | layout-inline-block | 350 ms | 154 ms | -56% |
| android | layout-flex | 233 ms | 147 ms | -37% |
| android | layout-grid | 253 ms | 156 ms | -38% |
| android | layout-table | 351 ms | 195 ms | -44% |
| android | css-selectors | 287 ms | 187 ms | -35% |
| android | js-loop | 492 ms | 290 ms | -41% |
| android | js-calls | 295 ms | 160 ms | -46% |
| android | js-array-sort | 288 ms | 174 ms | -40% |
| android | js-strings | 297 ms | 166 ms | -44% |
| android | js-regex | 342 ms | 193 ms | -44% |
| android | js-json | 353 ms | 185 ms | -47% |
| android | dom-create | 416 ms | 235 ms | -43% |
| android | dom-query | 353 ms | 196 ms | -44% |
| android | dom-style-reflow | 346 ms | 173 ms | -50% |
| linux-arm64 | example | 134 ms | 69 ms | -49% |
| linux-arm64 | github | 2,858 ms | 1,301 ms | -54% |
| linux-arm64 | duckduckgo | 977 ms | 468 ms | -52% |
| linux-arm64 | google | 1,201 ms | 791 ms | -34% |
| linux-arm64 | kyanitechat | 607 ms | 324 ms | -47% |
| linux-arm64 | youtube | 6,911 ms | 5,802 ms | -16% |
| linux-arm64 | css-plain | 42 ms | 30 ms | -28% |
| linux-arm64 | css-box-shadow | 44 ms | 32 ms | -28% |
| linux-arm64 | css-border-radius | 42 ms | 30 ms | -29% |
| linux-arm64 | css-gradient | 44 ms | 30 ms | -31% |
| linux-arm64 | css-opacity | 43 ms | 30 ms | -30% |
| linux-arm64 | css-transform | 42 ms | 30 ms | -29% |
| linux-arm64 | css-filter-blur | 42 ms | 30 ms | -28% |
| linux-arm64 | css-text-shadow | 43 ms | 30 ms | -28% |
| linux-arm64 | css-position-sticky | 42 ms | 30 ms | -28% |
| linux-arm64 | layout-block | 42 ms | 30 ms | -28% |
| linux-arm64 | layout-inline-block | 43 ms | 30 ms | -29% |
| linux-arm64 | layout-flex | 47 ms | 34 ms | -28% |
| linux-arm64 | layout-grid | 52 ms | 37 ms | -28% |
| linux-arm64 | layout-table | 56 ms | 40 ms | -28% |
| linux-arm64 | css-selectors | 58 ms | 42 ms | -27% |
| linux-arm64 | js-loop | 341 ms | 239 ms | -30% |
| linux-arm64 | js-calls | 41 ms | 30 ms | -27% |
| linux-arm64 | js-array-sort | 108 ms | 72 ms | -34% |
| linux-arm64 | js-strings | 59 ms | 43 ms | -27% |
| linux-arm64 | js-regex | 123 ms | 91 ms | -26% |
| linux-arm64 | js-json | 109 ms | 73 ms | -33% |
| linux-arm64 | dom-create | 127 ms | 97 ms | -23% |
| linux-arm64 | dom-query | 136 ms | 96 ms | -29% |
| linux-arm64 | dom-style-reflow | 73 ms | 46 ms | -36% |
| linux | example | 92 ms | 67 ms | -28% |
| linux | duckduckgo | 1,160 ms | 837 ms | -28% |
| linux | google | 948 ms | 1,086 ms | +15% |
| linux | kyanitechat | 2,406 ms | 318 ms | -87% |
| linux | w3schools-video | 4,816 ms | 4,291 ms | -11% |
| linux | youtube | 6,251 ms | 7,793 ms | +25% |
| linux | css-plain | 42 ms | 52 ms | +23% |
| linux | css-box-shadow | 45 ms | 55 ms | +23% |
| linux | css-border-radius | 44 ms | 53 ms | +23% |
| linux | css-gradient | 43 ms | 54 ms | +28% |
| linux | css-opacity | 43 ms | 53 ms | +23% |
| linux | css-transform | 43 ms | 54 ms | +27% |
| linux | css-filter-blur | 42 ms | 54 ms | +27% |
| linux | css-text-shadow | 43 ms | 53 ms | +24% |
| linux | css-position-sticky | 43 ms | 53 ms | +23% |
| linux | layout-block | 41 ms | 52 ms | +25% |
| linux | layout-inline-block | 41 ms | 54 ms | +31% |
| linux | layout-flex | 45 ms | 61 ms | +35% |
| linux | layout-grid | 53 ms | 66 ms | +24% |
| linux | layout-table | 58 ms | 72 ms | +24% |
| linux | css-selectors | 60 ms | 78 ms | +29% |
| linux | js-loop | 288 ms | 392 ms | +36% |
| linux | js-calls | 40 ms | 52 ms | +32% |
| linux | js-array-sort | 96 ms | 131 ms | +36% |
| linux | js-strings | 59 ms | 82 ms | +39% |
| linux | js-regex | 114 ms | 167 ms | +46% |
| linux | js-json | 110 ms | 148 ms | +35% |
| linux | dom-create | 129 ms | 171 ms | +32% |
| linux | dom-query | 125 ms | 169 ms | +35% |
| linux | dom-style-reflow | 65 ms | 89 ms | +37% |
| windows | example | 100 ms | 125 ms | +25% |
| windows | github | 1,452 ms | 2,411 ms | +66% |
| windows | duckduckgo | 671 ms | 999 ms | +49% |
| windows | google | 999 ms | 1,384 ms | +38% |
| windows | kyanitechat | 239 ms | 543 ms | +127% |
| windows | w3schools-video | 4,008 ms | 4,411 ms | +10% |
| windows | youtube | 5,744 ms | 8,844 ms | +54% |
| windows | css-plain | 36 ms | 53 ms | +48% |
| windows | css-box-shadow | 43 ms | 67 ms | +54% |
| windows | css-border-radius | 35 ms | 53 ms | +49% |
| windows | css-gradient | 34 ms | 53 ms | +53% |
| windows | css-opacity | 41 ms | 52 ms | +27% |
| windows | css-transform | 36 ms | 54 ms | +51% |
| windows | css-filter-blur | 34 ms | 52 ms | +56% |
| windows | css-text-shadow | 36 ms | 53 ms | +44% |
| windows | css-position-sticky | 38 ms | 56 ms | +50% |
| windows | layout-block | 37 ms | 52 ms | +41% |
| windows | layout-inline-block | 41 ms | 50 ms | +22% |
| windows | layout-flex | 43 ms | 59 ms | +37% |
| windows | layout-grid | 49 ms | 68 ms | +38% |
| windows | layout-table | 57 ms | 77 ms | +35% |
| windows | css-selectors | 60 ms | 76 ms | +26% |
| windows | js-loop | 391 ms | 580 ms | +49% |
| windows | js-calls | 39 ms | 55 ms | +42% |
| windows | js-array-sort | 125 ms | 177 ms | +42% |
| windows | js-strings | 60 ms | 94 ms | +55% |
| windows | js-regex | 120 ms | 194 ms | +63% |
| windows | js-json | 116 ms | 168 ms | +45% |
| windows | dom-create | 149 ms | 214 ms | +43% |
| windows | dom-query | 140 ms | 203 ms | +46% |
| windows | dom-style-reflow | 59 ms | 98 ms | +66% |

### Gone

```
linux-arm64/kyanite google: [js error] TypeError: cannot read property 'getBoundingClientRect' of null
linux/kyanite google: [js error] TypeError: cannot read property 'getBoundingClientRect' of null
windows/kyanite google: [js error] TypeError: cannot read property 'getBoundingClientRect' of null
```


## android

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 299 ms | 372 ms | 80 ms | 80 ms | 365% slower than Chromium | 367% slower than Firefox | ok |
| github | 956 ms | 2,542 ms | 1,199 ms | 1,167 ms | 112% slower than Chromium | 118% slower than Firefox | ok |
| duckduckgo | 748 ms | 1,548 ms | 601 ms | 654 ms | 158% slower than Chromium | 137% slower than Firefox | ok |
| google | 638 ms | 658 ms | 1,297 ms | 1,327 ms | 97% faster than Chromium | 102% faster than Firefox | ok |
| stringmanolo | 756 ms | 4,554 ms | 3,338 ms | 3,435 ms | 36% slower than Chromium | 33% slower than Firefox | ok |
| kyanitechat | 807 ms | 2,574 ms | 246 ms | 342 ms | 944% slower than Chromium | 652% slower than Firefox | ok |
| w3schools-video | 839 ms | 5,127 ms | 43,103 ms | 45,048 ms | not comparable | not comparable | ok |
| youtube | 2,547 ms | 5,477 ms | 3,067 ms | 5,749 ms | 79% slower than Chromium | 5% faster than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| css-text-shadow | 230 ms | 37 ms | 77 ms | 517% slower than Chromium | 200% slower than Firefox |
| css-position-sticky | 216 ms | 39 ms | 62 ms | 448% slower than Chromium | 246% slower than Firefox |
| css-transform | 170 ms | 37 ms | 79 ms | 353% slower than Chromium | 115% slower than Firefox |
| layout-block | 165 ms | 37 ms | 61 ms | 342% slower than Chromium | 171% slower than Firefox |
| css-box-shadow | 176 ms | 41 ms | 78 ms | 333% slower than Chromium | 127% slower than Firefox |
| layout-table | 195 ms | 46 ms | 72 ms | 320% slower than Chromium | 173% slower than Firefox |
| layout-inline-block | 154 ms | 37 ms | 55 ms | 315% slower than Chromium | 179% slower than Firefox |
| layout-flex | 147 ms | 36 ms | 67 ms | 313% slower than Chromium | 119% slower than Firefox |
| css-gradient | 153 ms | 38 ms | 57 ms | 301% slower than Chromium | 167% slower than Firefox |
| css-filter-blur | 161 ms | 41 ms | 72 ms | 295% slower than Chromium | 123% slower than Firefox |
| layout-grid | 156 ms | 42 ms | 66 ms | 272% slower than Chromium | 135% slower than Firefox |
| css-selectors | 187 ms | 50 ms | 62 ms | 270% slower than Chromium | 202% slower than Firefox |
| css-plain | 146 ms | 40 ms | 68 ms | 263% slower than Chromium | 113% slower than Firefox |
| css-border-radius | 141 ms | 39 ms | 65 ms | 262% slower than Chromium | 117% slower than Firefox |
| css-opacity | 154 ms | 47 ms | 64 ms | 229% slower than Chromium | 140% slower than Firefox |
| js-regex | 43 ms | 18 ms | 16 ms | 136% slower than Chromium | 169% slower than Firefox |
| dom-create | 26 ms | 12 ms | 10 ms | 126% slower than Chromium | 160% slower than Firefox |
| dom-query | 48 ms | 23 ms | 17 ms | 111% slower than Chromium | 182% slower than Firefox |
| js-json | 40 ms | 24 ms | 29 ms | 70% slower than Chromium | 38% slower than Firefox |
| js-calls | 5 ms | 3 ms | 2 ms | 61% slower than Chromium | 150% slower than Firefox |
| js-loop | 135 ms | 97 ms | 41 ms | 40% slower than Chromium | 229% slower than Firefox |
| js-array-sort | 38 ms | 36 ms | 10 ms | 7% slower than Chromium | 280% slower than Firefox |
| js-strings | 16 ms | 22 ms | 20 ms | 40% faster than Chromium | 25% faster than Firefox |
| dom-style-reflow | 19 ms | 32 ms | 15 ms | 69% faster than Chromium | 27% slower than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| net.headers | 46,135 ms |
| frame | 22,108 ms |
| js.turn | 13,344 ms |
| js.script | 6,234 ms |
| net.body | 6,011 ms |
| layout | 421 ms |
| style | 324 ms |
| text | 273 ms |
| parse | 185 ms |
| media.decode.video | 80 ms |
| construct | 76 ms |
| media.decode.audio | 0 ms |

<details><summary>example: 372 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 146 ms, summed 146 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| frame | 370 ms | 4 |
| net.headers | 146 ms | 2 |
| text | 33 ms | 8 |
| parse | 7 ms | 1 |
| style | 2 ms | 10 |
| js.turn | 1 ms | 10 |
| layout | 1 ms | 10 |
| js.script | 1 ms | 1 |
| construct | 0 ms | 10 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| frame | 148 ms | 151 ms |  |
| net.headers | 133 ms | 0 ms | https://example.com/ |
| frame | 98 ms | 468 ms |  |
| frame | 96 ms | 372 ms |  |
| text | 32 ms | 373 ms |  |
| frame | 28 ms | 567 ms |  |
| net.headers | 12 ms | 151 ms | https://example.com/s.js |
| parse | 7 ms | 144 ms | https://example.com/ |
| style | 1 ms | -1 ms |  |
| js.turn | 1 ms | 371 ms | https://example.com/ |
| js.script | 1 ms | 371 ms | https://example.com/s.js |
| text | 0 ms | 1 ms |  |
| style | 0 ms | 151 ms |  |
| text | 0 ms | 162 ms |  |
| style | 0 ms | 0 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __query | 9 | 0 ms |
| __matches | 8 | 0 ms |
| __sibling | 6 | 0 ms |
| __root | 10 | 0 ms |
| __insert | 9 | 0 ms |
| __tag | 36 | 0 ms |
| __parent | 6 | 0 ms |
| __create | 2 | 0 ms |
| __kind | 15 | 0 ms |
| __document | 1 | 0 ms |
| __children | 5 | 0 ms |
| __child | 3 | 0 ms |
| __setAttr | 1 | 0 ms |
| __queryOne | 1 | 0 ms |
| __connected | 9 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 2,542 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 1,459 ms, summed 6,660 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 6,123 ms | 108 |
| frame | 1,041 ms | 37 |
| js.turn | 845 ms | 128 |
| net.body | 537 ms | 108 |
| js.script | 440 ms | 6 |
| style | 81 ms | 75 |
| layout | 37 ms | 75 |
| parse | 10 ms | 1 |
| text | 9 ms | 44 |
| construct | 7 ms | 75 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 873 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| js.turn | 276 ms | 1,318 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 276 ms | 1,318 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| net.headers | 238 ms | 911 ms | https://avatars.githubusercontent.com/u/56775178?s=60&v=4 |
| net.headers | 174 ms | 907 ms | https://github.githubassets.com/assets/light_high_contrast-7a378cbb4cdfd17c.css |
| net.headers | 171 ms | 907 ms | https://github.githubassets.com/assets/primer-tailwind-compatible-09ca927096c4fa66.css |
| net.headers | 170 ms | 906 ms | https://github.githubassets.com/assets/dark_high_contrast-a35cd2e5c78dec3e.css |
| net.headers | 169 ms | 907 ms | https://github.githubassets.com/assets/app-runtime.ed000b05f7a16311.module.css |
| net.headers | 168 ms | 907 ms | https://github.githubassets.com/assets/code-639d4a8523d29a91.css |
| net.headers | 167 ms | 908 ms | https://github.githubassets.com/assets/34019.bd7879412e763660.module.css |
| net.headers | 167 ms | 907 ms | https://github.githubassets.com/assets/repository-54cf2be067d15251.css |
| net.headers | 164 ms | 907 ms | https://github.githubassets.com/assets/light-8a97673f00e497fa.css |
| net.headers | 162 ms | 907 ms | https://github.githubassets.com/assets/github-ce3043acec3c407e.css |
| js.turn | 161 ms | 1,661 ms | timer |
| net.headers | 155 ms | 906 ms | https://github.githubassets.com/assets/primer-primitives-83ab4ca727f90dd3.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 440 | 28 ms |
| __matches | 9136 | 10 ms |
| __parent | 27140 | 9 ms |
| __rect | 91 | 6 ms |
| __root | 17032 | 5 ms |
| __getAttr | 7180 | 4 ms |
| __queryOne | 271 | 4 ms |
| __tag | 8468 | 4 ms |
| __setAttr | 2051 | 3 ms |
| __insert | 778 | 2 ms |
| __url | 259 | 1 ms |
| __computed | 6 | 1 ms |
| __create | 732 | 1 ms |
| __kind | 3008 | 1 ms |
| __cookieSet | 3 | 1 ms |
| __setHtml | 16 | 1 ms |
| __namespace | 948 | 1 ms |
| __connected | 1649 | 1 ms |
| __child | 688 | 0 ms |
| __setText | 122 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 1,548 ms</summary>

68 requests, 3,415 KiB decoded, up to 23 at once; network busy 1,197 ms, summed 4,333 ms; protocols {'HTTP/2.0': 68}.

| step | total | times |
|---|---|---|
| net.headers | 3,222 ms | 68 |
| frame | 1,150 ms | 37 |
| net.body | 1,112 ms | 68 |
| js.turn | 723 ms | 141 |
| js.script | 58 ms | 32 |
| style | 12 ms | 90 |
| parse | 8 ms | 1 |
| layout | 6 ms | 90 |
| text | 3 ms | 59 |
| construct | 2 ms | 85 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 700 ms | 0 ms | https://duckduckgo.com/ |
| js.turn | 301 ms | 1,002 ms | timer |
| js.turn | 182 ms | 1,339 ms | timer |
| net.body | 93 ms | 785 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Bold.woff2 |
| net.body | 93 ms | 786 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/391dcsjid1vhw.js |
| net.body | 89 ms | 785 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Bold.woff2 |
| js.turn | 75 ms | 2,246 ms | timer |
| net.body | 68 ms | 785 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Medium.woff2 |
| net.body | 63 ms | 785 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Regular.woff2 |
| net.headers | 56 ms | 729 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Regular.woff2 |
| net.headers | 56 ms | 729 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Medium.woff2 |
| net.headers | 56 ms | 729 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Bold.woff2 |
| net.headers | 55 ms | 730 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Bold.woff2 |
| net.headers | 54 ms | 732 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/3-ritli7rlsbp.js |
| net.headers | 54 ms | 732 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/2-i8to-o60gg6.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 9 | 270 ms |
| __query | 214 | 7 ms |
| __setAttr | 4616 | 5 ms |
| __computed | 39 | 4 ms |
| __tag | 7929 | 4 ms |
| __parent | 9032 | 3 ms |
| __getAttr | 4506 | 2 ms |
| __insert | 1866 | 2 ms |
| __create | 1832 | 2 ms |
| __root | 6007 | 2 ms |
| __url | 704 | 2 ms |
| __kind | 2480 | 1 ms |
| __matches | 188 | 1 ms |
| __connected | 1949 | 1 ms |
| __namespace | 1255 | 1 ms |
| __queryOne | 203 | 1 ms |
| __children | 224 | 0 ms |
| __outer | 318 | 0 ms |
| __text | 205 | 0 ms |
| __child | 308 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 658 ms</summary>

4 requests, 522 KiB decoded, up to 2 at once; network busy 651 ms, summed 655 ms; protocols {'HTTP/2.0': 4}.

| step | total | times |
|---|---|---|
| frame | 4,354 ms | 204 |
| net.headers | 642 ms | 4 |
| js.turn | 124 ms | 1123 |
| net.body | 13 ms | 4 |
| layout | 8 ms | 411 |
| style | 4 ms | 411 |
| parse | 3 ms | 1 |
| construct | 2 ms | 411 |
| text | 1 ms | 211 |
| js.script | 1 ms | 3 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 606 ms | 0 ms | https://www.google.com/ |
| js.turn | 66 ms | 638 ms | timer |
| frame | 50 ms | 118 ms |  |
| frame | 42 ms | 77 ms |  |
| frame | 37 ms | 967 ms |  |
| frame | 36 ms | 2,936 ms |  |
| frame | 35 ms | 1,702 ms |  |
| frame | 35 ms | 3,882 ms |  |
| frame | 34 ms | 4,568 ms |  |
| frame | 34 ms | 3,833 ms |  |
| frame | 33 ms | 2,086 ms |  |
| frame | 33 ms | 3,368 ms |  |
| frame | 33 ms | 3,585 ms |  |
| frame | 33 ms | 4,152 ms |  |
| frame | 33 ms | 3,652 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 56 ms |
| __query | 4618 | 25 ms |
| __matches | 4611 | 16 ms |
| __root | 4631 | 10 ms |
| __value | 870 | 3 ms |
| __computed | 1 | 0 ms |
| __insert | 11 | 0 ms |
| __url | 21 | 0 ms |
| __rect | 1 | 0 ms |
| __getAttr | 73 | 0 ms |
| __queryOne | 12 | 0 ms |
| __setAttr | 24 | 0 ms |
| __tag | 77 | 0 ms |
| __create | 13 | 0 ms |
| __kind | 41 | 0 ms |
| __storeSet | 7 | 0 ms |
| __parent | 18 | 0 ms |
| __connected | 13 | 0 ms |
| __storeRemove | 4 | 0 ms |
| __document | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 4,554 ms</summary>

6 requests, 985 KiB decoded, up to 2 at once; network busy 1,656 ms, summed 1,942 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| net.headers | 1,899 ms | 6 |
| js.turn | 711 ms | 34 |
| frame | 360 ms | 15 |
| net.body | 43 ms | 6 |
| js.script | 25 ms | 2 |
| style | 4 ms | 27 |
| parse | 3 ms | 1 |
| text | 2 ms | 21 |
| layout | 2 ms | 27 |
| construct | 1 ms | 27 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 738 ms | 1 ms | https://stringmanolo.qzz.io/ |
| js.turn | 653 ms | 3,942 ms | timer |
| net.headers | 579 ms | 3,942 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 164 ms | 743 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| net.headers | 152 ms | 743 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 141 ms | 941 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 125 ms | 941 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| frame | 46 ms | 145 ms |  |
| frame | 42 ms | 104 ms |  |
| net.body | 32 ms | 4,521 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| frame | 32 ms | 1,014 ms |  |
| frame | 28 ms | 1,090 ms |  |
| frame | 28 ms | 959 ms |  |
| frame | 27 ms | 4,652 ms |  |
| js.script | 25 ms | 915 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 638 ms |
| __setAttr | 258 | 1 ms |
| __cookieSet | 5 | 0 ms |
| __getAttr | 529 | 0 ms |
| __query | 40 | 0 ms |
| __matches | 50 | 0 ms |
| __setText | 55 | 0 ms |
| __url | 84 | 0 ms |
| __insert | 97 | 0 ms |
| __tag | 400 | 0 ms |
| __root | 363 | 0 ms |
| __create | 96 | 0 ms |
| __parent | 261 | 0 ms |
| __queryOne | 23 | 0 ms |
| __kind | 173 | 0 ms |
| __children | 110 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __connected | 103 | 0 ms |
| __namespace | 19 | 0 ms |
| __child | 52 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 2,574 ms</summary>

18 requests, 1,235 KiB decoded, up to 3 at once; network busy 2,475 ms, summed 2,794 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 4,826 ms | 471 |
| net.headers | 2,756 ms | 18 |
| js.script | 1,574 ms | 4 |
| frame | 284 ms | 11 |
| net.body | 39 ms | 18 |
| parse | 4 ms | 1 |
| style | 3 ms | 24 |
| layout | 2 ms | 25 |
| text | 1 ms | 17 |
| construct | 1 ms | 25 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 3,346 ms | 2,577 ms | __deliver |
| js.script | 1,573 ms | 952 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 1,426 ms | 952 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 785 ms | 4 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 200 ms | 955 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |
| net.headers | 178 ms | 2,373 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 145 ms | 2,378 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 145 ms | 794 ms | https://stringmanolo.github.io/KyaniteChat/invite.js |
| net.headers | 144 ms | 1,479 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 143 ms | 2,072 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 127 ms | 1,781 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-torrent.js |
| net.headers | 127 ms | 1,351 ms | https://stringmanolo.github.io/KyaniteChat/i18n.js |
| net.headers | 95 ms | 1,254 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| net.headers | 92 ms | 2,218 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| net.headers | 90 ms | 794 ms | https://stringmanolo.github.io/KyaniteChat/app.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 6,807 ms |
| __query | 20633 | 50 ms |
| __getAttr | 37924 | 21 ms |
| __matches | 1892 | 5 ms |
| __getText | 9705 | 5 ms |
| __root | 2731 | 3 ms |
| __rect | 9 | 2 ms |
| __computed | 1 | 2 ms |
| __wasmInstantiate | 7 | 1 ms |
| __setHtml | 25 | 1 ms |
| __parent | 2208 | 1 ms |
| __setText | 349 | 0 ms |
| __queryOne | 113 | 0 ms |
| __wasmCompile | 3 | 0 ms |
| __children | 911 | 0 ms |
| __crypto | 15 | 0 ms |
| __wasmSpan | 422 | 0 ms |
| __tag | 867 | 0 ms |
| __setAttr | 210 | 0 ms |
| __kind | 745 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 5,127 ms</summary>

68 requests, 6,668 KiB decoded, up to 44 at once; network busy 3,592 ms, summed 10,549 ms; protocols {'HTTP/2.0': 68}.

| step | total | times |
|---|---|---|
| net.headers | 9,987 ms | 68 |
| frame | 5,884 ms | 261 |
| js.turn | 3,207 ms | 640 |
| js.script | 2,601 ms | 23 |
| net.body | 562 ms | 68 |
| media.decode.video | 80 ms | 2 |
| style | 71 ms | 523 |
| layout | 43 ms | 523 |
| construct | 15 ms | 523 |
| parse | 13 ms | 1 |
| text | 10 ms | 279 |
| media.decode.audio | 0 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 2,238 ms | 1,180 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 2,238 ms | 1,180 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 1,045 ms | 1,831 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 805 ms | 1 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 535 ms | 2,881 ms | https://assets.sparteo.com/dependencies.js |
| net.headers | 533 ms | 1,180 ms | https://www.flashb.id/universal/55f786fc-6e0e-5368-ade6-451e5d54251d.js |
| net.headers | 259 ms | 872 ms | https://www.w3schools.com/lib/fonts/SourceSansPro-Regular.woff2 |
| net.headers | 243 ms | 872 ms | https://www.w3schools.com/lib/fonts/montserrat-v18-latin-regular.woff2 |
| net.headers | 226 ms | 873 ms | https://www.w3schools.com/lib/fonts/source-sans-pro-v14-latin-700.woff2 |
| net.headers | 224 ms | 873 ms | https://www.w3schools.com/lib/fonts/fontawesome.woff2?14663396 |
| net.headers | 222 ms | 872 ms | https://www.w3schools.com/lib/fonts/W3HomeSSans-400.woff2 |
| net.headers | 221 ms | 872 ms | https://www.w3schools.com/lib/fonts/roboto-mono-v13-latin-500.woff2 |
| net.headers | 221 ms | 872 ms | https://www.w3schools.com/lib/fonts/freckle-face-v9-latin-regular.woff2 |
| net.headers | 220 ms | 872 ms | https://www.w3schools.com/lib/fonts/W3HomeSSans-400.woff2 |
| net.headers | 220 ms | 871 ms | https://www.w3schools.com/lib/fonts/source-code-pro-v14-latin-regular.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 11 | 2,578 ms |
| __query | 1432 | 277 ms |
| __child | 107017 | 36 ms |
| __sibling | 90465 | 32 ms |
| __parent | 115913 | 31 ms |
| __namespace | 44950 | 20 ms |
| __tag | 51966 | 18 ms |
| __children | 4045 | 16 ms |
| __rect | 323 | 14 ms |
| __utf8Decode | 5 | 13 ms |
| __matches | 1344 | 12 ms |
| __getAttr | 17242 | 10 ms |
| __root | 14263 | 10 ms |
| __queryOne | 344 | 9 ms |
| __url | 2577 | 6 ms |
| __setHtml | 220 | 4 ms |
| __setAttr | 2587 | 3 ms |
| __attrNames | 2982 | 2 ms |
| __kind | 8381 | 2 ms |
| __create | 1715 | 2 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 5,477 ms</summary>

159 requests, 13,051 KiB decoded, up to 77 at once; network busy 4,749 ms, summed 24,405 ms; protocols {'HTTP/2.0': 159}.

| step | total | times |
|---|---|---|
| net.headers | 20,731 ms | 159 |
| frame | 4,988 ms | 183 |
| net.body | 3,674 ms | 159 |
| js.turn | 2,517 ms | 602 |
| js.script | 1,153 ms | 28 |
| layout | 64 ms | 632 |
| style | 61 ms | 626 |
| construct | 19 ms | 633 |
| parse | 6 ms | 1 |
| text | 5 ms | 237 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 1,968 ms | 3 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.script | 917 ms | 3,057 ms | https://m.youtube.com/s/_/ytmweb/_/js/k=ytmweb.c3_base.en_US.8Y8pSGmIg28.2021.O/am=AAAAAAAAAwQACAP-AQ/d=1/excm |
| js.turn | 914 ms | 3,060 ms | https://m.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 572 ms | 4,034 ms | timer |
| net.headers | 557 ms | 4,049 ms | https://static.doubleclick.net/instream/ad_status.js |
| net.body | 553 ms | 1,972 ms | https://m.youtube.com/watch?v=Q340lUPsjqk |
| net.headers | 539 ms | 3,423 ms | https://www.google.com/js/th/4v6pm8bO4dWbpJQWWfYUiNVtZ-Hg3RAOdE3bjtpWgeA.js |
| net.headers | 278 ms | 2,530 ms | https://accounts.google.com/ServiceLogin?ltmpl=mobile&service=youtube&uilel=3&passive=true&continue=https%3A%2 |
| net.body | 253 ms | 3,079 ms | https://fonts.gstatic.com/s/googlesymbols/v478/HhzZU5Ak9u-oMExPeInvcuEmPosC9zS3FYkFU68cPrjdKM1XMoDZlWmzc3IiWvF |
| js.turn | 229 ms | 4,655 ms | timer |
| net.headers | 211 ms | 3,042 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2pwCIhM907-0x.woff2 |
| net.headers | 210 ms | 3,041 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2pwCIhM907-0x.woff2 |
| net.headers | 210 ms | 3,042 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2ugCIhM907-0x.woff2 |
| net.headers | 208 ms | 3,041 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2ugCIhM907-0x.woff2 |
| net.headers | 208 ms | 3,041 ms | https://fonts.gstatic.com/s/googlesans/v62/4UaRrENHsxJlGDuGo1OIlJfC6l_24rlCK1Yo_Iq2rwCIhM907-0x.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 10 | 707 ms |
| __query | 1976 | 51 ms |
| __rect | 398 | 28 ms |
| __matches | 1880 | 9 ms |
| __setAttr | 2007 | 7 ms |
| __insert | 1322 | 7 ms |
| __root | 2236 | 6 ms |
| __tag | 8999 | 4 ms |
| __getAttr | 4616 | 3 ms |
| __namespace | 4566 | 2 ms |
| __create | 1056 | 2 ms |
| __computed | 225 | 1 ms |
| __setHtml | 37 | 1 ms |
| __url | 85 | 1 ms |
| __cookieSet | 3 | 1 ms |
| __connected | 2124 | 1 ms |
| __parent | 2167 | 1 ms |
| __queryOne | 159 | 1 ms |
| __kind | 1630 | 1 ms |
| __request | 41 | 0 ms |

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
| w3schools-video | 1 | 1 | 333 | 196 |

<details><summary>w3schools-video</summary>

```
1 x [js error] [FastCMP] EU CMP bootstrap wait failed: CMP status is in an error state.
```
</details>

## linux

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 40 ms | 67 ms | 80 ms | 80 ms | 19% faster than Chromium | 19% faster than Firefox | ok |
| github | 55 ms | 1,854 ms | 1,199 ms | 1,167 ms | 55% slower than Chromium | 59% slower than Firefox | ok |
| duckduckgo | 66 ms | 837 ms | 601 ms | 654 ms | 39% slower than Chromium | 28% slower than Firefox | ok |
| google | 113 ms | 1,086 ms | 1,297 ms | 1,327 ms | 19% faster than Chromium | 22% faster than Firefox | CRASH |
| stringmanolo | 62 ms | 3,243 ms | 3,338 ms | 3,435 ms | 3% faster than Chromium | 6% faster than Firefox | ok |
| kyanitechat | 42 ms | 318 ms | 246 ms | 342 ms | 29% slower than Chromium | 7% faster than Firefox | ok |
| w3schools-video | 79 ms | 4,291 ms | 43,103 ms | 45,048 ms | not comparable | not comparable | ok |
| youtube | 642 ms | 7,793 ms | 3,067 ms | 5,749 ms | 154% slower than Chromium | 36% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| js-regex | 123 ms | 18 ms | 16 ms | 576% slower than Chromium | 669% slower than Firefox |
| dom-create | 57 ms | 12 ms | 10 ms | 396% slower than Chromium | 470% slower than Firefox |
| dom-query | 100 ms | 23 ms | 17 ms | 341% slower than Chromium | 488% slower than Firefox |
| js-json | 103 ms | 24 ms | 29 ms | 338% slower than Chromium | 255% slower than Firefox |
| js-loop | 348 ms | 97 ms | 41 ms | 260% slower than Chromium | 749% slower than Firefox |
| js-calls | 10 ms | 3 ms | 2 ms | 223% slower than Chromium | 400% slower than Firefox |
| js-array-sort | 86 ms | 36 ms | 10 ms | 142% slower than Chromium | 760% slower than Firefox |
| layout-flex | 61 ms | 36 ms | 67 ms | 70% slower than Chromium | 11% faster than Firefox |
| js-strings | 38 ms | 22 ms | 20 ms | 70% slower than Chromium | 90% slower than Firefox |
| layout-grid | 66 ms | 42 ms | 66 ms | 56% slower than Chromium | 1% faster than Firefox |
| layout-table | 72 ms | 46 ms | 72 ms | 55% slower than Chromium | 1% slower than Firefox |
| css-selectors | 78 ms | 50 ms | 62 ms | 53% slower than Chromium | 25% slower than Firefox |
| layout-inline-block | 54 ms | 37 ms | 55 ms | 46% slower than Chromium | 2% faster than Firefox |
| css-transform | 54 ms | 37 ms | 79 ms | 45% slower than Chromium | 45% faster than Firefox |
| css-gradient | 54 ms | 38 ms | 57 ms | 43% slower than Chromium | 5% faster than Firefox |
| css-text-shadow | 53 ms | 37 ms | 77 ms | 43% slower than Chromium | 44% faster than Firefox |
| layout-block | 52 ms | 37 ms | 61 ms | 39% slower than Chromium | 17% faster than Firefox |
| css-border-radius | 53 ms | 39 ms | 65 ms | 37% slower than Chromium | 22% faster than Firefox |
| css-box-shadow | 55 ms | 41 ms | 78 ms | 35% slower than Chromium | 41% faster than Firefox |
| css-position-sticky | 53 ms | 39 ms | 62 ms | 34% slower than Chromium | 18% faster than Firefox |
| dom-style-reflow | 43 ms | 32 ms | 15 ms | 34% slower than Chromium | 187% slower than Firefox |
| css-filter-blur | 54 ms | 41 ms | 72 ms | 32% slower than Chromium | 34% faster than Firefox |
| css-plain | 52 ms | 40 ms | 68 ms | 30% slower than Chromium | 32% faster than Firefox |
| css-opacity | 53 ms | 47 ms | 64 ms | 13% slower than Chromium | 21% faster than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| js.turn | 17,180 ms |
| net.headers | 13,215 ms |
| frame | 10,407 ms |
| js.script | 5,524 ms |
| net.body | 1,671 ms |
| text | 737 ms |
| layout | 694 ms |
| style | 645 ms |
| parse | 467 ms |
| construct | 185 ms |
| media.decode.video | 8 ms |
| media.decode.audio | 1 ms |

<details><summary>example: 67 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 34 ms, summed 34 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 34 ms | 2 |
| frame | 31 ms | 7 |
| parse | 12 ms | 1 |
| text | 6 ms | 8 |
| style | 2 ms | 14 |
| construct | 1 ms | 13 |
| js.turn | 1 ms | 7 |
| layout | 0 ms | 14 |
| js.script | 0 ms | 1 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 23 ms | 0 ms | https://example.com/ |
| parse | 12 ms | 23 ms | https://example.com/ |
| net.headers | 11 ms | 35 ms | https://example.com/s.js |
| frame | 9 ms | 67 ms |  |
| frame | 8 ms | 0 ms |  |
| frame | 4 ms | 36 ms |  |
| frame | 4 ms | 76 ms |  |
| text | 3 ms | 68 ms |  |
| frame | 3 ms | 80 ms |  |
| frame | 2 ms | 40 ms |  |
| frame | 2 ms | 11 ms |  |
| text | 1 ms | 37 ms |  |
| construct | 1 ms | 0 ms |  |
| text | 1 ms | 2 ms |  |
| js.turn | 0 ms | 66 ms | https://example.com/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 8 | 0 ms |
| __query | 9 | 0 ms |
| __insert | 9 | 0 ms |
| __tag | 36 | 0 ms |
| __root | 10 | 0 ms |
| __kind | 15 | 0 ms |
| __create | 2 | 0 ms |
| __children | 5 | 0 ms |
| __setAttr | 1 | 0 ms |
| __queryOne | 1 | 0 ms |
| __connected | 9 | 0 ms |
| __document | 1 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 1,854 ms</summary>

108 requests, 7,776 KiB decoded, up to 32 at once; network busy 329 ms, summed 2,666 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 2,526 ms | 108 |
| js.turn | 1,350 ms | 132 |
| js.script | 709 ms | 6 |
| frame | 449 ms | 55 |
| net.body | 140 ms | 108 |
| text | 102 ms | 65 |
| style | 63 ms | 96 |
| parse | 32 ms | 1 |
| layout | 29 ms | 96 |
| construct | 13 ms | 96 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 421 ms | 457 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 421 ms | 457 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 268 ms | 169 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 268 ms | 169 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 236 ms | 1,258 ms | timer |
| js.turn | 219 ms | 1,010 ms | timer |
| frame | 123 ms | 884 ms |  |
| net.headers | 119 ms | 30 ms | https://github.githubassets.com/assets/dark-501a487bcb1eb636.css |
| net.headers | 114 ms | 39 ms | https://github.githubassets.com/assets/changelog-dark-8aa733db00350e61.webp |
| net.headers | 111 ms | 46 ms | https://avatars.githubusercontent.com/u/56775178?s=60&v=4 |
| net.headers | 110 ms | 38 ms | https://github.githubassets.com/assets/59932.b158e3382767a098.module.css |
| net.headers | 103 ms | 31 ms | https://github.githubassets.com/assets/global-772ec94cbdca0037.css |
| net.headers | 102 ms | 31 ms | https://github.githubassets.com/assets/primer-primitives-83ab4ca727f90dd3.css |
| net.headers | 98 ms | 33 ms | https://github.githubassets.com/assets/code-639d4a8523d29a91.css |
| net.headers | 96 ms | 35 ms | https://github.githubassets.com/assets/app-runtime.ed000b05f7a16311.module.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 446 | 47 ms |
| __parent | 27140 | 17 ms |
| __matches | 9143 | 16 ms |
| __root | 17039 | 10 ms |
| __getAttr | 7173 | 7 ms |
| __tag | 8468 | 6 ms |
| __queryOne | 271 | 6 ms |
| __setAttr | 2051 | 5 ms |
| __rect | 70 | 3 ms |
| __insert | 778 | 3 ms |
| __kind | 3008 | 2 ms |
| __create | 732 | 2 ms |
| __url | 259 | 2 ms |
| __cookieSet | 3 | 1 ms |
| __connected | 1649 | 1 ms |
| __setHtml | 16 | 1 ms |
| __namespace | 948 | 1 ms |
| __computed | 4 | 1 ms |
| __child | 688 | 1 ms |
| __sibling | 621 | 1 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 837 ms</summary>

74 requests, 3,492 KiB decoded, up to 26 at once; network busy 84 ms, summed 623 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 3,626 ms | 484 |
| js.turn | 1,046 ms | 962 |
| net.headers | 578 ms | 74 |
| style | 165 ms | 972 |
| js.script | 142 ms | 35 |
| layout | 122 ms | 972 |
| text | 78 ms | 898 |
| net.body | 44 ms | 74 |
| construct | 34 ms | 972 |
| parse | 20 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 344 ms | 417 ms | timer |
| js.turn | 125 ms | 255 ms | timer |
| js.turn | 124 ms | 1,235 ms | timer |
| frame | 90 ms | 762 ms |  |
| text | 51 ms | 779 ms |  |
| js.script | 36 ms | 113 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| js.turn | 34 ms | 114 ms | https://duckduckgo.com/ |
| frame | 27 ms | 39 ms |  |
| js.turn | 26 ms | 1,048 ms | timer |
| frame | 23 ms | 231 ms |  |
| js.turn | 20 ms | 381 ms | response |
| parse | 20 ms | 18 ms | https://duckduckgo.com/ |
| net.headers | 15 ms | 0 ms | https://duckduckgo.com/ |
| net.headers | 15 ms | 39 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/28-kyxhsh6gh2.js |
| net.headers | 15 ms | 39 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/187szxdtjwt-d.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 5300 | 405 ms |
| __runScript | 4 | 58 ms |
| __matches | 5304 | 31 ms |
| __setAttr | 5454 | 30 ms |
| __root | 10609 | 17 ms |
| __parent | 15100 | 14 ms |
| __getAttr | 6285 | 11 ms |
| __tag | 7628 | 6 ms |
| __create | 1715 | 4 ms |
| __insert | 1679 | 4 ms |
| __url | 713 | 3 ms |
| __kind | 2330 | 2 ms |
| __computed | 24 | 2 ms |
| __connected | 1726 | 1 ms |
| __namespace | 1483 | 1 ms |
| __outer | 436 | 1 ms |
| __queryOne | 142 | 0 ms |
| __rect | 16 | 0 ms |
| __text | 197 | 0 ms |
| __setText | 92 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 1,086 ms</summary>

14 requests, 2,694 KiB decoded, up to 5 at once; network busy 303 ms, summed 378 ms; protocols {'HTTP/2.0': 14}.

| step | total | times |
|---|---|---|
| js.turn | 779 ms | 84 |
| net.headers | 346 ms | 14 |
| js.script | 303 ms | 15 |
| frame | 101 ms | 19 |
| net.body | 32 ms | 14 |
| parse | 20 ms | 1 |
| style | 17 ms | 45 |
| text | 13 ms | 27 |
| layout | 5 ms | 47 |
| construct | 3 ms | 47 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 244 ms | 331 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 239 ms | 336 ms | https://www.google.com/ |
| js.turn | 163 ms | 693 ms | timer |
| js.turn | 155 ms | 870 ms | response |
| net.headers | 125 ms | 114 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 98 ms | 581 ms | timer |
| net.headers | 88 ms | 0 ms | https://www.google.com/ |
| js.script | 45 ms | 282 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.turn | 44 ms | 283 ms | https://www.google.com/ |
| js.turn | 33 ms | 1,054 ms | response |
| net.headers | 27 ms | 107 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| net.headers | 21 ms | 114 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| parse | 20 ms | 93 ms | https://www.google.com/ |
| net.headers | 18 ms | 598 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 16 ms | 109 ms | https://fonts.gstatic.com/s/googlesans/v29/4UaGrENHsxJlGDuGo1OIlL3Owp4.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 243 ms |
| __query | 435 | 11 ms |
| __computed | 126 | 10 ms |
| __getAttr | 9399 | 8 ms |
| __parent | 9098 | 6 ms |
| __insert | 32 | 4 ms |
| __matches | 604 | 2 ms |
| __rect | 68 | 1 ms |
| __queryOne | 140 | 1 ms |
| __url | 202 | 1 ms |
| __root | 1024 | 1 ms |
| __setHtml | 9 | 1 ms |
| __setAttr | 168 | 1 ms |
| __tag | 763 | 1 ms |
| __connected | 578 | 0 ms |
| __setText | 2 | 0 ms |
| __kind | 446 | 0 ms |
| __namespace | 223 | 0 ms |
| __create | 36 | 0 ms |
| __getHtml | 66 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,243 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 184 ms, summed 217 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| js.turn | 262 ms | 42 |
| net.headers | 162 ms | 6 |
| frame | 75 ms | 16 |
| net.body | 56 ms | 6 |
| js.script | 53 ms | 2 |
| text | 14 ms | 19 |
| parse | 12 ms | 1 |
| style | 2 ms | 29 |
| layout | 2 ms | 30 |
| construct | 1 ms | 30 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 167 ms | 3,161 ms | timer |
| js.turn | 53 ms | 107 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 53 ms | 107 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.body | 51 ms | 3,192 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 46 ms | 0 ms | https://stringmanolo.qzz.io/ |
| net.headers | 37 ms | 77 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 31 ms | 3,161 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| js.turn | 22 ms | 3,333 ms | timer |
| net.headers | 22 ms | 59 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| frame | 21 ms | 177 ms |  |
| net.headers | 18 ms | 58 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| js.turn | 12 ms | 165 ms | timer |
| text | 12 ms | 178 ms |  |
| parse | 12 ms | 47 ms | https://stringmanolo.qzz.io/ |
| net.headers | 8 ms | 77 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 187 ms |
| __setAttr | 258 | 1 ms |
| __cookieSet | 5 | 1 ms |
| __getAttr | 529 | 1 ms |
| __url | 84 | 1 ms |
| __setText | 55 | 0 ms |
| __query | 46 | 0 ms |
| __insert | 97 | 0 ms |
| __matches | 56 | 0 ms |
| __root | 369 | 0 ms |
| __tag | 400 | 0 ms |
| __create | 96 | 0 ms |
| __queryOne | 23 | 0 ms |
| __parent | 261 | 0 ms |
| __children | 110 | 0 ms |
| __kind | 173 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __connected | 103 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 318 ms</summary>

18 requests, 1,235 KiB decoded, up to 3 at once; network busy 112 ms, summed 124 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 340 ms | 463 |
| js.script | 247 ms | 4 |
| net.headers | 117 ms | 18 |
| frame | 31 ms | 6 |
| parse | 13 ms | 1 |
| text | 9 ms | 9 |
| net.body | 7 ms | 18 |
| style | 3 ms | 12 |
| construct | 2 ms | 12 |
| layout | 1 ms | 12 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 245 ms | 72 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 233 ms | 72 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 21 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| parse | 13 ms | 21 ms | https://stringmanolo.github.io/KyaniteChat/ |
| net.headers | 12 ms | 150 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 11 ms | 305 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| frame | 10 ms | 319 ms |  |
| net.headers | 9 ms | 33 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |
| frame | 8 ms | 43 ms |  |
| net.headers | 8 ms | 35 ms | https://stringmanolo.github.io/KyaniteChat/invite.js |
| frame | 7 ms | 0 ms |  |
| net.headers | 6 ms | 95 ms | https://stringmanolo.github.io/KyaniteChat/modules/vault.js |
| net.headers | 5 ms | 109 ms | https://stringmanolo.github.io/KyaniteChat/i18n.js |
| net.headers | 5 ms | 116 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 5 ms | 293 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 11,456 ms |
| __query | 20875 | 156 ms |
| __getAttr | 38364 | 64 ms |
| __getText | 9815 | 16 ms |
| __matches | 1914 | 16 ms |
| __root | 2749 | 8 ms |
| __computed | 1 | 6 ms |
| __rect | 8 | 4 ms |
| __parent | 2198 | 2 ms |
| __setText | 348 | 1 ms |
| __children | 903 | 1 ms |
| __setHtml | 23 | 1 ms |
| __queryOne | 110 | 1 ms |
| __crypto | 15 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __tag | 859 | 1 ms |
| __wasmSpan | 422 | 1 ms |
| __kind | 738 | 0 ms |
| __setAttr | 210 | 0 ms |
| __setValue | 3 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 4,291 ms</summary>

73 requests, 7,135 KiB decoded, up to 37 at once; network busy 2,148 ms, summed 4,759 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| js.turn | 4,379 ms | 1894 |
| net.headers | 4,195 ms | 73 |
| frame | 3,454 ms | 1287 |
| js.script | 1,246 ms | 23 |
| net.body | 564 ms | 73 |
| style | 150 ms | 2579 |
| layout | 118 ms | 2579 |
| text | 100 ms | 1392 |
| construct | 33 ms | 2579 |
| parse | 23 ms | 1 |
| media.decode.video | 8 ms | 2 |
| media.decode.audio | 1 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,024 ms | 3,467 ms | timer |
| js.turn | 881 ms | 2,573 ms | response |
| js.turn | 696 ms | 422 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 696 ms | 422 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 458 ms | 3,469 ms | https://sonar.viously.com/2970976839729/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 454 ms | 4,497 ms | timer |
| net.headers | 442 ms | 623 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 395 ms | 3,048 ms | https://cdn.viously.com/js/sdk/boot.js |
| js.turn | 368 ms | 1,469 ms | __loaded |
| net.body | 236 ms | 3,928 ms | https://sonar.viously.com/2970976839729/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 196 ms | 224 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 196 ms | 224 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| js.script | 138 ms | 1,118 ms | https://www.w3schools.com/html/html5_video.asp#inline-6 |
| js.turn | 138 ms | 1,118 ms | https://www.w3schools.com/html/html5_video.asp |
| net.body | 104 ms | 131 ms | https://www.w3schools.com/html/mov_bbb.mp4 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 2,488 ms |
| __query | 4780 | 731 ms |
| __child | 151581 | 114 ms |
| __parent | 173733 | 101 ms |
| __sibling | 128552 | 95 ms |
| __rect | 376 | 78 ms |
| __namespace | 63030 | 53 ms |
| __tag | 72042 | 50 ms |
| __children | 5607 | 49 ms |
| __utf8Decode | 6 | 29 ms |
| __matches | 4724 | 27 ms |
| __root | 23878 | 25 ms |
| __getAttr | 22710 | 23 ms |
| __queryOne | 396 | 21 ms |
| __url | 2579 | 9 ms |
| __setHtml | 227 | 8 ms |
| __setAttr | 3607 | 7 ms |
| __attrNames | 4248 | 7 ms |
| __kind | 9360 | 6 ms |
| __create | 2681 | 5 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 7,793 ms</summary>

120 requests, 21,608 KiB decoded, up to 42 at once; network busy 1,083 ms, summed 6,051 ms; protocols {'HTTP/2.0': 120}.

| step | total | times |
|---|---|---|
| js.turn | 8,091 ms | 999 |
| net.headers | 5,229 ms | 120 |
| js.script | 1,896 ms | 47 |
| frame | 1,722 ms | 241 |
| net.body | 822 ms | 120 |
| style | 180 ms | 680 |
| layout | 164 ms | 691 |
| text | 104 ms | 424 |
| construct | 52 ms | 691 |
| parse | 16 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,524 ms | 3,501 ms | timer |
| js.script | 1,222 ms | 1,422 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 1,218 ms | 1,427 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| net.body | 507 ms | 114 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 468 ms | 5,106 ms | timer |
| js.script | 405 ms | 908 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 396 ms | 917 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 391 ms | 5,750 ms | response |
| js.turn | 304 ms | 8,031 ms | response |
| js.turn | 277 ms | 7,583 ms | timer |
| js.turn | 234 ms | 3,246 ms | timer |
| js.turn | 217 ms | 2,831 ms | timer |
| js.turn | 194 ms | 6,684 ms | timer |
| net.headers | 168 ms | 639 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| net.body | 163 ms | 651 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 7215 | 2,113 ms |
| __runScript | 9 | 1,234 ms |
| __rect | 1825 | 293 ms |
| __tag | 75439 | 59 ms |
| __parent | 85706 | 58 ms |
| __getAttr | 51738 | 54 ms |
| __matches | 18116 | 43 ms |
| __namespace | 42809 | 37 ms |
| __setAttr | 9481 | 37 ms |
| __sibling | 33454 | 24 ms |
| __insert | 6924 | 20 ms |
| __computed | 565 | 18 ms |
| __root | 16468 | 18 ms |
| __connected | 23136 | 17 ms |
| __setHtml | 303 | 16 ms |
| __child | 17774 | 14 ms |
| __create | 3500 | 11 ms |
| __kind | 12365 | 9 ms |
| __queryOne | 195 | 8 ms |
| __utf8Decode | 261 | 6 ms |

missing APIs the scripts mention: document.createElement('div').showPopover, globalThis.EventSource, globalThis.WebGLRenderingContext, navigator.mediaCapabilities, navigator.mediaSession, navigator.serviceWorker

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | chromium | with debug | True | True | 21.2 | True |
| youtube | chromium | with debug | False | False | 0.0 | True |
| w3schools-video | firefox | with debug | True | True | 20.1 | True |
| youtube | firefox | with debug | False | False | 0.0 | True |
| w3schools-video | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | without debug | False | False | n/a | True |

### Errors

| site | errors | distinct | in Chromium | in Firefox |
|---|---|---|---|---|
| google | 1 | 1 | 0 | 0 |
| w3schools-video | 1 | 1 | 333 | 196 |

<details><summary>google</summary>

```
1 x [js error] TypeError: cannot read property 'insertRule' of undefined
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
| example | 47 ms | 69 ms | 55 ms | 59 ms | 25% slower than Chromium | 16% slower than Firefox | ok |
| github | 34 ms | 1,301 ms | 629 ms | 627 ms | 107% slower than Chromium | 107% slower than Firefox | ok |
| duckduckgo | 67 ms | 468 ms | 260 ms | 272 ms | 80% slower than Chromium | 72% slower than Firefox | ok |
| google | 147 ms | 791 ms | 1,232 ms | 1,269 ms | 56% faster than Chromium | 60% faster than Firefox | ok |
| stringmanolo | 59 ms | 3,206 ms | 3,272 ms | 3,284 ms | 2% faster than Chromium | 2% faster than Firefox | ok |
| kyanitechat | 50 ms | 324 ms | 150 ms | 155 ms | 115% slower than Chromium | 108% slower than Firefox | ok |
| w3schools-video | 158 ms | 4,933 ms | 44,865 ms | 45,023 ms | not comparable | not comparable | ok |
| youtube | 709 ms | 5,802 ms | 2,094 ms | 3,303 ms | 177% slower than Chromium | 76% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| js-regex | 65 ms | 8 ms | 13 ms | 712% slower than Chromium | 400% slower than Firefox |
| dom-query | 58 ms | 7 ms | 9 ms | 695% slower than Chromium | 544% slower than Firefox |
| dom-create | 32 ms | 5 ms | 5 ms | 504% slower than Chromium | 540% slower than Firefox |
| js-json | 47 ms | 10 ms | 13 ms | 380% slower than Chromium | 262% slower than Firefox |
| js-loop | 215 ms | 45 ms | 31 ms | 376% slower than Chromium | 594% slower than Firefox |
| js-calls | 5 ms | 2 ms | 2 ms | 194% slower than Chromium | 150% slower than Firefox |
| js-array-sort | 47 ms | 19 ms | 4 ms | 149% slower than Chromium | 1075% slower than Firefox |
| layout-table | 40 ms | 18 ms | 30 ms | 124% slower than Chromium | 34% slower than Firefox |
| layout-grid | 37 ms | 17 ms | 29 ms | 121% slower than Chromium | 29% slower than Firefox |
| css-text-shadow | 30 ms | 14 ms | 29 ms | 118% slower than Chromium | 6% slower than Firefox |
| css-box-shadow | 32 ms | 16 ms | 27 ms | 98% slower than Chromium | 18% slower than Firefox |
| css-opacity | 30 ms | 15 ms | 27 ms | 96% slower than Chromium | 12% slower than Firefox |
| layout-inline-block | 30 ms | 16 ms | 26 ms | 92% slower than Chromium | 15% slower than Firefox |
| js-strings | 19 ms | 10 ms | 9 ms | 90% slower than Chromium | 111% slower than Firefox |
| css-position-sticky | 30 ms | 16 ms | 30 ms | 88% slower than Chromium | 2% slower than Firefox |
| css-transform | 30 ms | 16 ms | 28 ms | 87% slower than Chromium | 7% slower than Firefox |
| css-selectors | 42 ms | 23 ms | 32 ms | 86% slower than Chromium | 31% slower than Firefox |
| layout-flex | 34 ms | 19 ms | 28 ms | 79% slower than Chromium | 21% slower than Firefox |
| css-filter-blur | 30 ms | 17 ms | 27 ms | 75% slower than Chromium | 11% slower than Firefox |
| css-border-radius | 30 ms | 17 ms | 28 ms | 74% slower than Chromium | 8% slower than Firefox |
| layout-block | 30 ms | 19 ms | 28 ms | 61% slower than Chromium | 9% slower than Firefox |
| css-gradient | 30 ms | 19 ms | 26 ms | 61% slower than Chromium | 14% slower than Firefox |
| css-plain | 30 ms | 20 ms | 29 ms | 54% slower than Chromium | 4% slower than Firefox |
| dom-style-reflow | 21 ms | 14 ms | 8 ms | 47% slower than Chromium | 162% slower than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| js.turn | 16,921 ms |
| net.headers | 12,966 ms |
| frame | 9,855 ms |
| js.script | 3,878 ms |
| net.body | 1,980 ms |
| text | 487 ms |
| style | 404 ms |
| layout | 353 ms |
| parse | 283 ms |
| construct | 121 ms |
| media.decode.video | 5 ms |
| media.decode.audio | 0 ms |

<details><summary>example: 69 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 50 ms, summed 50 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 50 ms | 2 |
| frame | 20 ms | 7 |
| parse | 7 ms | 1 |
| text | 3 ms | 7 |
| construct | 3 ms | 11 |
| style | 1 ms | 14 |
| js.turn | 0 ms | 7 |
| layout | 0 ms | 14 |
| js.script | 0 ms | 1 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 37 ms | 0 ms | https://example.com/ |
| net.headers | 12 ms | 45 ms | https://example.com/s.js |
| parse | 7 ms | 38 ms | https://example.com/ |
| frame | 6 ms | 0 ms |  |
| frame | 6 ms | 69 ms |  |
| construct | 3 ms | 0 ms |  |
| frame | 2 ms | 45 ms |  |
| frame | 2 ms | 74 ms |  |
| frame | 2 ms | 77 ms |  |
| text | 2 ms | 69 ms |  |
| frame | 1 ms | 47 ms |  |
| frame | 1 ms | 7 ms |  |
| text | 1 ms | 45 ms |  |
| text | 0 ms | 3 ms |  |
| style | 0 ms | -0 ms |  |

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
| __connected | 9 | 0 ms |
| __document | 1 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __setAttr | 1 | 0 ms |
| __queryOne | 1 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 1,301 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 509 ms, summed 1,997 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 1,666 ms | 108 |
| js.turn | 977 ms | 121 |
| js.script | 560 ms | 6 |
| net.body | 331 ms | 108 |
| frame | 285 ms | 56 |
| text | 65 ms | 23 |
| style | 60 ms | 90 |
| layout | 12 ms | 92 |
| parse | 12 ms | 1 |
| construct | 8 ms | 83 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 371 ms | 363 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 371 ms | 363 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 205 ms | 780 ms | timer |
| js.turn | 178 ms | 175 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 178 ms | 175 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 122 ms | 992 ms | timer |
| frame | 66 ms | 96 ms |  |
| net.headers | 52 ms | 27 ms | https://github.githubassets.com/assets/code-view.bba9de0cc81e71ba.module.css |
| net.headers | 52 ms | 27 ms | https://github.githubassets.com/assets/38963.3fa46f47cc7b4aee.module.css |
| net.headers | 51 ms | 28 ms | https://avatars.githubusercontent.com/u/56775178?s=60&v=4 |
| net.headers | 47 ms | 27 ms | https://github.githubassets.com/assets/59932.b158e3382767a098.module.css |
| net.headers | 45 ms | 26 ms | https://github.githubassets.com/assets/primer-primitives-83ab4ca727f90dd3.css |
| net.headers | 44 ms | 27 ms | https://github.githubassets.com/assets/platform-025c223913033b6d.webp |
| net.headers | 44 ms | 27 ms | https://github.githubassets.com/assets/react-core.909cf0d8da539007.module.css |
| net.headers | 44 ms | 27 ms | https://github.githubassets.com/assets/7207.110f44a664d3f8cb.module.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 665 | 27 ms |
| __matches | 8497 | 9 ms |
| __parent | 26701 | 9 ms |
| __queryOne | 274 | 4 ms |
| __getAttr | 5599 | 3 ms |
| __tag | 5953 | 3 ms |
| __root | 4966 | 2 ms |
| __rect | 51 | 1 ms |
| __cookieSet | 3 | 1 ms |
| __setAttr | 524 | 1 ms |
| __kind | 2235 | 1 ms |
| __namespace | 1499 | 1 ms |
| __url | 256 | 1 ms |
| __child | 1161 | 1 ms |
| __sibling | 1248 | 1 ms |
| __computed | 4 | 1 ms |
| __insert | 198 | 0 ms |
| __getText | 351 | 0 ms |
| __create | 195 | 0 ms |
| __setText | 74 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 468 ms</summary>

74 requests, 3,492 KiB decoded, up to 26 at once; network busy 82 ms, summed 407 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 4,151 ms | 707 |
| js.turn | 556 ms | 1253 |
| net.headers | 381 ms | 74 |
| style | 108 ms | 1418 |
| js.script | 80 ms | 35 |
| layout | 69 ms | 1418 |
| text | 47 ms | 39 |
| construct | 29 ms | 1418 |
| net.body | 26 ms | 74 |
| parse | 12 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 157 ms | 266 ms | timer |
| js.turn | 68 ms | 176 ms | timer |
| js.turn | 65 ms | 648 ms | timer |
| frame | 54 ms | 424 ms |  |
| net.headers | 38 ms | 0 ms | https://duckduckgo.com/ |
| text | 32 ms | 434 ms |  |
| js.script | 20 ms | 94 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| js.turn | 19 ms | 95 ms | https://duckduckgo.com/ |
| js.turn | 16 ms | 559 ms | timer |
| frame | 16 ms | 160 ms |  |
| frame | 14 ms | 53 ms |  |
| parse | 12 ms | 40 ms | https://duckduckgo.com/ |
| js.turn | 11 ms | 244 ms | response |
| frame | 10 ms | 256 ms |  |
| net.headers | 9 ms | 53 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/1quxtjynwtjwx.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 5781 | 206 ms |
| __runScript | 4 | 35 ms |
| __setAttr | 5507 | 16 ms |
| __matches | 5785 | 13 ms |
| __root | 11090 | 8 ms |
| __parent | 15418 | 7 ms |
| __getAttr | 6391 | 5 ms |
| __tag | 7628 | 3 ms |
| __insert | 1679 | 2 ms |
| __create | 1715 | 2 ms |
| __url | 714 | 1 ms |
| __computed | 24 | 1 ms |
| __kind | 2330 | 1 ms |
| __namespace | 1483 | 1 ms |
| __connected | 1726 | 1 ms |
| __outer | 436 | 0 ms |
| __rect | 16 | 0 ms |
| __queryOne | 142 | 0 ms |
| __getText | 77 | 0 ms |
| __text | 197 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 791 ms</summary>

13 requests, 2,696 KiB decoded, up to 5 at once; network busy 361 ms, summed 503 ms; protocols {'HTTP/2.0': 13}.

| step | total | times |
|---|---|---|
| js.turn | 551 ms | 105 |
| net.headers | 414 ms | 13 |
| js.script | 164 ms | 16 |
| net.body | 89 ms | 13 |
| frame | 74 ms | 27 |
| parse | 11 ms | 1 |
| style | 9 ms | 52 |
| text | 8 ms | 24 |
| layout | 3 ms | 62 |
| construct | 2 ms | 60 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 258 ms | 473 ms | timer |
| js.script | 131 ms | 241 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 127 ms | 245 ms | https://www.google.com/ |
| net.headers | 121 ms | 0 ms | https://www.google.com/ |
| js.turn | 90 ms | 376 ms | timer |
| net.headers | 40 ms | 145 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| net.headers | 39 ms | 145 ms | https://fonts.gstatic.com/s/googlesans/v29/4UaGrENHsxJlGDuGo1OIlL3Owp4.woff2 |
| net.headers | 38 ms | 492 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 38 ms | 148 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| net.headers | 31 ms | 144 ms | https://www.google.com/xjs/_/ss/k=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAAAACAAAAAAAAAAAQAAAAAAAAAAAAAAAAA |
| js.turn | 30 ms | 761 ms | response |
| net.headers | 29 ms | 652 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| js.script | 25 ms | 214 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.turn | 24 ms | 215 ms | https://www.google.com/ |
| net.body | 23 ms | 399 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 164 ms |
| __query | 444 | 6 ms |
| __computed | 126 | 5 ms |
| __getAttr | 9345 | 5 ms |
| __parent | 9031 | 3 ms |
| __insert | 33 | 2 ms |
| __rect | 68 | 2 ms |
| __matches | 620 | 1 ms |
| __queryOne | 134 | 1 ms |
| __url | 196 | 1 ms |
| __setHtml | 9 | 1 ms |
| __root | 1018 | 0 ms |
| __setAttr | 180 | 0 ms |
| __tag | 732 | 0 ms |
| __connected | 573 | 0 ms |
| __setText | 2 | 0 ms |
| __kind | 445 | 0 ms |
| __namespace | 194 | 0 ms |
| __getHtml | 67 | 0 ms |
| __removeAttr | 95 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,206 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 167 ms, summed 217 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| net.headers | 178 ms | 6 |
| js.turn | 173 ms | 46 |
| frame | 47 ms | 18 |
| net.body | 39 ms | 6 |
| js.script | 29 ms | 2 |
| text | 9 ms | 12 |
| parse | 7 ms | 1 |
| style | 1 ms | 30 |
| layout | 1 ms | 34 |
| construct | 1 ms | 31 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 124 ms | 3,126 ms | timer |
| net.headers | 50 ms | 3,126 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 45 ms | 0 ms | https://stringmanolo.qzz.io/ |
| net.body | 30 ms | 3,176 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| js.turn | 28 ms | 97 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 28 ms | 97 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 28 ms | 66 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 24 ms | 53 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 18 ms | 66 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| net.headers | 13 ms | 53 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| frame | 12 ms | 136 ms |  |
| js.turn | 11 ms | 3,253 ms | timer |
| text | 8 ms | 136 ms |  |
| net.body | 7 ms | 77 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| parse | 7 ms | 46 ms | https://stringmanolo.qzz.io/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 102 ms |
| __cookieSet | 5 | 1 ms |
| __setAttr | 258 | 1 ms |
| __getAttr | 529 | 0 ms |
| __query | 50 | 0 ms |
| __setText | 55 | 0 ms |
| __url | 84 | 0 ms |
| __insert | 97 | 0 ms |
| __tag | 400 | 0 ms |
| __root | 373 | 0 ms |
| __matches | 60 | 0 ms |
| __create | 96 | 0 ms |
| __parent | 261 | 0 ms |
| __kind | 173 | 0 ms |
| __queryOne | 23 | 0 ms |
| __children | 110 | 0 ms |
| __connected | 103 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 324 ms</summary>

18 requests, 1,235 KiB decoded, up to 3 at once; network busy 211 ms, summed 237 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 4,447 ms | 482 |
| js.script | 250 ms | 4 |
| net.headers | 224 ms | 18 |
| frame | 22 ms | 8 |
| net.body | 13 ms | 18 |
| parse | 8 ms | 1 |
| text | 6 ms | 12 |
| style | 2 ms | 20 |
| construct | 1 ms | 21 |
| layout | 1 ms | 21 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 4,179 ms | 344 ms | __deliver |
| js.script | 249 ms | 74 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 234 ms | 74 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 40 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 22 ms | 103 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| net.headers | 15 ms | 302 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 15 ms | 136 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 14 ms | 162 ms | https://stringmanolo.github.io/KyaniteChat/modules/onion-transport.js |
| net.headers | 13 ms | 186 ms | https://stringmanolo.github.io/KyaniteChat/admin.js |
| net.headers | 12 ms | 218 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| net.headers | 11 ms | 308 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 9 ms | 48 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 9 ms | 77 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |
| net.headers | 9 ms | 176 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-torrent.js |
| net.headers | 9 ms | 47 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 8,461 ms |
| __query | 21612 | 50 ms |
| __getAttr | 39704 | 20 ms |
| __getText | 10150 | 5 ms |
| __computed | 1 | 4 ms |
| __matches | 1981 | 3 ms |
| __rect | 9 | 2 ms |
| __root | 2820 | 2 ms |
| __parent | 2208 | 1 ms |
| __setHtml | 25 | 1 ms |
| __queryOne | 113 | 0 ms |
| __setText | 349 | 0 ms |
| __children | 911 | 0 ms |
| __crypto | 15 | 0 ms |
| __wasmCompile | 3 | 0 ms |
| __tag | 867 | 0 ms |
| __wasmSpan | 422 | 0 ms |
| __kind | 745 | 0 ms |
| __setAttr | 210 | 0 ms |
| __setValue | 3 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 4,933 ms</summary>

73 requests, 7,167 KiB decoded, up to 43 at once; network busy 3,094 ms, summed 4,783 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| js.turn | 4,322 ms | 2360 |
| net.headers | 4,201 ms | 73 |
| frame | 3,284 ms | 1900 |
| js.script | 1,231 ms | 23 |
| net.body | 582 ms | 73 |
| style | 88 ms | 3804 |
| layout | 83 ms | 3804 |
| text | 61 ms | 30 |
| construct | 28 ms | 3527 |
| parse | 13 ms | 1 |
| media.decode.video | 5 ms | 2 |
| media.decode.audio | 0 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,363 ms | 3,674 ms | timer |
| js.turn | 919 ms | 2,748 ms | response |
| js.turn | 888 ms | 363 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 888 ms | 363 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 704 ms | 511 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 697 ms | 3,676 ms | https://sonar.viously.com/6036032727361/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 630 ms | 3,023 ms | https://cdn.viously.com/js/sdk/boot.js |
| net.body | 380 ms | 4,372 ms | https://sonar.viously.com/6036032727361/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 252 ms | 5,041 ms | timer |
| js.turn | 187 ms | 1,464 ms | __loaded |
| net.headers | 154 ms | 4,765 ms | https://cdn.viously.com/js/sdk/meta.js |
| net.headers | 140 ms | 0 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 129 ms | 233 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| js.turn | 129 ms | 233 ms | https://www.w3schools.com/html/html5_video.asp |
| js.turn | 86 ms | 1,251 ms | https://www.w3schools.com/html/html5_video.asp |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 3,246 ms |
| __query | 7039 | 870 ms |
| __child | 151581 | 62 ms |
| __parent | 173843 | 60 ms |
| __sibling | 128552 | 55 ms |
| __rect | 376 | 47 ms |
| __tag | 72338 | 31 ms |
| __namespace | 63030 | 29 ms |
| __children | 5607 | 26 ms |
| __matches | 6991 | 20 ms |
| __root | 26135 | 17 ms |
| __queryOne | 404 | 14 ms |
| __getAttr | 22932 | 13 ms |
| __url | 2579 | 5 ms |
| __setHtml | 227 | 4 ms |
| __setAttr | 3755 | 4 ms |
| __kind | 9508 | 3 ms |
| __attrNames | 4248 | 3 ms |
| __create | 2829 | 3 ms |
| __insert | 220 | 1 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 5,802 ms</summary>

131 requests, 22,059 KiB decoded, up to 42 at once; network busy 1,411 ms, summed 6,735 ms; protocols {'HTTP/2.0': 131}.

| step | total | times |
|---|---|---|
| net.headers | 5,837 ms | 131 |
| js.turn | 5,372 ms | 1300 |
| frame | 1,473 ms | 291 |
| js.script | 1,044 ms | 47 |
| net.body | 897 ms | 131 |
| text | 106 ms | 137 |
| style | 102 ms | 542 |
| layout | 68 ms | 783 |
| construct | 26 ms | 780 |
| parse | 9 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 912 ms | 2,370 ms | timer |
| js.script | 629 ms | 1,153 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 625 ms | 1,156 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 502 ms | 5,266 ms | response |
| net.body | 486 ms | 210 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 364 ms | 4,901 ms | response |
| js.script | 217 ms | 864 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 212 ms | 3,292 ms | timer |
| js.turn | 210 ms | 3,594 ms | response |
| net.headers | 210 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 209 ms | 872 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 192 ms | 5,872 ms | response |
| js.turn | 135 ms | 2,232 ms | timer |
| js.turn | 134 ms | 1,919 ms | timer |
| js.turn | 103 ms | 4,454 ms | timer |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 8610 | 1,730 ms |
| __runScript | 9 | 746 ms |
| __rect | 2159 | 117 ms |
| __tag | 106635 | 47 ms |
| __parent | 112291 | 42 ms |
| __getAttr | 70680 | 39 ms |
| __namespace | 61949 | 29 ms |
| __matches | 20841 | 28 ms |
| __setAttr | 13853 | 24 ms |
| __sibling | 37268 | 15 ms |
| __connected | 37948 | 15 ms |
| __insert | 11064 | 14 ms |
| __root | 27138 | 14 ms |
| __computed | 905 | 11 ms |
| __setHtml | 298 | 9 ms |
| __child | 19893 | 9 ms |
| __create | 5646 | 7 ms |
| __utf8Decode | 275 | 7 ms |
| __kind | 16641 | 6 ms |
| __text | 3518 | 4 ms |

missing APIs the scripts mention: document.createElement('div').showPopover, globalThis.EventSource, globalThis.WebGLRenderingContext, navigator.mediaCapabilities, navigator.mediaSession, navigator.serviceWorker

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | chromium | with debug | True | True | 20.8 | True |
| youtube | chromium | with debug | False | False | 0.0 | True |
| w3schools-video | firefox | with debug | True | True | 20.1 | True |
| youtube | firefox | with debug | False | False | 0.0 | True |
| w3schools-video | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | without debug | False | False | n/a | True |

### Errors

| site | errors | distinct | in Chromium | in Firefox |
|---|---|---|---|---|
| google | 1 | 1 | 0 | 0 |
| w3schools-video | 1 | 1 | 426 | 255 |

<details><summary>google</summary>

```
1 x [js error] TypeError: cannot read property 'insertRule' of undefined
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
| example | 97 ms | 125 ms | 80 ms | 80 ms | 57% slower than Chromium | 57% slower than Firefox | ok |
| github | 123 ms | 2,411 ms | 1,199 ms | 1,167 ms | 101% slower than Chromium | 107% slower than Firefox | ok |
| duckduckgo | 128 ms | 999 ms | 601 ms | 654 ms | 66% slower than Chromium | 53% slower than Firefox | ok |
| google | 218 ms | 1,384 ms | 1,297 ms | 1,327 ms | 7% slower than Chromium | 4% slower than Firefox | ok |
| stringmanolo | 116 ms | 3,315 ms | 3,338 ms | 3,435 ms | 1% faster than Chromium | 4% faster than Firefox | ok |
| kyanitechat | 99 ms | 543 ms | 246 ms | 342 ms | 120% slower than Chromium | 59% slower than Firefox | ok |
| w3schools-video | 172 ms | 4,411 ms | 43,103 ms | 45,048 ms | not comparable | not comparable | ok |
| youtube | 705 ms | 8,844 ms | 3,067 ms | 5,749 ms | 188% slower than Chromium | 54% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| js-regex | 151 ms | 18 ms | 16 ms | 730% slower than Chromium | 844% slower than Firefox |
| dom-create | 79 ms | 12 ms | 10 ms | 587% slower than Chromium | 690% slower than Firefox |
| dom-query | 133 ms | 23 ms | 17 ms | 486% slower than Chromium | 682% slower than Firefox |
| js-loop | 538 ms | 97 ms | 41 ms | 457% slower than Chromium | 1212% slower than Firefox |
| js-json | 119 ms | 24 ms | 29 ms | 406% slower than Chromium | 310% slower than Firefox |
| js-calls | 12 ms | 3 ms | 2 ms | 287% slower than Chromium | 500% slower than Firefox |
| js-array-sort | 134 ms | 36 ms | 10 ms | 277% slower than Chromium | 1240% slower than Firefox |
| js-strings | 50 ms | 22 ms | 20 ms | 123% slower than Chromium | 150% slower than Firefox |
| layout-table | 77 ms | 46 ms | 72 ms | 66% slower than Chromium | 8% slower than Firefox |
| css-box-shadow | 67 ms | 41 ms | 78 ms | 64% slower than Chromium | 16% faster than Firefox |
| layout-flex | 59 ms | 36 ms | 67 ms | 64% slower than Chromium | 15% faster than Firefox |
| layout-grid | 68 ms | 42 ms | 66 ms | 62% slower than Chromium | 2% slower than Firefox |
| dom-style-reflow | 49 ms | 32 ms | 15 ms | 52% slower than Chromium | 227% slower than Firefox |
| css-selectors | 76 ms | 50 ms | 62 ms | 50% slower than Chromium | 22% slower than Firefox |
| css-transform | 54 ms | 37 ms | 79 ms | 46% slower than Chromium | 44% faster than Firefox |
| css-position-sticky | 56 ms | 39 ms | 62 ms | 43% slower than Chromium | 11% faster than Firefox |
| css-text-shadow | 53 ms | 37 ms | 77 ms | 41% slower than Chromium | 46% faster than Firefox |
| layout-block | 52 ms | 37 ms | 61 ms | 40% slower than Chromium | 16% faster than Firefox |
| css-gradient | 53 ms | 38 ms | 57 ms | 38% slower than Chromium | 9% faster than Firefox |
| layout-inline-block | 50 ms | 37 ms | 55 ms | 36% slower than Chromium | 9% faster than Firefox |
| css-border-radius | 53 ms | 39 ms | 65 ms | 35% slower than Chromium | 24% faster than Firefox |
| css-plain | 53 ms | 40 ms | 68 ms | 31% slower than Chromium | 30% faster than Firefox |
| css-filter-blur | 52 ms | 41 ms | 72 ms | 28% slower than Chromium | 39% faster than Firefox |
| css-opacity | 52 ms | 47 ms | 64 ms | 10% slower than Chromium | 24% faster than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| js.turn | 20,180 ms |
| net.headers | 17,077 ms |
| frame | 10,282 ms |
| js.script | 6,438 ms |
| net.body | 2,316 ms |
| layout | 698 ms |
| style | 655 ms |
| text | 422 ms |
| construct | 234 ms |
| parse | 137 ms |
| media.decode.video | 6 ms |
| media.decode.audio | 0 ms |

<details><summary>example: 125 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 101 ms, summed 101 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 101 ms | 2 |
| frame | 24 ms | 6 |
| text | 5 ms | 9 |
| construct | 2 ms | 11 |
| style | 2 ms | 13 |
| js.turn | 1 ms | 8 |
| layout | 1 ms | 13 |
| js.script | 1 ms | 1 |
| parse | 1 ms | 1 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 88 ms | 0 ms | https://example.com/ |
| net.headers | 14 ms | 89 ms | https://example.com/s.js |
| frame | 8 ms | 126 ms |  |
| frame | 6 ms | 91 ms |  |
| frame | 4 ms | 135 ms |  |
| frame | 3 ms | 138 ms |  |
| text | 2 ms | 127 ms |  |
| construct | 2 ms | 1 ms |  |
| frame | 2 ms | 97 ms |  |
| text | 1 ms | 92 ms |  |
| text | 1 ms | 3 ms |  |
| frame | 1 ms | 10 ms |  |
| style | 1 ms | -2 ms |  |
| parse | 1 ms | 88 ms | https://example.com/ |
| js.turn | 1 ms | 125 ms | https://example.com/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 9 | 0 ms |
| __query | 10 | 0 ms |
| __insert | 9 | 0 ms |
| __tag | 36 | 0 ms |
| __root | 11 | 0 ms |
| __kind | 15 | 0 ms |
| __create | 2 | 0 ms |
| __document | 1 | 0 ms |
| __children | 5 | 0 ms |
| __connected | 9 | 0 ms |
| __sibling | 6 | 0 ms |
| __setAttr | 1 | 0 ms |
| __queryOne | 1 | 0 ms |
| __parent | 6 | 0 ms |
| __getAttr | 1 | 0 ms |
| __child | 3 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 2,411 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 711 ms, summed 3,934 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 3,418 ms | 108 |
| js.turn | 1,758 ms | 147 |
| js.script | 896 ms | 6 |
| net.body | 516 ms | 108 |
| frame | 483 ms | 64 |
| style | 87 ms | 108 |
| layout | 34 ms | 108 |
| text | 20 ms | 71 |
| parse | 16 ms | 1 |
| construct | 16 ms | 108 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 570 ms | 650 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 570 ms | 650 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 322 ms | 1,625 ms | timer |
| js.turn | 308 ms | 1,280 ms | timer |
| js.turn | 305 ms | 324 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 305 ms | 324 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| net.headers | 144 ms | 102 ms | https://avatars.githubusercontent.com/u/56775178?s=60&v=4 |
| net.headers | 138 ms | 95 ms | https://github.githubassets.com/assets/github-ce3043acec3c407e.css |
| net.headers | 135 ms | 111 ms | https://github.githubassets.com/assets/repositories-e66ef9f60d19bd7d.js |
| net.headers | 132 ms | 111 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| net.headers | 131 ms | 95 ms | https://github.githubassets.com/assets/react-core.909cf0d8da539007.module.css |
| net.headers | 129 ms | 97 ms | https://github.githubassets.com/assets/38963.3fa46f47cc7b4aee.module.css |
| net.headers | 129 ms | 97 ms | https://github.githubassets.com/assets/34019.bd7879412e763660.module.css |
| net.headers | 127 ms | 99 ms | https://github.githubassets.com/assets/changelog-dark-8aa733db00350e61.webp |
| net.headers | 126 ms | 97 ms | https://github.githubassets.com/assets/primer-react-brand-css.8a0eee65c81a9278.module.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __cookieSet | 3 | 188 ms |
| __query | 462 | 51 ms |
| __parent | 27140 | 25 ms |
| __matches | 9159 | 21 ms |
| __root | 17055 | 15 ms |
| __getAttr | 7173 | 10 ms |
| __tag | 8468 | 10 ms |
| __setAttr | 2051 | 8 ms |
| __queryOne | 271 | 7 ms |
| __rect | 74 | 5 ms |
| __insert | 778 | 4 ms |
| __kind | 3008 | 3 ms |
| __create | 732 | 2 ms |
| __url | 259 | 2 ms |
| __connected | 1649 | 2 ms |
| __setHtml | 16 | 2 ms |
| __namespace | 948 | 2 ms |
| __computed | 4 | 1 ms |
| __child | 688 | 1 ms |
| __sibling | 621 | 1 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 999 ms</summary>

74 requests, 3,501 KiB decoded, up to 27 at once; network busy 211 ms, summed 1,061 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 4,281 ms | 284 |
| js.turn | 1,286 ms | 793 |
| net.headers | 867 ms | 74 |
| net.body | 194 ms | 74 |
| js.script | 151 ms | 35 |
| style | 141 ms | 573 |
| layout | 113 ms | 573 |
| construct | 40 ms | 573 |
| text | 15 ms | 401 |
| parse | 10 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 402 ms | 551 ms | timer |
| js.turn | 170 ms | 1,786 ms | timer |
| js.turn | 161 ms | 340 ms | timer |
| net.headers | 77 ms | 0 ms | https://duckduckgo.com/ |
| frame | 57 ms | 959 ms |  |
| js.script | 36 ms | 195 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| js.turn | 35 ms | 196 ms | https://duckduckgo.com/ |
| js.turn | 27 ms | 1,397 ms | timer |
| frame | 22 ms | 98 ms |  |
| js.turn | 22 ms | 504 ms | response |
| frame | 20 ms | 530 ms |  |
| frame | 19 ms | 320 ms |  |
| frame | 19 ms | 124 ms |  |
| frame | 18 ms | 1,726 ms |  |
| net.body | 17 ms | 110 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 3658 | 306 ms |
| __runScript | 4 | 83 ms |
| __setAttr | 5141 | 49 ms |
| __matches | 3664 | 30 ms |
| __root | 8996 | 19 ms |
| __parent | 14475 | 18 ms |
| __getAttr | 6025 | 14 ms |
| __tag | 7208 | 8 ms |
| __insert | 1693 | 5 ms |
| __create | 1666 | 5 ms |
| __url | 713 | 3 ms |
| __kind | 2287 | 2 ms |
| __connected | 1740 | 2 ms |
| __namespace | 1147 | 1 ms |
| __computed | 24 | 1 ms |
| __rect | 18 | 1 ms |
| __queryOne | 136 | 1 ms |
| __outer | 318 | 1 ms |
| __text | 201 | 0 ms |
| __remove | 39 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 1,384 ms</summary>

14 requests, 3,442 KiB decoded, up to 6 at once; network busy 441 ms, summed 701 ms; protocols {'HTTP/2.0': 14}.

| step | total | times |
|---|---|---|
| js.turn | 1,009 ms | 78 |
| net.headers | 628 ms | 14 |
| js.script | 381 ms | 17 |
| frame | 102 ms | 19 |
| net.body | 73 ms | 14 |
| style | 28 ms | 50 |
| parse | 12 ms | 1 |
| layout | 8 ms | 50 |
| construct | 6 ms | 50 |
| text | 5 ms | 33 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 425 ms | 886 ms | timer |
| js.script | 301 ms | 421 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 295 ms | 426 ms | https://www.google.com/ |
| net.headers | 168 ms | 0 ms | https://www.google.com/ |
| js.turn | 141 ms | 728 ms | timer |
| net.headers | 110 ms | 193 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.headers | 63 ms | 184 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| js.script | 61 ms | 355 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.turn | 60 ms | 356 ms | https://www.google.com/ |
| net.headers | 56 ms | 185 ms | https://fonts.gstatic.com/l/font?kit=Yq6P-KqIXTD0t4D9z1ESnKM3-HpFabt0B9NCbApLdGkN-Le66x_YHo73OOwmFCzY9mNlm3ynx |
| net.headers | 48 ms | 185 ms | https://fonts.gstatic.com/s/googlesans/v29/4UaGrENHsxJlGDuGo1OIlL3Owp4.woff2 |
| net.headers | 41 ms | 193 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.turn | 39 ms | 1,345 ms | response |
| net.headers | 35 ms | 745 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.body | 28 ms | 241 ms | https://fonts.gstatic.com/l/font?kit=Yq6P-KqIXTD0t4D9z1ESnKM3-HpFabt0B9NCbApLdGkN-Le66x_YHo73OOwmFCzY9mNlm3ynx |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 287 ms |
| __getAttr | 8262 | 13 ms |
| __query | 339 | 12 ms |
| __computed | 126 | 9 ms |
| __rect | 68 | 9 ms |
| __parent | 7809 | 8 ms |
| __insert | 32 | 5 ms |
| __url | 198 | 2 ms |
| __setAttr | 181 | 2 ms |
| __matches | 413 | 2 ms |
| __queryOne | 130 | 2 ms |
| __root | 847 | 1 ms |
| __setHtml | 9 | 1 ms |
| __tag | 727 | 1 ms |
| __connected | 518 | 1 ms |
| __kind | 437 | 0 ms |
| __setText | 2 | 0 ms |
| __namespace | 196 | 0 ms |
| __create | 36 | 0 ms |
| __removeAttr | 95 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,315 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 248 ms, summed 299 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| js.turn | 291 ms | 41 |
| net.headers | 241 ms | 6 |
| frame | 62 ms | 15 |
| net.body | 58 ms | 6 |
| js.script | 55 ms | 2 |
| construct | 4 ms | 28 |
| text | 3 ms | 17 |
| style | 2 ms | 29 |
| layout | 2 ms | 29 |
| parse | 1 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 182 ms | 3,215 ms | timer |
| net.headers | 102 ms | 0 ms | https://stringmanolo.qzz.io/ |
| js.turn | 55 ms | 162 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 55 ms | 162 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 54 ms | 3,216 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.body | 45 ms | 3,270 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| js.turn | 28 ms | 3,403 ms | timer |
| net.headers | 25 ms | 103 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 24 ms | 125 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 22 ms | 103 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| js.turn | 17 ms | 219 ms | timer |
| net.headers | 14 ms | 125 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| frame | 12 ms | 236 ms |  |
| net.body | 12 ms | 128 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| frame | 6 ms | 262 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 184 ms |
| __cookieSet | 5 | 2 ms |
| __setAttr | 258 | 2 ms |
| __getAttr | 529 | 1 ms |
| __setText | 55 | 1 ms |
| __insert | 97 | 0 ms |
| __url | 84 | 0 ms |
| __query | 45 | 0 ms |
| __tag | 400 | 0 ms |
| __root | 368 | 0 ms |
| __matches | 55 | 0 ms |
| __create | 96 | 0 ms |
| __parent | 261 | 0 ms |
| __children | 110 | 0 ms |
| __kind | 173 | 0 ms |
| __queryOne | 23 | 0 ms |
| __connected | 103 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 543 ms</summary>

18 requests, 1,235 KiB decoded, up to 3 at once; network busy 332 ms, summed 345 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 475 ms | 430 |
| js.script | 412 ms | 4 |
| net.headers | 327 ms | 18 |
| frame | 20 ms | 4 |
| net.body | 18 ms | 18 |
| construct | 4 ms | 10 |
| text | 4 ms | 9 |
| style | 3 ms | 10 |
| parse | 3 ms | 1 |
| layout | 2 ms | 10 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 411 ms | 130 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 388 ms | 130 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 95 ms | 248 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 90 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 23 ms | 518 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 9 ms | 202 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |
| net.headers | 9 ms | 239 ms | https://stringmanolo.github.io/KyaniteChat/modules/sas.js |
| net.headers | 9 ms | 505 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 8 ms | 159 ms | https://stringmanolo.github.io/KyaniteChat/modules/vault.js |
| frame | 8 ms | 550 ms |  |
| net.headers | 8 ms | 179 ms | https://stringmanolo.github.io/KyaniteChat/i18n.js |
| net.headers | 8 ms | 188 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 8 ms | 137 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |
| net.headers | 8 ms | 230 ms | https://stringmanolo.github.io/KyaniteChat/admin.js |
| net.headers | 8 ms | 348 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 11,083 ms |
| __query | 20270 | 114 ms |
| __getAttr | 37264 | 60 ms |
| __matches | 1859 | 16 ms |
| __getText | 9540 | 15 ms |
| __root | 2694 | 10 ms |
| __rect | 8 | 4 ms |
| __parent | 2198 | 2 ms |
| __computed | 1 | 2 ms |
| __setText | 348 | 2 ms |
| __children | 903 | 1 ms |
| __setHtml | 23 | 1 ms |
| __queryOne | 110 | 1 ms |
| __tag | 859 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __setAttr | 210 | 1 ms |
| __wasmSpan | 422 | 1 ms |
| __kind | 738 | 1 ms |
| __crypto | 15 | 1 ms |
| __insert | 150 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 4,411 ms</summary>

73 requests, 7,129 KiB decoded, up to 42 at once; network busy 2,118 ms, summed 5,487 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| net.headers | 4,976 ms | 73 |
| js.turn | 4,759 ms | 1482 |
| frame | 3,020 ms | 982 |
| js.script | 1,310 ms | 23 |
| net.body | 512 ms | 73 |
| layout | 135 ms | 1970 |
| style | 132 ms | 1970 |
| construct | 37 ms | 1970 |
| text | 17 ms | 778 |
| parse | 13 ms | 1 |
| media.decode.video | 6 ms | 2 |
| media.decode.audio | 0 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,010 ms | 2,667 ms | response |
| js.turn | 981 ms | 3,688 ms | timer |
| js.turn | 702 ms | 484 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 702 ms | 484 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| js.turn | 624 ms | 4,674 ms | timer |
| js.turn | 433 ms | 1,553 ms | __loaded |
| net.headers | 406 ms | 3,691 ms | https://sonar.viously.com/6246940186708/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 372 ms | 725 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 348 ms | 3,320 ms | https://cdn.viously.com/js/sdk/boot.js |
| js.turn | 238 ms | 243 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 238 ms | 243 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| net.body | 202 ms | 4,097 ms | https://sonar.viously.com/6246940186708/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 148 ms | 1,185 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 148 ms | 1,185 ms | https://www.w3schools.com/html/html5_video.asp#inline-6 |
| js.script | 133 ms | 1,410 ms | https://www.w3schools.com/lib/w3schools_footer.v1.0.2.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 2,348 ms |
| __query | 3356 | 609 ms |
| __child | 151581 | 151 ms |
| __parent | 173901 | 150 ms |
| __sibling | 128552 | 132 ms |
| __tag | 70626 | 74 ms |
| __namespace | 63030 | 72 ms |
| __children | 5607 | 61 ms |
| __getAttr | 21658 | 32 ms |
| __root | 22470 | 31 ms |
| __matches | 3300 | 31 ms |
| __rect | 376 | 30 ms |
| __utf8Decode | 6 | 20 ms |
| __queryOne | 396 | 20 ms |
| __url | 2579 | 12 ms |
| __setHtml | 227 | 10 ms |
| __setAttr | 2899 | 10 ms |
| __attrNames | 4248 | 8 ms |
| __kind | 8652 | 8 ms |
| __create | 1973 | 4 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 8,844 ms</summary>

120 requests, 21,606 KiB decoded, up to 42 at once; network busy 1,341 ms, summed 7,336 ms; protocols {'HTTP/2.0': 120}.

| step | total | times |
|---|---|---|
| js.turn | 9,304 ms | 833 |
| net.headers | 6,401 ms | 120 |
| js.script | 1,943 ms | 47 |
| frame | 1,358 ms | 190 |
| net.body | 935 ms | 120 |
| style | 165 ms | 553 |
| layout | 115 ms | 553 |
| construct | 36 ms | 553 |
| text | 19 ms | 312 |
| parse | 5 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,828 ms | 3,792 ms | timer |
| js.script | 1,204 ms | 1,528 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 1,200 ms | 1,532 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| net.body | 484 ms | 209 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 453 ms | 5,715 ms | timer |
| js.turn | 397 ms | 7,331 ms | timer |
| js.script | 396 ms | 986 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 389 ms | 994 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 376 ms | 9,135 ms | response |
| js.turn | 298 ms | 3,487 ms | timer |
| js.turn | 297 ms | 6,314 ms | response |
| js.turn | 285 ms | 8,648 ms | timer |
| js.turn | 258 ms | 2,948 ms | timer |
| net.headers | 208 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| net.headers | 194 ms | 700 ms | https://www.youtube.com/s/desktop/10f48ce7/jsbin/spf.vflset/spf.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __query | 6833 | 1,765 ms |
| __runScript | 9 | 1,472 ms |
| __rect | 1703 | 187 ms |
| __tag | 75170 | 88 ms |
| __parent | 88006 | 85 ms |
| __getAttr | 52544 | 81 ms |
| __setAttr | 9376 | 56 ms |
| __matches | 17919 | 52 ms |
| __namespace | 42379 | 52 ms |
| __sibling | 33757 | 34 ms |
| __insert | 6883 | 34 ms |
| __connected | 22973 | 24 ms |
| __root | 15804 | 22 ms |
| __setHtml | 302 | 20 ms |
| __child | 17902 | 20 ms |
| __computed | 552 | 17 ms |
| __create | 3458 | 13 ms |
| __kind | 12327 | 13 ms |
| __cookieSet | 8 | 11 ms |
| __removeAttr | 3435 | 8 ms |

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
| google | 1 | 1 | 0 | 0 |
| w3schools-video | 2 | 2 | 333 | 196 |

<details><summary>google</summary>

```
1 x [js error] TypeError: cannot read property 'insertRule' of undefined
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
gzip compress          50.3 ms      75 MB/s  result 427112 bytes
gzip decompress         5.2 ms     724 MB/s  result 3776065 bytes
brotli compress        42.5 ms      89 MB/s  result 277731 bytes
brotli decompress       2.8 ms    1326 MB/s  result 3776065 bytes
```

## Compression speed (codecs-linux)

The same decoder libraries the browser uses, on 4 MiB of HTML-like text. Requests are not compressed by any browser tested.

```
gzip compress          87.4 ms      43 MB/s  result 427112 bytes
gzip decompress         5.2 ms     728 MB/s  result 3776065 bytes
brotli compress        78.0 ms      48 MB/s  result 277731 bytes
brotli decompress       4.1 ms     918 MB/s  result 3776065 bytes
```

