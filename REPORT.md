# Kyanite Browser: performance and errors

A load is complete at the last network or script activity before 4 s of quiet. Times are the median of the runs. Public sites change and CI machines vary, so compare trends and large gaps, not small differences.

Chromium and Firefox run on the Linux runner of the same architecture; for Windows and Android they are a reference from another machine, not a like for like comparison.
## Since the previous report

0 new errors, 0 gone.

| platform | site | before | now | change over 10% |
|---|---|---|---|---|
| android | example | 838 ms | 429 ms | -49% |
| android | github | 5,257 ms | 4,162 ms | -21% |
| android | duckduckgo | 1,914 ms | 1,473 ms | -23% |
| android | google | 856 ms | 666 ms | -22% |
| android | kyanitechat | 2,869 ms | 1,534 ms | -47% |
| android | w3schools-video | 5,655 ms | 4,940 ms | -13% |
| android | css-plain | 292 ms | 199 ms | -32% |
| android | css-box-shadow | 351 ms | 238 ms | -32% |
| android | css-gradient | 315 ms | 177 ms | -44% |
| android | css-opacity | 279 ms | 196 ms | -30% |
| android | css-transform | 279 ms | 193 ms | -31% |
| android | css-filter-blur | 332 ms | 184 ms | -45% |
| android | css-text-shadow | 308 ms | 187 ms | -39% |
| android | css-position-sticky | 334 ms | 204 ms | -39% |
| android | layout-block | 314 ms | 186 ms | -41% |
| android | layout-inline-block | 310 ms | 208 ms | -33% |
| android | layout-flex | 328 ms | 217 ms | -34% |
| android | layout-grid | 332 ms | 224 ms | -33% |
| android | layout-table | 350 ms | 271 ms | -23% |
| android | css-selectors | 316 ms | 230 ms | -27% |
| android | js-loop | 539 ms | 371 ms | -31% |
| android | js-calls | 285 ms | 163 ms | -43% |
| android | js-array-sort | 359 ms | 219 ms | -39% |
| android | js-strings | 303 ms | 208 ms | -31% |
| android | js-regex | 366 ms | 249 ms | -32% |
| android | js-json | 393 ms | 242 ms | -38% |
| android | dom-create | 903 ms | 606 ms | -33% |
| android | dom-query | 451 ms | 310 ms | -31% |
| android | dom-style-reflow | 376 ms | 231 ms | -39% |
| linux-arm64 | example | 61 ms | 88 ms | +45% |
| linux-arm64 | github | 2,955 ms | 3,636 ms | +23% |
| linux-arm64 | kyanitechat | 235 ms | 1,553 ms | +560% |
| linux-arm64 | w3schools-video | 4,294 ms | 4,969 ms | +16% |
| linux-arm64 | youtube | 9,619 ms | 11,336 ms | +18% |
| linux | example | 80 ms | 66 ms | -18% |
| linux | github | 3,847 ms | 3,114 ms | -19% |
| linux | duckduckgo | 783 ms | 1,123 ms | +43% |
| linux | kyanitechat | 2,074 ms | 299 ms | -86% |
| windows | example | 181 ms | 150 ms | -17% |
| windows | github | 3,500 ms | 4,460 ms | +27% |
| windows | duckduckgo | 900 ms | 1,454 ms | +62% |
| windows | google | 1,443 ms | 1,198 ms | -17% |
| windows | css-border-radius | 83 ms | 49 ms | -41% |
| windows | css-opacity | 176 ms | 52 ms | -71% |
| windows | css-transform | 81 ms | 48 ms | -41% |


## android

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 387 ms | 429 ms | 65 ms | 68 ms | 560% slower than Chromium | 531% slower than Firefox | ok |
| github | 898 ms | 4,162 ms | 1,093 ms | 1,148 ms | 281% slower than Chromium | 263% slower than Firefox | ok |
| duckduckgo | 781 ms | 1,473 ms | 598 ms | 728 ms | 146% slower than Chromium | 102% slower than Firefox | ok |
| google | 614 ms | 666 ms | 1,304 ms | 1,385 ms | 96% faster than Chromium | 108% faster than Firefox | ok |
| stringmanolo | 731 ms | 4,513 ms | 3,354 ms | 3,426 ms | 35% slower than Chromium | 32% slower than Firefox | ok |
| kyanitechat | 670 ms | 1,534 ms | 513 ms | 672 ms | 199% slower than Chromium | 128% slower than Firefox | ok |
| w3schools-video | 866 ms | 4,940 ms | 44,678 ms | 44,270 ms | not comparable | not comparable | ok |
| youtube | 2,306 ms | 5,507 ms | 2,889 ms | 4,994 ms | 91% slower than Chromium | 10% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| dom-create | 391 ms | 8 ms | 14 ms | 4555% slower than Chromium | 2693% slower than Firefox |
| css-border-radius | 285 ms | 33 ms | 52 ms | 768% slower than Chromium | 446% slower than Firefox |
| layout-flex | 217 ms | 31 ms | 47 ms | 598% slower than Chromium | 360% slower than Firefox |
| layout-table | 271 ms | 40 ms | 57 ms | 586% slower than Chromium | 374% slower than Firefox |
| layout-grid | 224 ms | 34 ms | 54 ms | 554% slower than Chromium | 316% slower than Firefox |
| dom-query | 103 ms | 17 ms | 17 ms | 509% slower than Chromium | 506% slower than Firefox |
| layout-inline-block | 208 ms | 35 ms | 56 ms | 496% slower than Chromium | 274% slower than Firefox |
| css-box-shadow | 238 ms | 40 ms | 50 ms | 488% slower than Chromium | 375% slower than Firefox |
| css-gradient | 177 ms | 30 ms | 50 ms | 484% slower than Chromium | 251% slower than Firefox |
| css-position-sticky | 204 ms | 35 ms | 56 ms | 478% slower than Chromium | 267% slower than Firefox |
| css-text-shadow | 187 ms | 33 ms | 52 ms | 470% slower than Chromium | 259% slower than Firefox |
| css-opacity | 196 ms | 35 ms | 50 ms | 455% slower than Chromium | 290% slower than Firefox |
| css-selectors | 230 ms | 42 ms | 59 ms | 447% slower than Chromium | 293% slower than Firefox |
| layout-block | 186 ms | 34 ms | 45 ms | 446% slower than Chromium | 311% slower than Firefox |
| css-filter-blur | 184 ms | 34 ms | 58 ms | 446% slower than Chromium | 219% slower than Firefox |
| css-plain | 199 ms | 36 ms | 57 ms | 445% slower than Chromium | 247% slower than Firefox |
| js-regex | 76 ms | 14 ms | 19 ms | 435% slower than Chromium | 300% slower than Firefox |
| css-transform | 193 ms | 42 ms | 68 ms | 363% slower than Chromium | 183% slower than Firefox |
| js-calls | 10 ms | 4 ms | 1 ms | 178% slower than Chromium | 900% slower than Firefox |
| js-json | 55 ms | 21 ms | 23 ms | 166% slower than Chromium | 139% slower than Firefox |
| js-array-sort | 67 ms | 32 ms | 10 ms | 112% slower than Chromium | 570% slower than Firefox |
| js-loop | 187 ms | 95 ms | 43 ms | 96% slower than Chromium | 335% slower than Firefox |
| js-strings | 20 ms | 17 ms | 20 ms | 20% slower than Chromium | 0% slower than Firefox |
| dom-style-reflow | 33 ms | 38 ms | 16 ms | 14% faster than Chromium | 106% slower than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| net.headers | 53,184 ms |
| frame | 22,514 ms |
| js.turn | 12,273 ms |
| js.script | 6,641 ms |
| net.body | 4,756 ms |
| layout | 515 ms |
| style | 493 ms |
| text | 347 ms |
| parse | 291 ms |
| construct | 104 ms |
| media.decode.video | 34 ms |
| media.decode.audio | 1 ms |

<details><summary>example: 429 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 238 ms, summed 238 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| frame | 527 ms | 5 |
| net.headers | 238 ms | 2 |
| parse | 30 ms | 1 |
| text | 5 ms | 9 |
| style | 2 ms | 11 |
| js.turn | 1 ms | 7 |
| layout | 1 ms | 11 |
| js.script | 1 ms | 1 |
| construct | 0 ms | 11 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 216 ms | 0 ms | https://example.com/ |
| frame | 158 ms | 156 ms |  |
| frame | 148 ms | 429 ms |  |
| frame | 124 ms | 577 ms |  |
| frame | 60 ms | 701 ms |  |
| frame | 38 ms | 349 ms |  |
| parse | 30 ms | 315 ms | https://example.com/ |
| net.headers | 21 ms | 348 ms | https://example.com/s.js |
| text | 4 ms | 430 ms |  |
| style | 1 ms | -1 ms |  |
| js.turn | 1 ms | 428 ms | https://example.com/ |
| js.script | 1 ms | 428 ms | https://example.com/s.js |
| text | 0 ms | 1 ms |  |
| style | 0 ms | 0 ms |  |
| net.body | 0 ms | 217 ms | https://example.com/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 8 | 0 ms |
| __root | 32 | 0 ms |
| __query | 10 | 0 ms |
| __insert | 9 | 0 ms |
| __tag | 36 | 0 ms |
| __create | 2 | 0 ms |
| __kind | 15 | 0 ms |
| __document | 1 | 0 ms |
| __children | 5 | 0 ms |
| __setAttr | 1 | 0 ms |
| __connected | 9 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 4,162 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 1,806 ms, summed 9,290 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 7,434 ms | 108 |
| js.turn | 2,258 ms | 132 |
| net.body | 1,855 ms | 108 |
| frame | 1,444 ms | 39 |
| js.script | 889 ms | 6 |
| style | 117 ms | 77 |
| layout | 43 ms | 77 |
| parse | 19 ms | 1 |
| text | 10 ms | 50 |
| construct | 8 ms | 77 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 809 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| js.turn | 604 ms | 2,676 ms | timer |
| js.turn | 526 ms | 1,544 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 526 ms | 1,544 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 420 ms | 2,162 ms | timer |
| js.turn | 321 ms | 1,182 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 321 ms | 1,182 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| net.headers | 286 ms | 826 ms | https://github.githubassets.com/assets/react-core.909cf0d8da539007.module.css |
| net.headers | 283 ms | 826 ms | https://github.githubassets.com/assets/light-8a97673f00e497fa.css |
| net.headers | 272 ms | 826 ms | https://github.githubassets.com/assets/primer-react-css.504a90865dc6e2e0.module.css |
| net.headers | 219 ms | 825 ms | https://github.githubassets.com/assets/dark_high_contrast-a35cd2e5c78dec3e.css |
| net.headers | 212 ms | 831 ms | https://github.githubassets.com/assets/copilot-dark-16171b0d3080e70f.webp |
| net.headers | 183 ms | 836 ms | https://avatars.githubusercontent.com/u/56775178?s=60&v=4 |
| net.headers | 170 ms | 825 ms | https://github.githubassets.com/assets/primer-tailwind-compatible-09ca927096c4fa66.css |
| net.headers | 170 ms | 825 ms | https://github.githubassets.com/assets/global-772ec94cbdca0037.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 9131 | 520 ms |
| __parent | 565270 | 224 ms |
| __root | 590057 | 222 ms |
| __query | 714 | 48 ms |
| __tag | 8556 | 10 ms |
| __kind | 3036 | 7 ms |
| __getAttr | 7233 | 6 ms |
| __rect | 91 | 5 ms |
| __setAttr | 2097 | 5 ms |
| __insert | 796 | 3 ms |
| __create | 748 | 2 ms |
| __url | 261 | 2 ms |
| __computed | 6 | 1 ms |
| __setHtml | 16 | 1 ms |
| __namespace | 948 | 1 ms |
| __cookieSet | 3 | 1 ms |
| __connected | 1685 | 1 ms |
| __clone | 23 | 1 ms |
| __child | 694 | 0 ms |
| __setText | 128 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 1,473 ms</summary>

68 requests, 3,415 KiB decoded, up to 23 at once; network busy 944 ms, summed 3,014 ms; protocols {'HTTP/2.0': 68}.

| step | total | times |
|---|---|---|
| net.headers | 2,844 ms | 68 |
| frame | 1,529 ms | 35 |
| js.turn | 793 ms | 150 |
| net.body | 170 ms | 68 |
| js.script | 81 ms | 32 |
| style | 70 ms | 86 |
| parse | 10 ms | 1 |
| layout | 10 ms | 86 |
| text | 4 ms | 57 |
| construct | 3 ms | 85 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 665 ms | 8 ms | https://duckduckgo.com/ |
| js.turn | 282 ms | 1,197 ms | timer |
| js.turn | 192 ms | 957 ms | timer |
| js.turn | 96 ms | 2,546 ms | timer |
| frame | 86 ms | 694 ms |  |
| net.headers | 79 ms | 693 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/O9ecqsH9VqjIIio6U6aIa/_clientMiddlewareManifest.j |
| net.headers | 78 ms | 693 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/2-i8to-o60gg6.js |
| net.headers | 78 ms | 693 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/O9ecqsH9VqjIIio6U6aIa/_buildManifest.js |
| net.headers | 78 ms | 693 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/O9ecqsH9VqjIIio6U6aIa/_ssgManifest.js |
| net.headers | 78 ms | 692 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/turbopack-0ks9vgz3d-rf0.js |
| net.headers | 78 ms | 692 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/0l66_9dax2znr.js |
| net.headers | 78 ms | 692 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/02_-1msjsdo9z.js |
| net.headers | 78 ms | 693 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/turbopack-296gdn0ck-4uf.js |
| net.headers | 78 ms | 692 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/3yonsp2t5ktex.js |
| net.headers | 78 ms | 693 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/3-ritli7rlsbp.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 9 | 142 ms |
| __query | 429 | 20 ms |
| __matches | 200 | 19 ms |
| __computed | 39 | 8 ms |
| __tag | 7929 | 7 ms |
| __setAttr | 4616 | 7 ms |
| __root | 8087 | 4 ms |
| __parent | 8992 | 4 ms |
| __getAttr | 4506 | 4 ms |
| __insert | 1866 | 4 ms |
| __create | 1832 | 3 ms |
| __url | 701 | 2 ms |
| __kind | 2480 | 1 ms |
| __namespace | 1255 | 1 ms |
| __connected | 1949 | 1 ms |
| __outer | 318 | 0 ms |
| __child | 308 | 0 ms |
| __text | 205 | 0 ms |
| __viewport | 116 | 0 ms |
| __getText | 73 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 666 ms</summary>

4 requests, 522 KiB decoded, up to 2 at once; network busy 632 ms, summed 640 ms; protocols {'HTTP/2.0': 4}.

| step | total | times |
|---|---|---|
| frame | 4,469 ms | 158 |
| net.headers | 623 ms | 4 |
| js.turn | 144 ms | 471 |
| net.body | 18 ms | 4 |
| layout | 6 ms | 319 |
| parse | 4 ms | 1 |
| style | 3 ms | 317 |
| text | 3 ms | 164 |
| construct | 2 ms | 319 |
| js.script | 1 ms | 3 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 571 ms | 0 ms | https://www.google.com/ |
| js.turn | 99 ms | 614 ms | timer |
| frame | 54 ms | 124 ms |  |
| frame | 49 ms | 178 ms |  |
| frame | 39 ms | 3,667 ms |  |
| frame | 37 ms | 4,233 ms |  |
| frame | 36 ms | 1,964 ms |  |
| frame | 35 ms | 733 ms |  |
| frame | 35 ms | 769 ms |  |
| net.headers | 35 ms | 614 ms | https://www.google.com/xjs/_/js/k=xjs.mhp.en.x-7XP4w__2E.es5.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| frame | 35 ms | 3,940 ms |  |
| frame | 34 ms | 4,533 ms |  |
| frame | 34 ms | 3,905 ms |  |
| frame | 34 ms | 2,997 ms |  |
| frame | 34 ms | 2,246 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 85 ms |
| __matches | 2000 | 27 ms |
| __query | 2019 | 12 ms |
| __root | 6035 | 9 ms |
| __value | 663 | 2 ms |
| __insert | 11 | 0 ms |
| __computed | 1 | 0 ms |
| __url | 21 | 0 ms |
| __rect | 1 | 0 ms |
| __getAttr | 73 | 0 ms |
| __setAttr | 24 | 0 ms |
| __tag | 77 | 0 ms |
| __create | 13 | 0 ms |
| __kind | 41 | 0 ms |
| __storeSet | 7 | 0 ms |
| __parent | 15 | 0 ms |
| __connected | 13 | 0 ms |
| __storeRemove | 4 | 0 ms |
| __document | 1 | 0 ms |
| __children | 6 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 4,513 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 1,628 ms, summed 1,832 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| net.headers | 1,763 ms | 6 |
| js.turn | 745 ms | 32 |
| frame | 481 ms | 16 |
| net.body | 69 ms | 6 |
| js.script | 38 ms | 2 |
| style | 4 ms | 29 |
| parse | 4 ms | 1 |
| text | 2 ms | 21 |
| layout | 2 ms | 29 |
| construct | 1 ms | 28 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 708 ms | 0 ms | https://stringmanolo.qzz.io/ |
| js.turn | 665 ms | 3,903 ms | timer |
| net.headers | 566 ms | 3,903 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 231 ms | 791 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 96 ms | 713 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 85 ms | 791 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| net.headers | 78 ms | 712 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| frame | 53 ms | 157 ms |  |
| frame | 51 ms | 106 ms |  |
| net.body | 45 ms | 4,468 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| js.script | 38 ms | 862 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.turn | 38 ms | 862 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| frame | 36 ms | 1,023 ms |  |
| frame | 36 ms | 927 ms |  |
| frame | 34 ms | 810 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 649 ms |
| __setAttr | 258 | 1 ms |
| __matches | 55 | 1 ms |
| __cookieSet | 5 | 1 ms |
| __getAttr | 529 | 0 ms |
| __query | 68 | 0 ms |
| __url | 84 | 0 ms |
| __setText | 55 | 0 ms |
| __root | 498 | 0 ms |
| __insert | 97 | 0 ms |
| __create | 96 | 0 ms |
| __tag | 400 | 0 ms |
| __parent | 259 | 0 ms |
| __kind | 173 | 0 ms |
| __children | 110 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __connected | 103 | 0 ms |
| __namespace | 19 | 0 ms |
| __child | 52 | 0 ms |
| __text | 8 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 1,534 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 1,376 ms, summed 1,564 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| net.headers | 1,527 ms | 18 |
| js.turn | 782 ms | 463 |
| js.script | 745 ms | 4 |
| frame | 269 ms | 8 |
| net.body | 37 ms | 18 |
| parse | 8 ms | 1 |
| style | 6 ms | 15 |
| layout | 2 ms | 15 |
| text | 1 ms | 13 |
| construct | 1 ms | 15 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 743 ms | 790 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 696 ms | 790 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 642 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 114 ms | 1,064 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 96 ms | 651 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 92 ms | 651 ms | https://stringmanolo.github.io/KyaniteChat/invite.js |
| net.headers | 90 ms | 973 ms | https://stringmanolo.github.io/KyaniteChat/i18n.js |
| net.headers | 86 ms | 884 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| net.headers | 67 ms | 648 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |
| frame | 53 ms | 156 ms |  |
| frame | 52 ms | 104 ms |  |
| net.headers | 48 ms | 1,200 ms | https://stringmanolo.github.io/KyaniteChat/modules/onion-transport.js |
| net.headers | 46 ms | 1,486 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 41 ms | 1,328 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| frame | 39 ms | 1,536 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 9,788 ms |
| __matches | 1976 | 78 ms |
| __query | 21667 | 76 ms |
| __getAttr | 39604 | 37 ms |
| __root | 8090 | 10 ms |
| __getText | 10125 | 10 ms |
| __rect | 8 | 3 ms |
| __computed | 1 | 2 ms |
| __wasmInstantiate | 7 | 1 ms |
| __parent | 1939 | 1 ms |
| __log | 5 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __setText | 348 | 1 ms |
| __workerSend | 2 | 1 ms |
| __crypto | 15 | 1 ms |
| __children | 903 | 1 ms |
| __setHtml | 23 | 1 ms |
| __tag | 859 | 0 ms |
| __clone | 2 | 0 ms |
| __wasmSpan | 422 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 4,940 ms</summary>

68 requests, 6,664 KiB decoded, up to 37 at once; network busy 3,493 ms, summed 10,559 ms; protocols {'HTTP/2.0': 68}.

| step | total | times |
|---|---|---|
| net.headers | 9,940 ms | 68 |
| frame | 4,616 ms | 153 |
| js.turn | 3,474 ms | 498 |
| js.script | 2,601 ms | 23 |
| net.body | 619 ms | 68 |
| style | 57 ms | 308 |
| layout | 35 ms | 308 |
| media.decode.video | 34 ms | 2 |
| text | 29 ms | 167 |
| parse | 18 ms | 1 |
| construct | 12 ms | 308 |
| media.decode.audio | 1 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 2,111 ms | 1,299 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 2,111 ms | 1,299 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 813 ms | 2,018 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 809 ms | 1 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 561 ms | 1,299 ms | https://www.flashb.id/universal/55f786fc-6e0e-5368-ade6-451e5d54251d.js |
| net.headers | 550 ms | 2,857 ms | https://assets.sparteo.com/dependencies.js |
| js.turn | 296 ms | 3,666 ms | __loaded |
| js.turn | 290 ms | 4,653 ms | response |
| js.script | 232 ms | 1,065 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| js.turn | 231 ms | 1,065 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 209 ms | 930 ms | https://www.w3schools.com/lib/fonts/fontawesome.woff2?14663396 |
| net.headers | 209 ms | 929 ms | https://www.w3schools.com/lib/fonts/freckle-face-v9-latin-regular.woff2 |
| net.headers | 207 ms | 930 ms | https://www.w3schools.com/lib/fonts/montserrat-v18-latin-regular.woff2 |
| net.headers | 202 ms | 929 ms | https://www.w3schools.com/lib/fonts/source-sans-pro-v14-latin-600.woff2 |
| net.headers | 201 ms | 929 ms | https://www.w3schools.com/lib/fonts/source-sans-pro-v14-latin-700.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 1,511 ms |
| __matches | 787 | 321 ms |
| __query | 1198 | 153 ms |
| __rect | 257 | 13 ms |
| __url | 2417 | 7 ms |
| __getAttr | 8530 | 7 ms |
| __root | 5240 | 7 ms |
| __setHtml | 212 | 6 ms |
| __children | 986 | 5 ms |
| __setAttr | 2534 | 4 ms |
| __tag | 5594 | 3 ms |
| __create | 1681 | 2 ms |
| __kind | 3275 | 1 ms |
| __parent | 2429 | 1 ms |
| __cookieSet | 1 | 1 ms |
| __base | 2124 | 1 ms |
| __insert | 167 | 1 ms |
| __setValue | 748 | 0 ms |
| __cookieGet | 58 | 0 ms |
| __namespace | 321 | 0 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 5,507 ms</summary>

159 requests, 12,926 KiB decoded, up to 77 at once; network busy 4,472 ms, summed 29,934 ms; protocols {'HTTP/2.0': 159}.

| step | total | times |
|---|---|---|
| net.headers | 28,032 ms | 159 |
| frame | 4,707 ms | 130 |
| js.turn | 3,111 ms | 465 |
| net.body | 1,902 ms | 159 |
| js.script | 1,339 ms | 27 |
| style | 95 ms | 478 |
| layout | 85 ms | 478 |
| construct | 17 ms | 478 |
| text | 16 ms | 200 |
| parse | 8 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 1,787 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.script | 875 ms | 3,061 ms | https://m.youtube.com/s/_/ytmweb/_/js/k=ytmweb.c3_base.en_US.8Y8pSGmIg28.2021.O/am=AAAAAAAAAwQACMD-AQ/d=1/excm |
| js.turn | 871 ms | 3,065 ms | https://m.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 576 ms | 4,017 ms | timer |
| net.headers | 565 ms | 4,028 ms | https://static.doubleclick.net/instream/ad_status.js |
| net.headers | 532 ms | 3,388 ms | https://www.google.com/js/th/iLfiYfjkdIQdGp_7TtfRuXwQcJWq2o3zpYxxhlDeC6w.js |
| net.body | 475 ms | 1,787 ms | https://m.youtube.com/watch?v=Q340lUPsjqk |
| net.headers | 340 ms | 2,885 ms | https://fonts.gstatic.com/s/googlesymbols/v478/HhzZU5Ak9u-oMExPeInvcuEmPosC9zS3FYkFU68cPrjdKM1XMoDZlWmzc3IiWvF |
| net.headers | 333 ms | 2,398 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMa3iUBHMdazTgWw.woff2 |
| net.headers | 333 ms | 2,398 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMa3CUBHMdazTgWw.woff2 |
| net.headers | 333 ms | 2,398 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMa3-UBHMdazTgWw.woff2 |
| net.headers | 333 ms | 2,398 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMa3-UBHMdazTgWw.woff2 |
| net.headers | 326 ms | 2,398 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMawCUBHMdazTgWw.woff2 |
| net.headers | 326 ms | 2,404 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMa3CUBHMdazTgWw.woff2 |
| net.headers | 321 ms | 2,404 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMawCUBHMdazTgWw.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 10 | 1,268 ms |
| __matches | 1483 | 92 ms |
| __query | 1739 | 37 ms |
| __rect | 398 | 31 ms |
| __setAttr | 2003 | 8 ms |
| __insert | 1320 | 8 ms |
| __root | 5514 | 7 ms |
| __tag | 8980 | 6 ms |
| __getAttr | 4614 | 4 ms |
| __namespace | 4555 | 3 ms |
| __create | 1054 | 3 ms |
| __setHtml | 37 | 2 ms |
| __parent | 2124 | 1 ms |
| __connected | 2131 | 1 ms |
| __computed | 225 | 1 ms |
| __url | 85 | 1 ms |
| __cookieSet | 3 | 1 ms |
| __kind | 1628 | 1 ms |
| __removeAttr | 686 | 1 ms |
| __text | 413 | 1 ms |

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
| w3schools-video | 1 | 1 | 237 | 139 |

<details><summary>w3schools-video</summary>

```
1 x [js error] [FastCMP] EU CMP bootstrap wait failed: CMP status is in an error state.
```
</details>

## linux

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 38 ms | 66 ms | 65 ms | 68 ms | 1% slower than Chromium | 4% faster than Firefox | ok |
| github | 136 ms | 3,114 ms | 1,093 ms | 1,148 ms | 185% slower than Chromium | 171% slower than Firefox | ok |
| duckduckgo | 214 ms | 1,123 ms | 598 ms | 728 ms | 88% slower than Chromium | 54% slower than Firefox | ok |
| google | 202 ms | 1,422 ms | 1,304 ms | 1,385 ms | 9% slower than Chromium | 3% slower than Firefox | ok |
| stringmanolo | 66 ms | 3,241 ms | 3,354 ms | 3,426 ms | 3% faster than Chromium | 6% faster than Firefox | ok |
| kyanitechat | 37 ms | 299 ms | 513 ms | 672 ms | 71% faster than Chromium | 125% faster than Firefox | ok |
| w3schools-video | 213 ms | 5,501 ms | 44,678 ms | 44,270 ms | not comparable | not comparable | ok |
| youtube | 678 ms | 9,817 ms | 2,889 ms | 4,994 ms | 240% slower than Chromium | 97% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| dom-create | 439 ms | 8 ms | 14 ms | 5126% slower than Chromium | 3036% slower than Firefox |
| js-regex | 117 ms | 14 ms | 19 ms | 724% slower than Chromium | 516% slower than Firefox |
| dom-query | 134 ms | 17 ms | 17 ms | 693% slower than Chromium | 688% slower than Firefox |
| js-json | 100 ms | 21 ms | 23 ms | 383% slower than Chromium | 335% slower than Firefox |
| js-loop | 353 ms | 95 ms | 43 ms | 270% slower than Chromium | 721% slower than Firefox |
| js-array-sort | 83 ms | 32 ms | 10 ms | 163% slower than Chromium | 730% slower than Firefox |
| js-calls | 9 ms | 4 ms | 1 ms | 150% slower than Chromium | 800% slower than Firefox |
| js-strings | 39 ms | 17 ms | 20 ms | 134% slower than Chromium | 95% slower than Firefox |
| layout-grid | 60 ms | 34 ms | 54 ms | 75% slower than Chromium | 11% slower than Firefox |
| layout-flex | 54 ms | 31 ms | 47 ms | 72% slower than Chromium | 13% slower than Firefox |
| css-selectors | 71 ms | 42 ms | 59 ms | 69% slower than Chromium | 21% slower than Firefox |
| layout-table | 66 ms | 40 ms | 57 ms | 66% slower than Chromium | 15% slower than Firefox |
| css-gradient | 48 ms | 30 ms | 50 ms | 57% slower than Chromium | 6% faster than Firefox |
| css-text-shadow | 49 ms | 33 ms | 52 ms | 49% slower than Chromium | 6% faster than Firefox |
| css-border-radius | 48 ms | 33 ms | 52 ms | 45% slower than Chromium | 9% faster than Firefox |
| css-filter-blur | 49 ms | 34 ms | 58 ms | 45% slower than Chromium | 18% faster than Firefox |
| layout-block | 48 ms | 34 ms | 45 ms | 41% slower than Chromium | 6% slower than Firefox |
| layout-inline-block | 48 ms | 35 ms | 56 ms | 38% slower than Chromium | 15% faster than Firefox |
| css-opacity | 48 ms | 35 ms | 50 ms | 35% slower than Chromium | 5% faster than Firefox |
| css-position-sticky | 48 ms | 35 ms | 56 ms | 35% slower than Chromium | 17% faster than Firefox |
| css-plain | 47 ms | 36 ms | 57 ms | 30% slower than Chromium | 21% faster than Firefox |
| css-box-shadow | 49 ms | 40 ms | 50 ms | 22% slower than Chromium | 2% faster than Firefox |
| css-transform | 49 ms | 42 ms | 68 ms | 17% slower than Chromium | 40% faster than Firefox |
| dom-style-reflow | 42 ms | 38 ms | 16 ms | 11% slower than Chromium | 162% slower than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| js.turn | 22,935 ms |
| net.headers | 16,958 ms |
| frame | 10,152 ms |
| js.script | 6,834 ms |
| net.body | 3,574 ms |
| text | 737 ms |
| style | 731 ms |
| layout | 630 ms |
| parse | 433 ms |
| construct | 163 ms |
| media.decode.video | 10 ms |
| media.decode.audio | 1 ms |

<details><summary>example: 66 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 34 ms, summed 34 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 34 ms | 2 |
| frame | 26 ms | 7 |
| parse | 11 ms | 1 |
| text | 5 ms | 10 |
| construct | 1 ms | 13 |
| style | 1 ms | 14 |
| js.turn | 1 ms | 7 |
| js.script | 0 ms | 1 |
| layout | 0 ms | 14 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 24 ms | 0 ms | https://example.com/ |
| parse | 11 ms | 24 ms | https://example.com/ |
| net.headers | 10 ms | 36 ms | https://example.com/s.js |
| frame | 7 ms | 66 ms |  |
| frame | 6 ms | 0 ms |  |
| frame | 4 ms | 36 ms |  |
| frame | 3 ms | 73 ms |  |
| text | 3 ms | 66 ms |  |
| frame | 3 ms | 76 ms |  |
| frame | 2 ms | 40 ms |  |
| text | 1 ms | 37 ms |  |
| frame | 1 ms | 8 ms |  |
| construct | 1 ms | 0 ms |  |
| text | 1 ms | 1 ms |  |
| js.turn | 0 ms | 65 ms | https://example.com/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 8 | 0 ms |
| __query | 10 | 0 ms |
| __root | 32 | 0 ms |
| __insert | 9 | 0 ms |
| __tag | 36 | 0 ms |
| __kind | 15 | 0 ms |
| __children | 5 | 0 ms |
| __create | 2 | 0 ms |
| __document | 1 | 0 ms |
| __connected | 9 | 0 ms |
| __setAttr | 1 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 3,114 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 437 ms, summed 2,469 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| js.turn | 2,536 ms | 143 |
| net.headers | 1,364 ms | 108 |
| net.body | 1,105 ms | 108 |
| js.script | 855 ms | 6 |
| frame | 502 ms | 55 |
| style | 124 ms | 100 |
| text | 100 ms | 86 |
| layout | 27 ms | 100 |
| parse | 26 ms | 1 |
| construct | 13 ms | 100 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 839 ms | 1,753 ms | timer |
| js.turn | 429 ms | 780 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 429 ms | 780 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 426 ms | 1,301 ms | timer |
| js.turn | 368 ms | 354 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 368 ms | 354 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 142 ms | 2,651 ms | timer |
| frame | 113 ms | 218 ms |  |
| net.headers | 89 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| net.body | 82 ms | 150 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| net.body | 78 ms | 154 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| net.body | 76 ms | 147 ms | https://github.githubassets.com/assets/code-menu-91342f3f84416186.js |
| frame | 76 ms | 1,222 ms |  |
| net.body | 73 ms | 150 ms | https://github.githubassets.com/assets/universe-9af583553ea01049.webp |
| net.body | 72 ms | 150 ms | https://github.githubassets.com/assets/changelog-f3cfe2d3a6b4818b.webp |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 9141 | 671 ms |
| __parent | 565270 | 329 ms |
| __root | 590087 | 319 ms |
| __query | 723 | 58 ms |
| __getAttr | 7226 | 7 ms |
| __tag | 8556 | 7 ms |
| __setAttr | 2097 | 5 ms |
| __insert | 796 | 3 ms |
| __rect | 74 | 3 ms |
| __kind | 3036 | 2 ms |
| __create | 748 | 2 ms |
| __url | 261 | 2 ms |
| __connected | 1685 | 1 ms |
| __setHtml | 16 | 1 ms |
| __cookieSet | 3 | 1 ms |
| __namespace | 948 | 1 ms |
| __computed | 4 | 1 ms |
| __child | 694 | 1 ms |
| __setText | 128 | 0 ms |
| __sibling | 621 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 1,123 ms</summary>

74 requests, 3,492 KiB decoded, up to 30 at once; network busy 496 ms, summed 3,337 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 4,251 ms | 592 |
| net.headers | 2,550 ms | 74 |
| js.turn | 1,241 ms | 1146 |
| net.body | 788 ms | 74 |
| style | 200 ms | 1188 |
| layout | 153 ms | 1188 |
| js.script | 136 ms | 35 |
| text | 91 ms | 833 |
| construct | 42 ms | 1188 |
| parse | 18 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 316 ms | 713 ms | timer |
| js.turn | 206 ms | 471 ms | timer |
| js.turn | 124 ms | 1,502 ms | timer |
| net.headers | 118 ms | 0 ms | https://duckduckgo.com/ |
| frame | 85 ms | 1,031 ms |  |
| net.body | 50 ms | 229 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Medium.woff2 |
| text | 50 ms | 1,048 ms |  |
| net.body | 47 ms | 229 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Medium.woff2 |
| net.headers | 46 ms | 182 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Bold.woff2 |
| net.headers | 46 ms | 182 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Medium.woff2 |
| net.headers | 46 ms | 182 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Medium.woff2 |
| net.headers | 46 ms | 182 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Regular.woff2 |
| net.headers | 46 ms | 182 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Regular.woff2 |
| net.body | 46 ms | 229 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| net.body | 46 ms | 229 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Regular.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 5131 | 696 ms |
| __query | 5269 | 320 ms |
| __runScript | 4 | 144 ms |
| __setAttr | 5410 | 35 ms |
| __root | 28714 | 32 ms |
| __parent | 14812 | 13 ms |
| __getAttr | 6197 | 11 ms |
| __tag | 7631 | 6 ms |
| __insert | 1679 | 4 ms |
| __create | 1715 | 4 ms |
| __url | 714 | 2 ms |
| __kind | 2330 | 2 ms |
| __connected | 1729 | 1 ms |
| __namespace | 1487 | 1 ms |
| __computed | 24 | 1 ms |
| __outer | 436 | 1 ms |
| __rect | 16 | 0 ms |
| __text | 197 | 0 ms |
| __setText | 92 | 0 ms |
| __getText | 77 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 1,422 ms</summary>

15 requests, 3,085 KiB decoded, up to 6 at once; network busy 597 ms, summed 774 ms; protocols {'HTTP/2.0': 15}.

| step | total | times |
|---|---|---|
| js.turn | 1,038 ms | 87 |
| net.headers | 603 ms | 15 |
| js.script | 309 ms | 16 |
| net.body | 171 ms | 15 |
| frame | 107 ms | 25 |
| parse | 19 ms | 1 |
| style | 16 ms | 59 |
| text | 13 ms | 41 |
| layout | 5 ms | 59 |
| construct | 2 ms | 59 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 456 ms | 830 ms | timer |
| js.script | 249 ms | 396 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 245 ms | 400 ms | https://www.google.com/ |
| js.turn | 168 ms | 650 ms | timer |
| net.headers | 157 ms | 0 ms | https://www.google.com/ |
| net.body | 82 ms | 232 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 78 ms | 1,345 ms | response |
| js.script | 45 ms | 346 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| net.headers | 44 ms | 880 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| js.turn | 44 ms | 348 ms | https://www.google.com/ |
| net.headers | 43 ms | 199 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| net.headers | 42 ms | 199 ms | https://fonts.gstatic.com/s/googlesans/v29/4UaGrENHsxJlGDuGo1OIlL3Owp4.woff2 |
| net.headers | 40 ms | 193 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| net.body | 38 ms | 924 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 37 ms | 1,168 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 318 ms |
| __matches | 653 | 26 ms |
| __query | 590 | 12 ms |
| __computed | 147 | 11 ms |
| __parent | 15178 | 9 ms |
| __getAttr | 10069 | 9 ms |
| __root | 14574 | 9 ms |
| __rect | 93 | 8 ms |
| __insert | 32 | 4 ms |
| __url | 215 | 1 ms |
| __setHtml | 10 | 1 ms |
| __setAttr | 190 | 1 ms |
| __tag | 866 | 1 ms |
| __connected | 631 | 0 ms |
| __setText | 2 | 0 ms |
| __kind | 497 | 0 ms |
| __namespace | 274 | 0 ms |
| __getHtml | 67 | 0 ms |
| __create | 36 | 0 ms |
| __removeAttr | 102 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,241 ms</summary>

6 requests, 986 KiB decoded, up to 2 at once; network busy 190 ms, summed 211 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| js.turn | 265 ms | 41 |
| net.headers | 176 ms | 6 |
| frame | 72 ms | 14 |
| js.script | 50 ms | 2 |
| net.body | 35 ms | 6 |
| text | 22 ms | 18 |
| parse | 10 ms | 1 |
| style | 3 ms | 26 |
| layout | 1 ms | 26 |
| construct | 1 ms | 25 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 174 ms | 3,146 ms | timer |
| net.headers | 64 ms | 3,146 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 52 ms | 0 ms | https://stringmanolo.qzz.io/ |
| js.turn | 50 ms | 95 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 50 ms | 95 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.body | 31 ms | 3,210 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 29 ms | 146 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| js.turn | 22 ms | 3,324 ms | timer |
| frame | 19 ms | 161 ms |  |
| frame | 16 ms | 181 ms |  |
| net.headers | 13 ms | 63 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| js.turn | 12 ms | 149 ms | timer |
| text | 11 ms | 162 ms |  |
| parse | 10 ms | 52 ms | https://stringmanolo.qzz.io/ |
| text | 10 ms | 183 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 171 ms |
| __setAttr | 258 | 1 ms |
| __matches | 56 | 1 ms |
| __cookieSet | 5 | 1 ms |
| __getAttr | 529 | 1 ms |
| __query | 69 | 0 ms |
| __url | 84 | 0 ms |
| __root | 501 | 0 ms |
| __insert | 97 | 0 ms |
| __setText | 55 | 0 ms |
| __tag | 400 | 0 ms |
| __create | 96 | 0 ms |
| __parent | 259 | 0 ms |
| __kind | 173 | 0 ms |
| __children | 110 | 0 ms |
| __connected | 103 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |
| __text | 8 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 299 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 103 ms, summed 107 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 335 ms | 465 |
| js.script | 236 ms | 4 |
| net.headers | 100 ms | 18 |
| frame | 25 ms | 5 |
| parse | 12 ms | 1 |
| text | 9 ms | 9 |
| net.body | 7 ms | 18 |
| style | 3 ms | 11 |
| construct | 2 ms | 11 |
| layout | 1 ms | 11 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 234 ms | 64 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 229 ms | 64 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 20 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| parse | 12 ms | 21 ms | https://stringmanolo.github.io/KyaniteChat/ |
| frame | 8 ms | 300 ms |  |
| net.headers | 8 ms | 133 ms | https://stringmanolo.github.io/KyaniteChat/admin.js |
| frame | 8 ms | 35 ms |  |
| net.headers | 7 ms | 103 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 6 ms | 114 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |
| net.headers | 6 ms | 156 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| frame | 6 ms | 0 ms |  |
| net.headers | 5 ms | 146 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 5 ms | 70 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |
| net.headers | 5 ms | 91 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| net.headers | 5 ms | 141 ms | https://stringmanolo.github.io/KyaniteChat/modules/sas.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 11,295 ms |
| __matches | 1912 | 108 ms |
| __query | 20963 | 102 ms |
| __getAttr | 38324 | 47 ms |
| __getText | 9805 | 13 ms |
| __root | 7898 | 13 ms |
| __computed | 1 | 6 ms |
| __rect | 8 | 3 ms |
| __parent | 1939 | 1 ms |
| __setText | 348 | 1 ms |
| __children | 903 | 1 ms |
| __setHtml | 23 | 1 ms |
| __crypto | 15 | 1 ms |
| __tag | 859 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __wasmSpan | 422 | 1 ms |
| __kind | 738 | 0 ms |
| __setAttr | 210 | 0 ms |
| __setValue | 3 | 0 ms |
| __insert | 150 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 5,501 ms</summary>

73 requests, 7,140 KiB decoded, up to 37 at once; network busy 3,132 ms, summed 6,178 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| js.turn | 5,767 ms | 1841 |
| net.headers | 5,503 ms | 73 |
| frame | 3,116 ms | 1258 |
| js.script | 1,501 ms | 23 |
| net.body | 675 ms | 73 |
| style | 162 ms | 2523 |
| layout | 115 ms | 2523 |
| text | 94 ms | 1361 |
| construct | 30 ms | 2523 |
| parse | 22 ms | 1 |
| media.decode.video | 10 ms | 2 |
| media.decode.audio | 1 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,440 ms | 4,258 ms | timer |
| js.turn | 1,121 ms | 3,128 ms | response |
| js.turn | 949 ms | 399 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 949 ms | 399 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 676 ms | 4,262 ms | https://sonar.viously.com/9643109780919/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 624 ms | 654 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 613 ms | 3,620 ms | https://cdn.viously.com/js/sdk/boot.js |
| js.turn | 455 ms | 5,704 ms | timer |
| net.body | 374 ms | 4,938 ms | https://sonar.viously.com/9643109780919/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 371 ms | 1,683 ms | __loaded |
| js.turn | 213 ms | 183 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 213 ms | 183 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| net.headers | 152 ms | 5,335 ms | https://cdn.viously.com/js/sdk/meta.js |
| js.turn | 125 ms | 1,348 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 125 ms | 1,348 ms | https://www.w3schools.com/html/html5_video.asp#inline-6 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 3,237 ms |
| __matches | 4533 | 1,306 ms |
| __query | 4985 | 656 ms |
| __root | 188348 | 114 ms |
| __child | 151581 | 105 ms |
| __sibling | 128552 | 90 ms |
| __parent | 155945 | 89 ms |
| __rect | 383 | 69 ms |
| __namespace | 63030 | 50 ms |
| __tag | 72042 | 49 ms |
| __children | 5607 | 45 ms |
| __getAttr | 22710 | 22 ms |
| __utf8Decode | 6 | 13 ms |
| __url | 2585 | 9 ms |
| __setHtml | 227 | 7 ms |
| __setAttr | 3607 | 6 ms |
| __attrNames | 4248 | 6 ms |
| __kind | 9360 | 6 ms |
| __create | 2681 | 5 ms |
| __insert | 220 | 2 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 9,817 ms</summary>

119 requests, 21,595 KiB decoded, up to 42 at once; network busy 2,009 ms, summed 7,394 ms; protocols {'HTTP/2.0': 119}.

| step | total | times |
|---|---|---|
| js.turn | 10,422 ms | 900 |
| net.headers | 6,607 ms | 119 |
| js.script | 2,423 ms | 47 |
| frame | 1,227 ms | 191 |
| net.body | 787 ms | 119 |
| style | 166 ms | 550 |
| text | 108 ms | 348 |
| layout | 100 ms | 572 |
| construct | 30 ms | 572 |
| parse | 14 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 2,001 ms | 4,544 ms | timer |
| js.script | 1,742 ms | 1,400 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 1,738 ms | 1,404 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 1,050 ms | 6,621 ms | timer |
| js.turn | 734 ms | 3,792 ms | timer |
| net.headers | 526 ms | 1,526 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| net.body | 506 ms | 224 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 475 ms | 7,822 ms | response |
| js.turn | 471 ms | 10,077 ms | response |
| js.script | 369 ms | 891 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 361 ms | 899 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 290 ms | 9,588 ms | timer |
| js.turn | 244 ms | 3,309 ms | timer |
| net.headers | 224 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| net.headers | 188 ms | 743 ms | https://fonts.googleapis.com/css2?family=Roboto:wght@300;400;500;700&family=YouTube+Marquee:opsz,wdth,wght@9.. |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 17545 | 2,732 ms |
| __query | 6834 | 1,643 ms |
| __runScript | 9 | 1,259 ms |
| __parent | 667530 | 405 ms |
| __root | 698642 | 388 ms |
| __rect | 1633 | 200 ms |
| __tag | 73402 | 57 ms |
| __getAttr | 51104 | 52 ms |
| __namespace | 40931 | 35 ms |
| __setAttr | 9247 | 32 ms |
| __sibling | 33434 | 25 ms |
| __insert | 6887 | 19 ms |
| __child | 17757 | 17 ms |
| __connected | 22996 | 17 ms |
| __computed | 540 | 16 ms |
| __setHtml | 302 | 15 ms |
| __create | 3466 | 10 ms |
| __kind | 12321 | 9 ms |
| __removeAttr | 3338 | 5 ms |
| __clone | 619 | 5 ms |

missing APIs the scripts mention: document.createElement('div').showPopover, globalThis.EventSource, globalThis.WebGLRenderingContext, navigator.mediaCapabilities, navigator.mediaSession, navigator.serviceWorker

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | chromium | with debug | True | True | 21.1 | True |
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
| w3schools-video | 1 | 1 | 237 | 139 |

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
| example | 64 ms | 88 ms | 81 ms | 92 ms | 10% slower than Chromium | 4% faster than Firefox | ok |
| github | 216 ms | 3,636 ms | 1,062 ms | 1,036 ms | 242% slower than Chromium | 251% slower than Firefox | ok |
| duckduckgo | 96 ms | 704 ms | 522 ms | 579 ms | 35% slower than Chromium | 22% slower than Firefox | ok |
| google | 193 ms | 1,336 ms | 1,521 ms | 1,505 ms | 14% faster than Chromium | 13% faster than Firefox | CRASH |
| stringmanolo | 76 ms | 3,315 ms | 3,402 ms | 3,504 ms | 3% faster than Chromium | 6% faster than Firefox | ok |
| kyanitechat | 100 ms | 1,553 ms | 390 ms | 422 ms | 298% slower than Chromium | 268% slower than Firefox | ok |
| w3schools-video | 156 ms | 4,969 ms | 44,961 ms | 40,091 ms | not comparable | 707% faster than Firefox | ok |
| youtube | 721 ms | 11,336 ms | 2,936 ms | 4,993 ms | 286% slower than Chromium | 127% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| dom-create | 516 ms | 5 ms | 10 ms | 10879% slower than Chromium | 5060% slower than Firefox |
| js-regex | 91 ms | 10 ms | 14 ms | 838% slower than Chromium | 550% slower than Firefox |
| dom-query | 118 ms | 14 ms | 18 ms | 743% slower than Chromium | 556% slower than Firefox |
| js-loop | 314 ms | 41 ms | 29 ms | 666% slower than Chromium | 983% slower than Firefox |
| js-json | 75 ms | 15 ms | 17 ms | 410% slower than Chromium | 341% slower than Firefox |
| js-calls | 8 ms | 2 ms | 1 ms | 344% slower than Chromium | 700% slower than Firefox |
| js-array-sort | 70 ms | 29 ms | 7 ms | 145% slower than Chromium | 900% slower than Firefox |
| js-strings | 27 ms | 14 ms | 12 ms | 89% slower than Chromium | 125% slower than Firefox |
| layout-table | 58 ms | 39 ms | 52 ms | 48% slower than Chromium | 12% slower than Firefox |
| layout-inline-block | 43 ms | 29 ms | 52 ms | 47% slower than Chromium | 21% faster than Firefox |
| layout-grid | 52 ms | 36 ms | 50 ms | 44% slower than Chromium | 6% slower than Firefox |
| dom-style-reflow | 39 ms | 28 ms | 14 ms | 38% slower than Chromium | 179% slower than Firefox |
| css-gradient | 43 ms | 32 ms | 51 ms | 33% slower than Chromium | 19% faster than Firefox |
| css-selectors | 60 ms | 45 ms | 55 ms | 33% slower than Chromium | 9% slower than Firefox |
| layout-block | 43 ms | 32 ms | 49 ms | 32% slower than Chromium | 14% faster than Firefox |
| layout-flex | 48 ms | 37 ms | 49 ms | 28% slower than Chromium | 3% faster than Firefox |
| css-box-shadow | 44 ms | 35 ms | 49 ms | 26% slower than Chromium | 10% faster than Firefox |
| css-border-radius | 43 ms | 35 ms | 51 ms | 24% slower than Chromium | 20% faster than Firefox |
| css-transform | 43 ms | 36 ms | 54 ms | 20% slower than Chromium | 27% faster than Firefox |
| css-filter-blur | 44 ms | 38 ms | 57 ms | 14% slower than Chromium | 31% faster than Firefox |
| css-text-shadow | 43 ms | 38 ms | 52 ms | 14% slower than Chromium | 21% faster than Firefox |
| css-position-sticky | 43 ms | 38 ms | 54 ms | 13% slower than Chromium | 25% faster than Firefox |
| css-plain | 42 ms | 39 ms | 50 ms | 9% slower than Chromium | 17% faster than Firefox |
| css-opacity | 42 ms | 39 ms | 52 ms | 9% slower than Chromium | 24% faster than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| js.turn | 30,082 ms |
| net.headers | 20,490 ms |
| frame | 8,199 ms |
| js.script | 7,190 ms |
| net.body | 3,183 ms |
| text | 689 ms |
| style | 596 ms |
| layout | 525 ms |
| parse | 384 ms |
| construct | 192 ms |
| media.decode.video | 5 ms |
| media.decode.audio | 0 ms |

<details><summary>example: 88 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 64 ms, summed 64 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 63 ms | 2 |
| frame | 22 ms | 7 |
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
| net.headers | 50 ms | 0 ms | https://example.com/ |
| net.headers | 14 ms | 60 ms | https://example.com/s.js |
| parse | 9 ms | 50 ms | https://example.com/ |
| frame | 7 ms | 89 ms |  |
| frame | 4 ms | 0 ms |  |
| frame | 4 ms | 61 ms |  |
| text | 3 ms | 89 ms |  |
| frame | 3 ms | 95 ms |  |
| frame | 3 ms | 98 ms |  |
| frame | 2 ms | 64 ms |  |
| frame | 1 ms | 6 ms |  |
| text | 1 ms | 61 ms |  |
| construct | 1 ms | 0 ms |  |
| text | 1 ms | 1 ms |  |
| js.turn | 0 ms | 88 ms | https://example.com/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 8 | 0 ms |
| __query | 10 | 0 ms |
| __insert | 9 | 0 ms |
| __root | 32 | 0 ms |
| __tag | 36 | 0 ms |
| __kind | 15 | 0 ms |
| __create | 2 | 0 ms |
| __children | 5 | 0 ms |
| __setAttr | 1 | 0 ms |
| __document | 1 | 0 ms |
| __connected | 9 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 3,636 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 978 ms, summed 3,335 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| js.turn | 3,094 ms | 128 |
| net.headers | 2,531 ms | 108 |
| js.script | 1,071 ms | 6 |
| net.body | 804 ms | 108 |
| frame | 414 ms | 53 |
| text | 118 ms | 88 |
| style | 72 ms | 93 |
| layout | 24 ms | 93 |
| parse | 20 ms | 1 |
| construct | 15 ms | 93 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 973 ms | 2,117 ms | timer |
| js.script | 607 ms | 842 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 607 ms | 842 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 572 ms | 1,531 ms | timer |
| js.script | 403 ms | 379 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 403 ms | 379 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 166 ms | 3,147 ms | timer |
| net.headers | 140 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| frame | 96 ms | 265 ms |  |
| js.turn | 78 ms | 3,621 ms | timer |
| net.headers | 62 ms | 174 ms | https://github.githubassets.com/assets/59932.b158e3382767a098.module.css |
| net.headers | 62 ms | 174 ms | https://github.githubassets.com/assets/34019.bd7879412e763660.module.css |
| net.headers | 62 ms | 174 ms | https://github.githubassets.com/assets/primer-react-brand-css.8a0eee65c81a9278.module.css |
| net.headers | 62 ms | 174 ms | https://github.githubassets.com/assets/7207.110f44a664d3f8cb.module.css |
| net.headers | 61 ms | 175 ms | https://github.githubassets.com/assets/platform-025c223913033b6d.webp |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 9129 | 972 ms |
| __parent | 565270 | 306 ms |
| __root | 590051 | 282 ms |
| __query | 711 | 70 ms |
| __tag | 8556 | 9 ms |
| __getAttr | 7226 | 7 ms |
| __setAttr | 2097 | 6 ms |
| __insert | 796 | 4 ms |
| __cookieSet | 3 | 3 ms |
| __rect | 70 | 2 ms |
| __create | 748 | 2 ms |
| __url | 261 | 2 ms |
| __kind | 3036 | 2 ms |
| __setHtml | 16 | 1 ms |
| __namespace | 948 | 1 ms |
| __computed | 4 | 1 ms |
| __connected | 1685 | 1 ms |
| __setText | 128 | 1 ms |
| __child | 694 | 1 ms |
| __clone | 23 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 704 ms</summary>

74 requests, 3,492 KiB decoded, up to 26 at once; network busy 107 ms, summed 465 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 3,444 ms | 450 |
| js.turn | 1,068 ms | 977 |
| net.headers | 456 ms | 74 |
| style | 186 ms | 902 |
| layout | 119 ms | 902 |
| js.script | 110 ms | 35 |
| text | 72 ms | 874 |
| construct | 50 ms | 902 |
| parse | 16 ms | 1 |
| net.body | 10 ms | 74 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 255 ms | 381 ms | timer |
| js.turn | 112 ms | 253 ms | timer |
| js.turn | 106 ms | 1,047 ms | timer |
| frame | 81 ms | 638 ms |  |
| net.headers | 59 ms | 0 ms | https://duckduckgo.com/ |
| text | 49 ms | 653 ms |  |
| js.turn | 27 ms | 885 ms | timer |
| js.script | 26 ms | 134 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| js.turn | 25 ms | 135 ms | https://duckduckgo.com/ |
| frame | 22 ms | 231 ms |  |
| frame | 19 ms | 78 ms |  |
| parse | 16 ms | 61 ms | https://duckduckgo.com/ |
| frame | 13 ms | 367 ms |  |
| net.headers | 11 ms | 536 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/media/avatar-theverge.2cno0jctjy1xr.png |
| style | 10 ms | 638 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 5133 | 1,000 ms |
| __query | 5271 | 495 ms |
| __runScript | 4 | 46 ms |
| __setAttr | 5448 | 45 ms |
| __root | 28948 | 31 ms |
| __parent | 15040 | 12 ms |
| __getAttr | 6273 | 11 ms |
| __tag | 7628 | 5 ms |
| __insert | 1679 | 4 ms |
| __create | 1715 | 4 ms |
| __url | 714 | 2 ms |
| __kind | 2330 | 1 ms |
| __computed | 24 | 1 ms |
| __connected | 1726 | 1 ms |
| __namespace | 1483 | 1 ms |
| __rect | 16 | 1 ms |
| __outer | 436 | 1 ms |
| __text | 197 | 0 ms |
| __getText | 77 | 0 ms |
| __setText | 92 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 1,336 ms</summary>

17 requests, 3,120 KiB decoded, up to 8 at once; network busy 678 ms, summed 1,094 ms; protocols {'HTTP/2.0': 17}.

| step | total | times |
|---|---|---|
| js.turn | 889 ms | 91 |
| net.headers | 844 ms | 17 |
| net.body | 250 ms | 17 |
| js.script | 239 ms | 18 |
| frame | 91 ms | 25 |
| style | 17 ms | 59 |
| parse | 15 ms | 1 |
| text | 14 ms | 44 |
| layout | 5 ms | 59 |
| construct | 3 ms | 59 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 421 ms | 786 ms | timer |
| js.script | 190 ms | 414 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 185 ms | 419 ms | https://www.google.com/ |
| net.headers | 176 ms | 0 ms | https://www.google.com/ |
| js.turn | 158 ms | 617 ms | timer |
| net.headers | 102 ms | 282 ms | https://fonts.gstatic.com/s/googlesans/v29/4UaGrENHsxJlGDuGo1OIlL3Owp4.woff2 |
| net.body | 91 ms | 176 ms | https://www.google.com/ |
| net.headers | 69 ms | 344 ms | https://fonts.gstatic.com/s/e/notoemoji/17.0/2744/emoji.svg |
| net.headers | 59 ms | 278 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| net.headers | 57 ms | 277 ms | https://www.google.com/xjs/_/ss/k=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAAAACAAAAAAAAAAAQAAAAAAAAAAAAAAAAA |
| net.headers | 47 ms | 277 ms | https://www.google.com/logos/doodles/2027/new-years-day-2027-d-6753651837111414-sdrk2x.png |
| net.headers | 46 ms | 283 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.headers | 44 ms | 831 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 43 ms | 283 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.turn | 43 ms | 1,295 ms | response |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 315 ms |
| __matches | 637 | 30 ms |
| __computed | 147 | 18 ms |
| __query | 588 | 14 ms |
| __parent | 15127 | 8 ms |
| __getAttr | 10172 | 8 ms |
| __root | 14474 | 8 ms |
| __insert | 31 | 4 ms |
| __rect | 93 | 4 ms |
| __url | 209 | 1 ms |
| __setHtml | 10 | 1 ms |
| __setAttr | 175 | 1 ms |
| __tag | 889 | 1 ms |
| __connected | 630 | 0 ms |
| __kind | 498 | 0 ms |
| __setText | 2 | 0 ms |
| __namespace | 299 | 0 ms |
| __create | 35 | 0 ms |
| __removeAttr | 90 | 0 ms |
| __getHtml | 68 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,315 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 278 ms, summed 320 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| js.turn | 290 ms | 43 |
| net.headers | 235 ms | 6 |
| net.body | 85 ms | 6 |
| frame | 56 ms | 15 |
| js.script | 38 ms | 2 |
| text | 12 ms | 19 |
| parse | 9 ms | 1 |
| style | 2 ms | 28 |
| layout | 1 ms | 28 |
| construct | 1 ms | 27 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 219 ms | 3,155 ms | timer |
| net.headers | 91 ms | 3,155 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.body | 69 ms | 3,246 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 63 ms | 0 ms | https://stringmanolo.qzz.io/ |
| js.turn | 38 ms | 116 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 38 ms | 116 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 27 ms | 100 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 23 ms | 73 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| js.turn | 17 ms | 3,378 ms | timer |
| frame | 17 ms | 168 ms |  |
| net.headers | 16 ms | 100 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| net.headers | 15 ms | 73 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.body | 12 ms | 88 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| text | 11 ms | 169 ms |  |
| parse | 9 ms | 63 ms | https://stringmanolo.qzz.io/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 157 ms |
| __cookieSet | 5 | 2 ms |
| __setAttr | 258 | 1 ms |
| __matches | 55 | 1 ms |
| __query | 68 | 0 ms |
| __getAttr | 529 | 0 ms |
| __setText | 55 | 0 ms |
| __url | 84 | 0 ms |
| __root | 498 | 0 ms |
| __insert | 97 | 0 ms |
| __tag | 400 | 0 ms |
| __create | 96 | 0 ms |
| __parent | 259 | 0 ms |
| __kind | 173 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __children | 110 | 0 ms |
| __connected | 103 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |
| __text | 8 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 1,553 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 1,405 ms, summed 1,611 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 5,466 ms | 446 |
| net.headers | 1,579 ms | 18 |
| js.script | 1,259 ms | 4 |
| frame | 33 ms | 10 |
| net.body | 32 ms | 18 |
| parse | 11 ms | 1 |
| text | 9 ms | 20 |
| style | 3 ms | 25 |
| construct | 2 ms | 25 |
| layout | 2 ms | 25 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 4,131 ms | 1,541 ms | __deliver |
| js.script | 1,258 ms | 256 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 1,206 ms | 256 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 138 ms | 97 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 121 ms | 602 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 108 ms | 493 ms | https://stringmanolo.github.io/KyaniteChat/i18n.js |
| net.headers | 102 ms | 96 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |
| net.headers | 100 ms | 1,451 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 98 ms | 728 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |
| net.headers | 94 ms | 260 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |
| net.headers | 92 ms | 1,004 ms | https://stringmanolo.github.io/KyaniteChat/admin.js |
| net.headers | 89 ms | 1,182 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 88 ms | 826 ms | https://stringmanolo.github.io/KyaniteChat/modules/onion-transport.js |
| net.headers | 87 ms | 915 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-torrent.js |
| net.headers | 86 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 8,242 ms |
| __matches | 1887 | 128 ms |
| __query | 20691 | 97 ms |
| __getAttr | 37824 | 38 ms |
| __root | 7835 | 14 ms |
| __getText | 9680 | 12 ms |
| __computed | 1 | 6 ms |
| __rect | 9 | 3 ms |
| __parent | 1947 | 1 ms |
| __setHtml | 25 | 1 ms |
| __setText | 349 | 1 ms |
| __children | 911 | 1 ms |
| __crypto | 15 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __tag | 867 | 1 ms |
| __setAttr | 210 | 0 ms |
| __wasmSpan | 422 | 0 ms |
| __setValue | 3 | 0 ms |
| __kind | 745 | 0 ms |
| __insert | 150 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 4,969 ms</summary>

73 requests, 7,134 KiB decoded, up to 42 at once; network busy 2,908 ms, summed 5,005 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| js.turn | 5,293 ms | 1524 |
| net.headers | 4,401 ms | 73 |
| frame | 2,372 ms | 998 |
| js.script | 1,356 ms | 23 |
| net.body | 604 ms | 73 |
| style | 117 ms | 2002 |
| text | 95 ms | 1218 |
| layout | 83 ms | 2002 |
| construct | 32 ms | 2002 |
| parse | 18 ms | 1 |
| media.decode.video | 5 ms | 2 |
| media.decode.audio | 0 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,293 ms | 3,838 ms | timer |
| js.turn | 924 ms | 2,904 ms | response |
| js.turn | 812 ms | 441 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 812 ms | 441 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 651 ms | 3,843 ms | https://sonar.viously.com/9042108166800/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 567 ms | 636 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 513 ms | 3,302 ms | https://cdn.viously.com/js/sdk/boot.js |
| js.turn | 381 ms | 1,615 ms | __loaded |
| js.turn | 366 ms | 5,136 ms | timer |
| net.body | 320 ms | 4,494 ms | https://sonar.viously.com/9042108166800/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 179 ms | 259 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 179 ms | 259 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| js.script | 167 ms | 1,254 ms | https://www.w3schools.com/html/html5_video.asp#inline-6 |
| js.turn | 167 ms | 1,254 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 148 ms | 0 ms | https://www.w3schools.com/html/html5_video.asp |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 3,105 ms |
| __matches | 4340 | 1,586 ms |
| __query | 4792 | 831 ms |
| __root | 187769 | 100 ms |
| __child | 151581 | 89 ms |
| __sibling | 128552 | 79 ms |
| __parent | 155945 | 76 ms |
| __rect | 383 | 74 ms |
| __namespace | 63030 | 43 ms |
| __tag | 72338 | 42 ms |
| __children | 5607 | 35 ms |
| __getAttr | 22932 | 19 ms |
| __url | 2585 | 8 ms |
| __setAttr | 3755 | 7 ms |
| __setHtml | 227 | 7 ms |
| __attrNames | 4248 | 5 ms |
| __kind | 9508 | 5 ms |
| __create | 2829 | 4 ms |
| __insert | 220 | 3 ms |
| __base | 2118 | 1 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 11,336 ms</summary>

120 requests, 21,582 KiB decoded, up to 42 at once; network busy 1,952 ms, summed 11,748 ms; protocols {'HTTP/2.0': 120}.

| step | total | times |
|---|---|---|
| js.turn | 12,712 ms | 794 |
| net.headers | 10,354 ms | 120 |
| js.script | 1,851 ms | 47 |
| net.body | 1,394 ms | 120 |
| frame | 1,060 ms | 171 |
| style | 146 ms | 526 |
| layout | 118 ms | 526 |
| text | 110 ms | 453 |
| construct | 51 ms | 526 |
| parse | 12 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 2,488 ms | 4,761 ms | timer |
| js.turn | 1,514 ms | 7,347 ms | timer |
| js.script | 1,226 ms | 1,398 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 1,221 ms | 1,402 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 1,106 ms | 3,635 ms | timer |
| js.turn | 683 ms | 11,576 ms | response |
| js.turn | 617 ms | 9,070 ms | response |
| net.body | 476 ms | 228 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 367 ms | 11,024 ms | timer |
| js.turn | 331 ms | 2,844 ms | timer |
| js.script | 299 ms | 968 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 289 ms | 978 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 273 ms | 3,357 ms | timer |
| net.headers | 228 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| net.headers | 214 ms | 828 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMa3OUBGEe.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 17291 | 4,368 ms |
| __query | 6287 | 2,159 ms |
| __runScript | 9 | 1,390 ms |
| __parent | 682614 | 412 ms |
| __root | 712408 | 366 ms |
| __rect | 1714 | 248 ms |
| __tag | 74786 | 59 ms |
| __getAttr | 52237 | 51 ms |
| __setAttr | 9316 | 50 ms |
| __namespace | 42125 | 34 ms |
| __insert | 6818 | 30 ms |
| __sibling | 33890 | 29 ms |
| __child | 17959 | 28 ms |
| __setHtml | 299 | 21 ms |
| __computed | 541 | 19 ms |
| __connected | 22729 | 17 ms |
| __create | 3426 | 14 ms |
| __kind | 12263 | 9 ms |
| __removeAttr | 3413 | 7 ms |
| __utf8Decode | 263 | 7 ms |

missing APIs the scripts mention: document.createElement('div').showPopover, globalThis.EventSource, globalThis.WebGLRenderingContext, navigator.mediaCapabilities, navigator.mediaSession, navigator.serviceWorker

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | chromium | with debug | True | True | 21.0 | True |
| youtube | chromium | with debug | False | False | 0.0 | True |
| w3schools-video | firefox | with debug | True | True | 24.4 | True |
| youtube | firefox | with debug | False | False | 0.0 | True |
| w3schools-video | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | without debug | False | False | n/a | True |

### Errors

| site | errors | distinct | in Chromium | in Firefox |
|---|---|---|---|---|
| google | 2 | 2 | 0 | 0 |
| w3schools-video | 1 | 1 | 220 | 130 |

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
| example | 119 ms | 150 ms | 65 ms | 68 ms | 131% slower than Chromium | 121% slower than Firefox | ok |
| github | 436 ms | 4,460 ms | 1,093 ms | 1,148 ms | 308% slower than Chromium | 289% slower than Firefox | ok |
| duckduckgo | 319 ms | 1,454 ms | 598 ms | 728 ms | 143% slower than Chromium | 100% slower than Firefox | ok |
| google | 187 ms | 1,198 ms | 1,304 ms | 1,385 ms | 9% faster than Chromium | 16% faster than Firefox | ok |
| stringmanolo | 122 ms | 3,332 ms | 3,354 ms | 3,426 ms | 1% faster than Chromium | 3% faster than Firefox | ok |
| kyanitechat | 106 ms | 515 ms | 513 ms | 672 ms | 0% slower than Chromium | 31% faster than Firefox | ok |
| w3schools-video | 172 ms | 5,406 ms | 44,678 ms | 44,270 ms | not comparable | not comparable | ok |
| youtube | 735 ms | 11,055 ms | 2,889 ms | 4,994 ms | 283% slower than Chromium | 121% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| dom-create | 480 ms | 8 ms | 14 ms | 5614% slower than Chromium | 3329% slower than Firefox |
| js-regex | 147 ms | 14 ms | 19 ms | 935% slower than Chromium | 674% slower than Firefox |
| dom-query | 171 ms | 17 ms | 17 ms | 912% slower than Chromium | 906% slower than Firefox |
| js-json | 118 ms | 21 ms | 23 ms | 470% slower than Chromium | 413% slower than Firefox |
| js-loop | 536 ms | 95 ms | 43 ms | 462% slower than Chromium | 1147% slower than Firefox |
| js-array-sort | 135 ms | 32 ms | 10 ms | 327% slower than Chromium | 1250% slower than Firefox |
| js-calls | 12 ms | 4 ms | 1 ms | 233% slower than Chromium | 1100% slower than Firefox |
| js-strings | 48 ms | 17 ms | 20 ms | 187% slower than Chromium | 140% slower than Firefox |
| layout-grid | 66 ms | 34 ms | 54 ms | 94% slower than Chromium | 23% slower than Firefox |
| layout-flex | 58 ms | 31 ms | 47 ms | 86% slower than Chromium | 23% slower than Firefox |
| layout-table | 71 ms | 40 ms | 57 ms | 79% slower than Chromium | 24% slower than Firefox |
| css-selectors | 72 ms | 42 ms | 59 ms | 70% slower than Chromium | 22% slower than Firefox |
| css-gradient | 50 ms | 30 ms | 50 ms | 64% slower than Chromium | 1% faster than Firefox |
| css-box-shadow | 63 ms | 40 ms | 50 ms | 57% slower than Chromium | 27% slower than Firefox |
| css-text-shadow | 50 ms | 33 ms | 52 ms | 51% slower than Chromium | 5% faster than Firefox |
| css-border-radius | 49 ms | 33 ms | 52 ms | 49% slower than Chromium | 7% faster than Firefox |
| layout-inline-block | 51 ms | 35 ms | 56 ms | 47% slower than Chromium | 9% faster than Firefox |
| css-opacity | 52 ms | 35 ms | 50 ms | 46% slower than Chromium | 3% slower than Firefox |
| layout-block | 50 ms | 34 ms | 45 ms | 46% slower than Chromium | 10% slower than Firefox |
| css-filter-blur | 49 ms | 34 ms | 58 ms | 44% slower than Chromium | 19% faster than Firefox |
| css-position-sticky | 50 ms | 35 ms | 56 ms | 43% slower than Chromium | 10% faster than Firefox |
| css-plain | 51 ms | 36 ms | 57 ms | 40% slower than Chromium | 12% faster than Firefox |
| dom-style-reflow | 48 ms | 38 ms | 16 ms | 27% slower than Chromium | 200% slower than Firefox |
| css-transform | 48 ms | 42 ms | 68 ms | 16% slower than Chromium | 41% faster than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| js.turn | 26,298 ms |
| net.headers | 22,497 ms |
| frame | 10,077 ms |
| js.script | 7,949 ms |
| net.body | 3,872 ms |
| layout | 617 ms |
| style | 571 ms |
| text | 414 ms |
| construct | 200 ms |
| parse | 134 ms |
| media.decode.video | 7 ms |
| media.decode.audio | 0 ms |

<details><summary>example: 150 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 126 ms, summed 126 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 126 ms | 2 |
| frame | 27 ms | 6 |
| text | 5 ms | 8 |
| construct | 3 ms | 11 |
| style | 2 ms | 13 |
| js.turn | 1 ms | 10 |
| layout | 1 ms | 13 |
| parse | 0 ms | 1 |
| js.script | 0 ms | 1 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 110 ms | 0 ms | https://example.com/ |
| net.headers | 16 ms | 112 ms | https://example.com/s.js |
| frame | 8 ms | 150 ms |  |
| frame | 6 ms | 114 ms |  |
| frame | 4 ms | 159 ms |  |
| frame | 4 ms | 162 ms |  |
| frame | 3 ms | 11 ms |  |
| frame | 2 ms | 119 ms |  |
| construct | 2 ms | 1 ms |  |
| text | 2 ms | 151 ms |  |
| text | 2 ms | 4 ms |  |
| text | 1 ms | 114 ms |  |
| style | 1 ms | -2 ms |  |
| parse | 0 ms | 110 ms | https://example.com/ |
| js.turn | 0 ms | 150 ms | https://example.com/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 9 | 0 ms |
| __insert | 9 | 0 ms |
| __root | 35 | 0 ms |
| __query | 11 | 0 ms |
| __tag | 36 | 0 ms |
| __kind | 15 | 0 ms |
| __children | 5 | 0 ms |
| __create | 2 | 0 ms |
| __document | 1 | 0 ms |
| __connected | 9 | 0 ms |
| __setAttr | 1 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 4,460 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 1,171 ms, summed 4,367 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| js.turn | 3,638 ms | 155 |
| net.headers | 2,584 ms | 108 |
| net.body | 1,782 ms | 108 |
| js.script | 1,334 ms | 6 |
| frame | 443 ms | 54 |
| style | 59 ms | 100 |
| layout | 30 ms | 100 |
| text | 17 ms | 59 |
| parse | 16 ms | 1 |
| construct | 12 ms | 100 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,028 ms | 2,752 ms | timer |
| js.turn | 723 ms | 1,993 ms | timer |
| js.script | 679 ms | 1,189 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 679 ms | 1,189 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 596 ms | 534 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 596 ms | 534 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| net.headers | 264 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| js.turn | 172 ms | 3,824 ms | timer |
| net.body | 105 ms | 414 ms | https://github.githubassets.com/assets/copilot-200a1ebea10c78ed.webp |
| net.body | 102 ms | 414 ms | https://github.githubassets.com/assets/changelog-f3cfe2d3a6b4818b.webp |
| net.body | 98 ms | 264 ms | https://github.com/stringmanolo/kyanite-browser |
| net.body | 98 ms | 414 ms | https://github.githubassets.com/assets/platform-dark-5652b3fee35ced8b.webp |
| net.body | 98 ms | 414 ms | https://github.githubassets.com/assets/changelog-dark-8aa733db00350e61.webp |
| net.body | 90 ms | 412 ms | https://github.githubassets.com/assets/high-contrast-cookie-9da5ef4cac650208.js |
| net.body | 88 ms | 414 ms | https://github.githubassets.com/assets/copilot-dark-16171b0d3080e70f.webp |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 9151 | 665 ms |
| __parent | 565270 | 483 ms |
| __root | 590117 | 474 ms |
| __query | 733 | 69 ms |
| __getAttr | 7226 | 12 ms |
| __tag | 8556 | 11 ms |
| __cookieSet | 3 | 9 ms |
| __setAttr | 2097 | 7 ms |
| __insert | 796 | 4 ms |
| __rect | 74 | 3 ms |
| __kind | 3036 | 3 ms |
| __create | 748 | 2 ms |
| __url | 261 | 2 ms |
| __connected | 1685 | 2 ms |
| __namespace | 948 | 2 ms |
| __setHtml | 16 | 1 ms |
| __computed | 4 | 1 ms |
| __child | 694 | 1 ms |
| __sibling | 621 | 1 ms |
| __children | 377 | 1 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 1,454 ms</summary>

74 requests, 3,501 KiB decoded, up to 31 at once; network busy 831 ms, summed 5,912 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| net.headers | 5,372 ms | 74 |
| frame | 4,021 ms | 268 |
| js.turn | 1,392 ms | 723 |
| net.body | 540 ms | 74 |
| js.script | 146 ms | 35 |
| style | 121 ms | 541 |
| layout | 100 ms | 541 |
| construct | 29 ms | 541 |
| text | 17 ms | 261 |
| parse | 13 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 391 ms | 990 ms | timer |
| js.turn | 286 ms | 652 ms | timer |
| net.headers | 221 ms | 0 ms | https://duckduckgo.com/ |
| js.turn | 161 ms | 2,160 ms | timer |
| net.headers | 138 ms | 312 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/0oekt81zrw_hd.js |
| net.headers | 138 ms | 312 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/19cq-w-koedik.js |
| net.headers | 138 ms | 312 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/1quxtjynwtjwx.js |
| net.headers | 138 ms | 312 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2sxchxvxwhm13.js |
| net.headers | 138 ms | 313 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/0432-1z4_z0y4.js |
| net.headers | 138 ms | 312 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/1hw13uxi8czao.js |
| net.headers | 138 ms | 312 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2v4xsp43szarr.js |
| net.headers | 138 ms | 312 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2tjqqzyhfma-a.js |
| net.headers | 138 ms | 312 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| net.headers | 138 ms | 312 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/07kn9ek3n9kxe.js |
| net.headers | 138 ms | 312 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/1c4o-bgoenv2s.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 3598 | 470 ms |
| __query | 3728 | 219 ms |
| __runScript | 4 | 202 ms |
| __setAttr | 5116 | 35 ms |
| __root | 23584 | 30 ms |
| __parent | 14307 | 15 ms |
| __getAttr | 5975 | 12 ms |
| __tag | 7208 | 8 ms |
| __insert | 1693 | 5 ms |
| __create | 1666 | 4 ms |
| __url | 713 | 3 ms |
| __kind | 2287 | 2 ms |
| __connected | 1740 | 2 ms |
| __namespace | 1147 | 1 ms |
| __computed | 24 | 1 ms |
| __rect | 18 | 1 ms |
| __outer | 318 | 1 ms |
| __text | 201 | 0 ms |
| __child | 283 | 0 ms |
| __remove | 39 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 1,198 ms</summary>

16 requests, 3,664 KiB decoded, up to 7 at once; network busy 443 ms, summed 712 ms; protocols {'HTTP/2.0': 16}.

| step | total | times |
|---|---|---|
| js.turn | 803 ms | 80 |
| net.headers | 553 ms | 16 |
| js.script | 358 ms | 17 |
| net.body | 159 ms | 16 |
| frame | 111 ms | 20 |
| style | 19 ms | 62 |
| parse | 11 ms | 1 |
| layout | 6 ms | 62 |
| text | 5 ms | 31 |
| construct | 4 ms | 62 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 290 ms | 817 ms | timer |
| js.script | 289 ms | 418 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 285 ms | 422 ms | https://www.google.com/ |
| net.headers | 149 ms | 4 ms | https://www.google.com/ |
| net.headers | 91 ms | 172 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 88 ms | 715 ms | timer |
| net.headers | 74 ms | 170 ms | https://fonts.gstatic.com/l/font?kit=Yq6P-KqIXTD0t4D9z1ESnKM3-HpFabt0B9NCbApLdGkN-Le66x_YHo73OOwmFCzY9mNlm3ynx |
| net.headers | 63 ms | 170 ms | https://fonts.gstatic.com/s/googlesans/v29/4UaGrENHsxJlGDuGo1OIlL3Owp4.woff2 |
| net.body | 52 ms | 263 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.script | 47 ms | 364 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.turn | 46 ms | 365 ms | https://www.google.com/ |
| net.body | 41 ms | 244 ms | https://fonts.gstatic.com/l/font?kit=Yq6P-KqIXTD0t4D9z1ESnKM3-HpFabt0B9NCbApLdGkN-Le66x_YHo73OOwmFCzY9mNlm3ynx |
| js.turn | 30 ms | 1,169 ms | response |
| net.headers | 29 ms | 865 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 21 ms | 164 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 6 | 292 ms |
| __computed | 121 | 13 ms |
| __matches | 347 | 13 ms |
| __getAttr | 5354 | 8 ms |
| __query | 371 | 8 ms |
| __parent | 6622 | 7 ms |
| __root | 6544 | 7 ms |
| __rect | 81 | 4 ms |
| __insert | 61 | 2 ms |
| __url | 214 | 2 ms |
| __setAttr | 160 | 1 ms |
| __tag | 805 | 1 ms |
| __setHtml | 7 | 1 ms |
| __kind | 431 | 0 ms |
| __connected | 346 | 0 ms |
| __setText | 2 | 0 ms |
| __namespace | 236 | 0 ms |
| __removeAttr | 59 | 0 ms |
| __create | 56 | 0 ms |
| __getHtml | 57 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,332 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 260 ms, summed 344 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| net.headers | 299 ms | 6 |
| js.turn | 277 ms | 40 |
| frame | 60 ms | 14 |
| js.script | 56 ms | 2 |
| net.body | 45 ms | 6 |
| construct | 4 ms | 26 |
| text | 3 ms | 12 |
| style | 2 ms | 27 |
| layout | 2 ms | 27 |
| parse | 1 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 169 ms | 3,245 ms | timer |
| net.headers | 113 ms | 0 ms | https://stringmanolo.qzz.io/ |
| net.headers | 68 ms | 3,245 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| js.turn | 56 ms | 188 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 56 ms | 188 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 39 ms | 135 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 35 ms | 115 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.turn | 28 ms | 3,420 ms | timer |
| net.headers | 24 ms | 135 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| net.headers | 20 ms | 114 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| net.body | 18 ms | 3,314 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.body | 17 ms | 150 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.turn | 16 ms | 249 ms | timer |
| frame | 12 ms | 265 ms |  |
| net.body | 8 ms | 159 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 131 ms |
| __cookieSet | 5 | 2 ms |
| __setAttr | 258 | 2 ms |
| __matches | 60 | 1 ms |
| __getAttr | 529 | 1 ms |
| __root | 513 | 1 ms |
| __query | 73 | 1 ms |
| __setText | 55 | 1 ms |
| __url | 84 | 0 ms |
| __tag | 400 | 0 ms |
| __insert | 97 | 0 ms |
| __create | 96 | 0 ms |
| __parent | 259 | 0 ms |
| __kind | 173 | 0 ms |
| __children | 110 | 0 ms |
| __connected | 103 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |
| __removeAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 515 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 309 ms, summed 331 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 445 ms | 435 |
| js.script | 375 ms | 4 |
| net.headers | 306 ms | 18 |
| net.body | 25 ms | 18 |
| frame | 24 ms | 5 |
| text | 4 ms | 9 |
| construct | 4 ms | 11 |
| style | 3 ms | 11 |
| parse | 3 ms | 1 |
| layout | 2 ms | 11 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 373 ms | 140 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 353 ms | 140 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 97 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 32 ms | 173 ms | https://stringmanolo.github.io/KyaniteChat/modules/vault.js |
| net.headers | 19 ms | 493 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 11 ms | 146 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |
| net.headers | 11 ms | 100 ms | https://stringmanolo.github.io/KyaniteChat/invite.js |
| net.headers | 11 ms | 205 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| net.headers | 11 ms | 303 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 11 ms | 319 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| net.headers | 11 ms | 479 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 11 ms | 231 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 10 ms | 258 ms | https://stringmanolo.github.io/KyaniteChat/modules/onion-transport.js |
| net.headers | 10 ms | 292 ms | https://stringmanolo.github.io/KyaniteChat/modules/sas.js |
| net.headers | 10 ms | 247 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 12,473 ms |
| __query | 20479 | 95 ms |
| __matches | 1868 | 82 ms |
| __getAttr | 37444 | 54 ms |
| __getText | 9585 | 14 ms |
| __root | 7766 | 12 ms |
| __rect | 8 | 3 ms |
| __computed | 1 | 2 ms |
| __parent | 1939 | 2 ms |
| __setText | 348 | 2 ms |
| __children | 903 | 1 ms |
| __setHtml | 23 | 1 ms |
| __tag | 859 | 1 ms |
| __crypto | 15 | 1 ms |
| __setAttr | 210 | 1 ms |
| __wasmSpan | 422 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __kind | 738 | 1 ms |
| __insert | 150 | 0 ms |
| __create | 149 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 5,406 ms</summary>

73 requests, 7,137 KiB decoded, up to 40 at once; network busy 2,753 ms, summed 4,962 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| js.turn | 5,780 ms | 1455 |
| net.headers | 4,511 ms | 73 |
| frame | 3,143 ms | 988 |
| js.script | 1,483 ms | 23 |
| net.body | 452 ms | 73 |
| style | 109 ms | 1986 |
| layout | 107 ms | 1986 |
| text | 28 ms | 186 |
| construct | 27 ms | 1986 |
| parse | 12 ms | 1 |
| media.decode.video | 7 ms | 2 |
| media.decode.audio | 0 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,328 ms | 4,344 ms | timer |
| js.turn | 1,203 ms | 3,129 ms | response |
| js.turn | 898 ms | 521 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 898 ms | 521 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| js.turn | 632 ms | 5,678 ms | timer |
| net.headers | 580 ms | 4,348 ms | https://sonar.viously.com/7842821393018/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 567 ms | 790 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 552 ms | 3,766 ms | https://cdn.viously.com/js/sdk/boot.js |
| js.turn | 417 ms | 1,750 ms | __loaded |
| net.body | 308 ms | 4,928 ms | https://sonar.viously.com/7842821393018/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 250 ms | 268 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 250 ms | 268 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| net.headers | 142 ms | 0 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 135 ms | 5,260 ms | https://cdn.viously.com/js/sdk/meta.js |
| js.script | 130 ms | 1,609 ms | https://www.w3schools.com/lib/w3schools_footer.v1.0.2.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 3,046 ms |
| __matches | 3086 | 1,004 ms |
| __query | 3538 | 488 ms |
| __root | 184007 | 155 ms |
| __child | 151581 | 146 ms |
| __parent | 155945 | 130 ms |
| __sibling | 128552 | 126 ms |
| __tag | 70626 | 73 ms |
| __namespace | 63030 | 71 ms |
| __children | 5607 | 60 ms |
| __getAttr | 21648 | 31 ms |
| __rect | 383 | 29 ms |
| __utf8Decode | 6 | 20 ms |
| __url | 2585 | 11 ms |
| __kind | 8652 | 10 ms |
| __setHtml | 227 | 10 ms |
| __setAttr | 2899 | 9 ms |
| __attrNames | 4248 | 8 ms |
| __create | 1973 | 4 ms |
| __insert | 220 | 3 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 11,055 ms</summary>

119 requests, 21,605 KiB decoded, up to 42 at once; network busy 1,956 ms, summed 9,486 ms; protocols {'HTTP/2.0': 119}.

| step | total | times |
|---|---|---|
| js.turn | 12,257 ms | 901 |
| net.headers | 8,628 ms | 119 |
| js.script | 2,500 ms | 47 |
| frame | 1,368 ms | 181 |
| net.body | 858 ms | 119 |
| style | 168 ms | 545 |
| layout | 110 ms | 552 |
| construct | 31 ms | 552 |
| text | 18 ms | 263 |
| parse | 5 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 2,226 ms | 4,601 ms | timer |
| js.script | 1,726 ms | 1,413 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 1,722 ms | 1,417 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 1,113 ms | 6,928 ms | timer |
| js.turn | 757 ms | 3,820 ms | timer |
| js.turn | 554 ms | 11,356 ms | response |
| net.headers | 490 ms | 1,548 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 484 ms | 8,314 ms | response |
| net.body | 414 ms | 273 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.script | 402 ms | 825 ms | https://www.youtube.com/s/player/4c4e7363/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 395 ms | 833 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 344 ms | 10,798 ms | timer |
| js.turn | 331 ms | 8,801 ms | response |
| js.turn | 277 ms | 3,317 ms | timer |
| net.headers | 273 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 17291 | 2,006 ms |
| __query | 6383 | 1,451 ms |
| __runScript | 9 | 1,276 ms |
| __parent | 686682 | 583 ms |
| __root | 716757 | 572 ms |
| __rect | 1718 | 193 ms |
| __tag | 74889 | 85 ms |
| __getAttr | 52282 | 76 ms |
| __namespace | 42174 | 51 ms |
| __setAttr | 9342 | 50 ms |
| __sibling | 33773 | 34 ms |
| __insert | 6829 | 31 ms |
| __connected | 22794 | 23 ms |
| __child | 17911 | 21 ms |
| __setHtml | 302 | 18 ms |
| __computed | 548 | 15 ms |
| __kind | 12280 | 12 ms |
| __create | 3440 | 11 ms |
| __cookieSet | 8 | 10 ms |
| __removeAttr | 3411 | 7 ms |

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
| w3schools-video | 2 | 2 | 237 | 139 |

<details><summary>google</summary>

```
1 x [js error] TypeError: cannot read property 'insertRule' of undefined
1 x [js error] TypeError: cannot read property 'getBoundingClientRect' of null
```
</details>

<details><summary>w3schools-video</summary>

```
1 x media: no sound, no sound device (waveOut error N)
1 x [js error] [FastCMP] EU CMP bootstrap wait failed: CMP status is in an error state.
```
</details>

## Compression speed (codecs-linux-arm64)

The same decoder libraries the browser uses, on 4 MiB of HTML-like text. Requests are not compressed by any browser tested.

```
gzip compress          56.2 ms      67 MB/s  result 427112 bytes
gzip decompress         7.2 ms     524 MB/s  result 3776065 bytes
brotli compress        69.3 ms      54 MB/s  result 277731 bytes
brotli decompress       3.3 ms    1135 MB/s  result 3776065 bytes
```

## Compression speed (codecs-linux)

The same decoder libraries the browser uses, on 4 MiB of HTML-like text. Requests are not compressed by any browser tested.

```
gzip compress          86.2 ms      44 MB/s  result 427112 bytes
gzip decompress         5.1 ms     740 MB/s  result 3776065 bytes
brotli compress        73.4 ms      51 MB/s  result 277731 bytes
brotli decompress       3.9 ms     957 MB/s  result 3776065 bytes
```

