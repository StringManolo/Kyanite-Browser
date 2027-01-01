# Kyanite Browser: performance and errors

A load is complete at the last network or script activity before 4 s of quiet. Times are the median of the runs. Public sites change and CI machines vary, so compare trends and large gaps, not small differences.

Chromium and Firefox run on the Linux runner of the same architecture; for Windows and Android they are a reference from another machine, not a like for like comparison.

## android

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 359 ms | 399 ms | 67 ms | 65 ms | 497% slower than Chromium | 517% slower than Firefox | ok |
| github | 1,053 ms | 4,472 ms | 718 ms | 739 ms | 523% slower than Chromium | 505% slower than Firefox | ok |
| duckduckgo | 675 ms | 1,270 ms | 339 ms | 355 ms | 274% slower than Chromium | 258% slower than Firefox | ok |
| google | 1,284 ms | 1,340 ms | 1,289 ms | 1,305 ms | 4% slower than Chromium | 3% slower than Firefox | ok |
| stringmanolo | 743 ms | 4,478 ms | 3,266 ms | 3,310 ms | 37% slower than Chromium | 35% slower than Firefox | ok |
| kyanitechat | 645 ms | 1,704 ms | 192 ms | 169 ms | 790% slower than Chromium | 907% slower than Firefox | ok |
| w3schools-video | 683 ms | 4,830 ms | 44,171 ms | 44,976 ms | 814% faster than Chromium | 831% faster than Firefox | ok |
| youtube | 1,701 ms | 11,620 ms | 2,327 ms | 3,498 ms | 399% slower than Chromium | 232% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| dom-create | 7,340 ms | 2 ms | 9 ms | 293500% slower than Chromium | 81456% slower than Firefox |
| dom-query | 290 ms | 7 ms | 11 ms | 3819% slower than Chromium | 2536% slower than Firefox |
| css-plain | 265 ms | 22 ms | 33 ms | 1131% slower than Chromium | 707% slower than Firefox |
| layout-flex | 196 ms | 20 ms | 38 ms | 865% slower than Chromium | 422% slower than Firefox |
| css-transform | 186 ms | 20 ms | 35 ms | 832% slower than Chromium | 437% slower than Firefox |
| layout-grid | 218 ms | 26 ms | 32 ms | 756% slower than Chromium | 580% slower than Firefox |
| css-text-shadow | 188 ms | 22 ms | 32 ms | 753% slower than Chromium | 496% slower than Firefox |
| css-position-sticky | 190 ms | 22 ms | 33 ms | 752% slower than Chromium | 481% slower than Firefox |
| layout-table | 192 ms | 23 ms | 39 ms | 749% slower than Chromium | 397% slower than Firefox |
| css-border-radius | 184 ms | 22 ms | 33 ms | 731% slower than Chromium | 458% slower than Firefox |
| layout-block | 206 ms | 25 ms | 28 ms | 726% slower than Chromium | 629% slower than Firefox |
| css-gradient | 181 ms | 23 ms | 33 ms | 685% slower than Chromium | 444% slower than Firefox |
| css-box-shadow | 217 ms | 28 ms | 31 ms | 673% slower than Chromium | 592% slower than Firefox |
| layout-inline-block | 198 ms | 26 ms | 35 ms | 664% slower than Chromium | 459% slower than Firefox |
| js-regex | 66 ms | 9 ms | 12 ms | 617% slower than Chromium | 450% slower than Firefox |
| css-opacity | 173 ms | 26 ms | 33 ms | 572% slower than Chromium | 424% slower than Firefox |
| css-selectors | 190 ms | 29 ms | 35 ms | 563% slower than Chromium | 440% slower than Firefox |
| css-filter-blur | 207 ms | 33 ms | 35 ms | 527% slower than Chromium | 486% slower than Firefox |
| js-json | 57 ms | 15 ms | 14 ms | 275% slower than Chromium | 307% slower than Firefox |
| js-array-sort | 57 ms | 19 ms | 8 ms | 202% slower than Chromium | 612% slower than Firefox |
| js-calls | 8 ms | 3 ms | 2 ms | 176% slower than Chromium | 300% slower than Firefox |
| js-loop | 182 ms | 68 ms | 34 ms | 166% slower than Chromium | 435% slower than Firefox |
| dom-style-reflow | 32 ms | 18 ms | 7 ms | 83% slower than Chromium | 357% slower than Firefox |
| js-strings | 20 ms | 12 ms | 12 ms | 67% slower than Chromium | 67% slower than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| net.headers | 46,791 ms |
| js.turn | 27,042 ms |
| frame | 20,991 ms |
| js.script | 16,189 ms |
| net.body | 4,148 ms |
| layout | 552 ms |
| style | 549 ms |
| text | 352 ms |
| parse | 256 ms |
| construct | 140 ms |
| media.decode.video | 35 ms |
| media.decode.audio | 1 ms |

<details><summary>example: 399 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 254 ms, summed 254 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| frame | 348 ms | 5 |
| net.headers | 254 ms | 2 |
| parse | 6 ms | 1 |
| text | 5 ms | 9 |
| style | 3 ms | 11 |
| js.turn | 1 ms | 7 |
| layout | 0 ms | 11 |
| js.script | 0 ms | 1 |
| construct | 0 ms | 11 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 233 ms | 0 ms | https://example.com/ |
| frame | 90 ms | 215 ms |  |
| frame | 85 ms | 399 ms |  |
| frame | 74 ms | 545 ms |  |
| frame | 60 ms | 484 ms |  |
| frame | 39 ms | 320 ms |  |
| net.headers | 21 ms | 320 ms | https://example.com/s.js |
| parse | 6 ms | 305 ms | https://example.com/ |
| text | 5 ms | 400 ms |  |
| style | 2 ms | 0 ms |  |
| style | 0 ms | -1 ms |  |
| js.turn | 0 ms | 399 ms | https://example.com/ |
| js.script | 0 ms | 399 ms | https://example.com/s.js |
| text | 0 ms | 2 ms |  |
| style | 0 ms | 320 ms |  |

</details>

<details><summary>github: 4,472 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 1,907 ms, summed 9,130 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 8,620 ms | 108 |
| js.turn | 2,496 ms | 131 |
| frame | 1,562 ms | 40 |
| js.script | 922 ms | 6 |
| net.body | 510 ms | 108 |
| style | 106 ms | 79 |
| layout | 41 ms | 79 |
| parse | 22 ms | 1 |
| text | 11 ms | 51 |
| construct | 8 ms | 79 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 909 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| js.turn | 694 ms | 2,872 ms | timer |
| js.turn | 517 ms | 1,738 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 517 ms | 1,738 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 484 ms | 2,356 ms | timer |
| js.turn | 355 ms | 1,334 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 355 ms | 1,334 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| net.headers | 305 ms | 925 ms | https://github.githubassets.com/assets/react-core.909cf0d8da539007.module.css |
| net.headers | 299 ms | 925 ms | https://github.githubassets.com/assets/light-8a97673f00e497fa.css |
| net.headers | 298 ms | 927 ms | https://github.githubassets.com/assets/platform-025c223913033b6d.webp |
| net.headers | 296 ms | 935 ms | https://avatars.githubusercontent.com/u/56775178?s=60&v=4 |
| net.headers | 288 ms | 942 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| net.headers | 284 ms | 928 ms | https://github.githubassets.com/assets/copilot-200a1ebea10c78ed.webp |
| net.headers | 281 ms | 926 ms | https://github.githubassets.com/assets/34019.bd7879412e763660.module.css |
| net.headers | 276 ms | 932 ms | https://github.githubassets.com/assets/universe-9af583553ea01049.webp |

</details>

<details><summary>duckduckgo: 1,270 ms</summary>

73 requests, 3,473 KiB decoded, up to 28 at once; network busy 801 ms, summed 3,150 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| frame | 4,194 ms | 94 |
| net.headers | 2,663 ms | 73 |
| js.turn | 831 ms | 325 |
| net.body | 487 ms | 73 |
| js.script | 95 ms | 35 |
| style | 67 ms | 206 |
| layout | 58 ms | 206 |
| construct | 19 ms | 206 |
| text | 11 ms | 126 |
| parse | 11 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 559 ms | 3 ms | https://duckduckgo.com/ |
| js.turn | 316 ms | 1,008 ms | timer |
| js.turn | 118 ms | 831 ms | timer |
| js.turn | 96 ms | 2,524 ms | timer |
| frame | 93 ms | 582 ms |  |
| net.headers | 63 ms | 582 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/187szxdtjwt-d.js |
| net.headers | 63 ms | 582 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/28-kyxhsh6gh2.js |
| net.headers | 63 ms | 582 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/1quxtjynwtjwx.js |
| net.headers | 63 ms | 582 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/3a-19n2i9_u0e.js |
| net.headers | 63 ms | 582 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/turbopack-0k602o5mrymuu.js |
| net.headers | 62 ms | 583 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/iNjP32Eapdc1ogYurrvFA/_buildManifest.js |
| net.headers | 62 ms | 583 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/iNjP32Eapdc1ogYurrvFA/_ssgManifest.js |
| net.headers | 62 ms | 582 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/07kn9ek3n9kxe.js |
| net.headers | 62 ms | 582 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2tjqqzyhfma-a.js |
| net.headers | 61 ms | 582 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2sxchxvxwhm13.js |

</details>

<details><summary>google: 1,340 ms</summary>

7 requests, 781 KiB decoded, up to 2 at once; network busy 1,273 ms, summed 1,835 ms; protocols {'HTTP/2.0': 7}.

| step | total | times |
|---|---|---|
| net.headers | 1,756 ms | 7 |
| js.turn | 716 ms | 28 |
| js.script | 620 ms | 10 |
| frame | 228 ms | 7 |
| net.body | 79 ms | 7 |
| parse | 6 ms | 1 |
| style | 4 ms | 17 |
| layout | 4 ms | 17 |
| text | 1 ms | 12 |
| construct | 1 ms | 17 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 614 ms | 645 ms | https://www.google.com/ |
| js.script | 614 ms | 645 ms | https://www.google.com/#inline-7 |
| net.headers | 610 ms | 0 ms | https://www.google.com/ |
| net.headers | 554 ms | 646 ms | https://www.gstatic.com/og/_/js/k=og.qtm.en_US.UTZ9UvtG7Dk.es5.O/rt=j/m=qabr,q_dnp,qcwid,qapid,qald,qads/exm=q |
| net.headers | 548 ms | 646 ms | https://www.gstatic.com/og/_/ss/k=og.qtm.rdydnOekVZs.L.X.O/m=qcwid,d_b_gm3,d_wi_gm3,d_lo_gm3/excm=qaaw,qadd,qa |
| js.turn | 93 ms | 1,284 ms | timer |
| frame | 58 ms | 192 ms |  |
| frame | 55 ms | 136 ms |  |
| net.body | 40 ms | 1,300 ms | https://www.google.com/xjs/_/js/k=xjs.hp.en.F37WEs4CnIk.es5.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.body | 25 ms | 1,200 ms | https://www.gstatic.com/og/_/js/k=og.qtm.en_US.UTZ9UvtG7Dk.es5.O/rt=j/m=qabr,q_dnp,qcwid,qapid,qald,qads/exm=q |
| frame | 25 ms | 1,260 ms |  |
| frame | 24 ms | 1,399 ms |  |
| frame | 24 ms | 250 ms |  |
| frame | 21 ms | 1,378 ms |  |
| frame | 21 ms | 2,254 ms |  |

</details>

<details><summary>stringmanolo: 4,478 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 1,412 ms, summed 1,494 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| net.headers | 1,398 ms | 6 |
| js.turn | 753 ms | 31 |
| frame | 441 ms | 14 |
| net.body | 96 ms | 6 |
| js.script | 44 ms | 2 |
| parse | 3 ms | 1 |
| style | 2 ms | 25 |
| text | 2 ms | 18 |
| layout | 2 ms | 25 |
| construct | 0 ms | 25 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 711 ms | 8 ms | https://stringmanolo.qzz.io/ |
| js.turn | 661 ms | 3,870 ms | timer |
| net.headers | 554 ms | 3,870 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.body | 53 ms | 4,425 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| frame | 51 ms | 174 ms |  |
| frame | 51 ms | 123 ms |  |
| js.turn | 44 ms | 824 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 44 ms | 824 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 44 ms | 772 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| net.body | 41 ms | 756 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| frame | 38 ms | 771 ms |  |
| frame | 34 ms | 4,651 ms |  |
| frame | 34 ms | 4,582 ms |  |
| frame | 34 ms | 4,616 ms |  |
| net.headers | 33 ms | 723 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |

</details>

<details><summary>kyanitechat: 1,704 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 1,555 ms, summed 1,732 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| net.headers | 1,693 ms | 18 |
| js.script | 957 ms | 4 |
| js.turn | 930 ms | 448 |
| frame | 258 ms | 7 |
| net.body | 38 ms | 18 |
| parse | 6 ms | 1 |
| style | 6 ms | 13 |
| construct | 3 ms | 13 |
| layout | 1 ms | 13 |
| text | 1 ms | 12 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 954 ms | 747 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 867 ms | 747 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 617 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 137 ms | 753 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |
| net.headers | 89 ms | 1,081 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 87 ms | 1,614 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 84 ms | 625 ms | https://stringmanolo.github.io/KyaniteChat/invite.js |
| net.headers | 81 ms | 1,442 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| net.headers | 81 ms | 998 ms | https://stringmanolo.github.io/KyaniteChat/i18n.js |
| net.headers | 79 ms | 623 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |
| net.headers | 65 ms | 1,271 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-torrent.js |
| net.headers | 61 ms | 1,173 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |
| frame | 56 ms | 164 ms |  |
| frame | 51 ms | 1,705 ms |  |
| frame | 51 ms | 113 ms |  |

</details>

<details><summary>w3schools-video: 4,830 ms</summary>

70 requests, 6,695 KiB decoded, up to 37 at once; network busy 3,438 ms, summed 10,652 ms; protocols {'HTTP/2.0': 70}.

| step | total | times |
|---|---|---|
| net.headers | 10,139 ms | 70 |
| frame | 4,628 ms | 150 |
| js.turn | 3,518 ms | 481 |
| js.script | 2,592 ms | 23 |
| net.body | 513 ms | 70 |
| style | 71 ms | 300 |
| media.decode.video | 35 ms | 2 |
| layout | 32 ms | 300 |
| text | 28 ms | 166 |
| parse | 18 ms | 1 |
| construct | 18 ms | 300 |
| media.decode.audio | 1 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 2,190 ms | 1,171 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 2,190 ms | 1,171 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 844 ms | 1,955 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 640 ms | 0 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 628 ms | 1,172 ms | https://www.flashb.id/universal/55f786fc-6e0e-5368-ade6-451e5d54251d.js |
| net.headers | 556 ms | 2,804 ms | https://assets.sparteo.com/dependencies.js |
| js.turn | 324 ms | 3,599 ms | __loaded |
| net.headers | 277 ms | 659 ms | https://www.w3schools.com/images/img_fa_nextmove_300.png |
| net.headers | 247 ms | 653 ms | https://www.w3schools.com/lib/topnav/adventure-app/images/screen-map.png |
| net.headers | 246 ms | 654 ms | https://www.w3schools.com/lib/topnav/images/lynxlogo.svg |
| js.turn | 230 ms | 4,603 ms | response |
| net.headers | 206 ms | 654 ms | https://www.w3schools.com/lib/topnav/images/colorpicker2000.png |
| net.headers | 200 ms | 660 ms | https://www.w3schools.com/adventure/img/map/mushroom.png |
| net.headers | 196 ms | 664 ms | https://www.w3schools.com/lib/uic.js?v=1.0.12 |
| net.headers | 195 ms | 3,611 ms | https://www.w3schools.com/lib/topnav/adventure-app/images/screen-league.png |

</details>

<details><summary>youtube: 11,620 ms</summary>

99 requests, 26,063 KiB decoded, up to 55 at once; network busy 4,092 ms, summed 22,109 ms; protocols {'HTTP/2.0': 99}.

| step | total | times |
|---|---|---|
| net.headers | 19,712 ms | 99 |
| js.turn | 9,572 ms | 550 |
| frame | 4,934 ms | 130 |
| js.script | 2,888 ms | 52 |
| net.body | 2,397 ms | 99 |
| style | 200 ms | 685 |
| layout | 113 ms | 739 |
| construct | 31 ms | 739 |
| text | 10 ms | 256 |
| parse | 9 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,866 ms | 6,608 ms | timer |
| js.turn | 1,711 ms | 2,664 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.script | 1,711 ms | 2,664 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.ezO2zNYZiOI.es5.O/am=AAAAAE |
| net.headers | 1,200 ms | 1 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 1,122 ms | 8,605 ms | timer |
| js.turn | 1,024 ms | 5,541 ms | timer |
| js.turn | 552 ms | 4,379 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.script | 552 ms | 4,379 ms | https://www.youtube.com/watch?v=Q340lUPsjqk#inline-45 |
| net.headers | 528 ms | 4,382 ms | https://www.google.com/js/th/iLfiYfjkdIQdGp_7TtfRuXwQcJWq2o3zpYxxhlDeC6w.js |
| net.body | 452 ms | 1,202 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| net.headers | 434 ms | 2,776 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.ezO2zNYZiOI.es5.O/am=AAAAAE |
| net.headers | 392 ms | 1,826 ms | https://fonts.gstatic.com/s/youtubemarquee/v6/4C_HLib5EqLYrvNwmhJbK1iC8opn4gO-3JCh7TiZ5vzGwQZZCv2-uMnnejha0sDU |
| net.headers | 384 ms | 1,835 ms | https://fonts.gstatic.com/s/youtubemarquee/v6/4C_HLib5EqLYrvNwmhJbK1iC8opn4gO-3JCh7TiZ5vzGwQZZCv2-uMnnejgP0sDU |
| net.headers | 384 ms | 9,399 ms | https://yt3.ggpht.com/ytc/AIdro_nA0XVTEnYo58T7KWekk1CWJjJV_a_AioqvyKCUbXR8mA=s88-c-k-c0x00ffffff-no-rj |
| net.headers | 383 ms | 1,836 ms | https://fonts.gstatic.com/s/youtubemarquee/v6/4C_HLib5EqLYrvNwmhJbK1iC8opn4gO-3JCh7TiZ5vzGwQZZCv2-uMnnejhB0sDU |

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | kyanite | with debug | False | True | 0.0 | True |
| youtube | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | without debug | None | None | n/a | True |

### Errors

| site | errors | distinct | in Chromium | in Firefox |
|---|---|---|---|---|
| w3schools-video | 9 | 2 | 171 | 168 |

<details><summary>w3schools-video</summary>

```
8 x [js error] %cHBDBRK%cN:N:N.N display: inline-block; color: #fff; background: #NEN; padding: Npx Npx; border-radius: Npx; display: inline-block; color: #N; background: #eee; padding: Npx Npx; border-radius: Npx; ERROR| HBDBRK | Invalid XPath
1 x [js error] [FastCMP] EU CMP bootstrap wait failed: CMP status is in an error state.
```
</details>

## linux

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | n/a | n/a | 67 ms | 65 ms | n/a | n/a | CRASH |
| github | n/a | n/a | 718 ms | 739 ms | n/a | n/a | CRASH |
| duckduckgo | n/a | n/a | 339 ms | 355 ms | n/a | n/a | CRASH |
| google | n/a | n/a | 1,289 ms | 1,305 ms | n/a | n/a | CRASH |
| stringmanolo | n/a | n/a | 3,266 ms | 3,310 ms | n/a | n/a | CRASH |
| kyanitechat | n/a | n/a | 192 ms | 169 ms | n/a | n/a | CRASH |
| w3schools-video | n/a | n/a | 44,171 ms | 44,976 ms | n/a | n/a | CRASH |
| youtube | n/a | n/a | 2,327 ms | 3,498 ms | n/a | n/a | CRASH |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| css-plain | n/a | 22 ms | 33 ms | n/a | n/a |
| css-box-shadow | n/a | 28 ms | 31 ms | n/a | n/a |
| css-border-radius | n/a | 22 ms | 33 ms | n/a | n/a |
| css-gradient | n/a | 23 ms | 33 ms | n/a | n/a |
| css-opacity | n/a | 26 ms | 33 ms | n/a | n/a |
| css-transform | n/a | 20 ms | 35 ms | n/a | n/a |
| css-filter-blur | n/a | 33 ms | 35 ms | n/a | n/a |
| css-text-shadow | n/a | 22 ms | 32 ms | n/a | n/a |
| css-position-sticky | n/a | 22 ms | 33 ms | n/a | n/a |
| layout-block | n/a | 25 ms | 28 ms | n/a | n/a |
| layout-inline-block | n/a | 26 ms | 35 ms | n/a | n/a |
| layout-flex | n/a | 20 ms | 38 ms | n/a | n/a |
| layout-grid | n/a | 26 ms | 32 ms | n/a | n/a |
| layout-table | n/a | 23 ms | 39 ms | n/a | n/a |
| css-selectors | n/a | 29 ms | 35 ms | n/a | n/a |
| js-loop | n/a | 68 ms | 34 ms | n/a | n/a |
| js-calls | n/a | 3 ms | 2 ms | n/a | n/a |
| js-array-sort | n/a | 19 ms | 8 ms | n/a | n/a |
| js-strings | n/a | 12 ms | 12 ms | n/a | n/a |
| js-regex | n/a | 9 ms | 12 ms | n/a | n/a |
| js-json | n/a | 15 ms | 14 ms | n/a | n/a |
| dom-create | n/a | 2 ms | 9 ms | n/a | n/a |
| dom-query | n/a | 7 ms | 11 ms | n/a | n/a |
| dom-style-reflow | n/a | 18 ms | 7 ms | n/a | n/a |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|

<details><summary>example: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>github: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>duckduckgo: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>google: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>stringmanolo: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>kyanitechat: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>w3schools-video: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>youtube: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | chromium | with debug | True | True | 20.9 | True |
| youtube | chromium | with debug | False | False | 0.0 | True |
| w3schools-video | firefox | with debug | True | True | 24.5 | True |
| youtube | firefox | with debug | False | False | 0.0 | True |
| youtube | kyanite | without debug | False | False | n/a | False |

### Errors

| site | errors | distinct | in Chromium | in Firefox |
|---|---|---|---|---|
| example | 7 | 7 | 0 | 0 |
| github | 7 | 7 | 0 | 0 |
| duckduckgo | 7 | 7 | 0 | 0 |
| google | 7 | 7 | 0 | 0 |
| stringmanolo | 7 | 7 | 0 | 3 |
| kyanitechat | 7 | 7 | 0 | 0 |
| w3schools-video | 7 | 7 | 171 | 168 |
| youtube | 7 | 7 | 14 | 12 |
| css-plain | 7 | 7 | 1 | 0 |
| css-box-shadow | 7 | 7 | 0 | 0 |
| css-border-radius | 7 | 7 | 0 | 0 |
| css-gradient | 7 | 7 | 0 | 0 |
| css-opacity | 7 | 7 | 0 | 0 |
| css-transform | 7 | 7 | 0 | 0 |
| css-filter-blur | 7 | 7 | 0 | 0 |
| css-text-shadow | 7 | 7 | 0 | 0 |
| css-position-sticky | 7 | 7 | 0 | 0 |
| layout-block | 7 | 7 | 0 | 0 |
| layout-inline-block | 7 | 7 | 0 | 0 |
| layout-flex | 7 | 7 | 0 | 0 |
| layout-grid | 7 | 7 | 0 | 0 |
| layout-table | 7 | 7 | 0 | 0 |
| css-selectors | 7 | 7 | 0 | 0 |
| js-loop | 7 | 7 | 0 | 0 |
| js-calls | 7 | 7 | 0 | 0 |
| js-array-sort | 7 | 7 | 0 | 0 |
| js-strings | 7 | 7 | 0 | 0 |
| js-regex | 7 | 7 | 0 | 0 |
| js-json | 7 | 7 | 0 | 0 |
| dom-create | 7 | 7 | 0 | 0 |
| dom-query | 7 | 7 | 0 | 0 |
| dom-style-reflow | 7 | 7 | 0 | 0 |

<details><summary>example</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>github</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>duckduckgo</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>google</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>stringmanolo</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>kyanitechat</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>w3schools-video</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>youtube</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-plain</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-box-shadow</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-border-radius</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-gradient</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-opacity</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-transform</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-filter-blur</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-text-shadow</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-position-sticky</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>layout-block</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>layout-inline-block</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>layout-flex</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>layout-grid</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>layout-table</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-selectors</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>js-loop</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>js-calls</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>js-array-sort</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>js-strings</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>js-regex</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>js-json</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>dom-create</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>dom-query</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>dom-style-reflow</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

## linux-arm64

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | n/a | n/a | 77 ms | 83 ms | n/a | n/a | CRASH |
| github | n/a | n/a | 1,060 ms | 1,006 ms | n/a | n/a | CRASH |
| duckduckgo | n/a | n/a | 469 ms | 497 ms | n/a | n/a | CRASH |
| google | n/a | n/a | 1,542 ms | 1,323 ms | n/a | n/a | CRASH |
| stringmanolo | n/a | n/a | 3,296 ms | 3,382 ms | n/a | n/a | CRASH |
| kyanitechat | n/a | n/a | 243 ms | 220 ms | n/a | n/a | CRASH |
| w3schools-video | n/a | n/a | 44,527 ms | 44,945 ms | n/a | n/a | CRASH |
| youtube | n/a | n/a | 2,831 ms | 4,576 ms | n/a | n/a | CRASH |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| css-plain | n/a | 25 ms | 43 ms | n/a | n/a |
| css-box-shadow | n/a | 29 ms | 44 ms | n/a | n/a |
| css-border-radius | n/a | 32 ms | 46 ms | n/a | n/a |
| css-gradient | n/a | 31 ms | 45 ms | n/a | n/a |
| css-opacity | n/a | 38 ms | 43 ms | n/a | n/a |
| css-transform | n/a | 30 ms | 50 ms | n/a | n/a |
| css-filter-blur | n/a | 29 ms | 51 ms | n/a | n/a |
| css-text-shadow | n/a | 32 ms | 47 ms | n/a | n/a |
| css-position-sticky | n/a | 50 ms | 44 ms | n/a | n/a |
| layout-block | n/a | 32 ms | 40 ms | n/a | n/a |
| layout-inline-block | n/a | 31 ms | 40 ms | n/a | n/a |
| layout-flex | n/a | 31 ms | 44 ms | n/a | n/a |
| layout-grid | n/a | 30 ms | 47 ms | n/a | n/a |
| layout-table | n/a | 30 ms | 45 ms | n/a | n/a |
| css-selectors | n/a | 35 ms | 49 ms | n/a | n/a |
| js-loop | n/a | 41 ms | 29 ms | n/a | n/a |
| js-calls | n/a | 2 ms | 1 ms | n/a | n/a |
| js-array-sort | n/a | 23 ms | 7 ms | n/a | n/a |
| js-strings | n/a | 14 ms | 12 ms | n/a | n/a |
| js-regex | n/a | 14 ms | 14 ms | n/a | n/a |
| js-json | n/a | 16 ms | 19 ms | n/a | n/a |
| dom-create | n/a | 5 ms | 8 ms | n/a | n/a |
| dom-query | n/a | 13 ms | 12 ms | n/a | n/a |
| dom-style-reflow | n/a | 32 ms | 15 ms | n/a | n/a |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|

<details><summary>example: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>github: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>duckduckgo: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>google: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>stringmanolo: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>kyanitechat: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>w3schools-video: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

<details><summary>youtube: n/a</summary>

0 requests, 0 KiB decoded, up to 0 at once; network busy 0 ms, summed 0 ms; protocols {}.

| step | total | times |
|---|---|---|

| slowest | took | started at | what |
|---|---|---|---|

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | chromium | with debug | True | True | 21.1 | True |
| youtube | chromium | with debug | False | False | 0.0 | True |
| w3schools-video | firefox | with debug | True | True | 20.2 | True |
| youtube | firefox | with debug | False | False | 0.0 | True |
| youtube | kyanite | without debug | False | False | n/a | False |

### Errors

| site | errors | distinct | in Chromium | in Firefox |
|---|---|---|---|---|
| example | 7 | 7 | 0 | 0 |
| github | 7 | 7 | 0 | 0 |
| duckduckgo | 7 | 7 | 0 | 0 |
| google | 7 | 7 | 0 | 0 |
| stringmanolo | 7 | 7 | 0 | 3 |
| kyanitechat | 7 | 7 | 0 | 0 |
| w3schools-video | 7 | 7 | 141 | 252 |
| youtube | 7 | 7 | 8 | 0 |
| css-plain | 7 | 7 | 0 | 0 |
| css-box-shadow | 7 | 7 | 0 | 0 |
| css-border-radius | 7 | 7 | 0 | 0 |
| css-gradient | 7 | 7 | 0 | 0 |
| css-opacity | 7 | 7 | 0 | 0 |
| css-transform | 7 | 7 | 0 | 0 |
| css-filter-blur | 7 | 7 | 0 | 0 |
| css-text-shadow | 7 | 7 | 0 | 0 |
| css-position-sticky | 7 | 7 | 0 | 0 |
| layout-block | 7 | 7 | 0 | 0 |
| layout-inline-block | 7 | 7 | 0 | 0 |
| layout-flex | 7 | 7 | 0 | 0 |
| layout-grid | 7 | 7 | 0 | 0 |
| layout-table | 7 | 7 | 0 | 0 |
| css-selectors | 7 | 7 | 0 | 0 |
| js-loop | 7 | 7 | 0 | 0 |
| js-calls | 7 | 7 | 0 | 0 |
| js-array-sort | 7 | 7 | 0 | 0 |
| js-strings | 7 | 7 | 0 | 0 |
| js-regex | 7 | 7 | 0 | 0 |
| js-json | 7 | 7 | 0 | 0 |
| dom-create | 7 | 7 | 0 | 0 |
| dom-query | 7 | 7 | 0 | 0 |
| dom-style-reflow | 7 | 7 | 0 | 0 |

<details><summary>example</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>github</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>duckduckgo</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>google</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>stringmanolo</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>kyanitechat</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>w3schools-video</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>youtube</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-plain</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-box-shadow</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-border-radius</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-gradient</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-opacity</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-transform</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-filter-blur</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-text-shadow</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-position-sticky</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>layout-block</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>layout-inline-block</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>layout-flex</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>layout-grid</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>layout-table</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>css-selectors</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>js-loop</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>js-calls</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>js-array-sort</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>js-strings</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>js-regex</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>js-json</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>dom-create</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>dom-query</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

<details><summary>dom-style-reflow</summary>

```
1 x PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
1 x Library libxkbcommon-xN.so could not be loaded.
1 x N: std::panicking::panic_with_hook
1 x N: std::panicking::panic_handler::{closure#N}
1 x N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
1 x N: core::panicking::panic_fmt
1 x kyanite-browser stopped: exit code N
```
</details>

## windows

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 96 ms | 118 ms | 67 ms | 65 ms | 76% slower than Chromium | 82% slower than Firefox | ok |
| github | 127 ms | 3,824 ms | 718 ms | 739 ms | 433% slower than Chromium | 418% slower than Firefox | ok |
| duckduckgo | 125 ms | 944 ms | 339 ms | 355 ms | 178% slower than Chromium | 166% slower than Firefox | ok |
| google | 315 ms | 347 ms | 1,289 ms | 1,305 ms | 272% faster than Chromium | 276% faster than Firefox | ok |
| stringmanolo | 118 ms | 3,331 ms | 3,266 ms | 3,310 ms | 2% slower than Chromium | 1% slower than Firefox | ok |
| kyanitechat | 115 ms | 564 ms | 192 ms | 169 ms | 195% slower than Chromium | 233% slower than Firefox | ok |
| w3schools-video | 212 ms | 3,193 ms | 44,171 ms | 44,976 ms | 1283% faster than Chromium | 1309% faster than Firefox | ok |
| youtube | 729 ms | 12,043 ms | 2,327 ms | 3,498 ms | 418% slower than Chromium | 244% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| dom-create | 8,096 ms | 2 ms | 9 ms | 323740% slower than Chromium | 89856% slower than Firefox |
| dom-query | 375 ms | 7 ms | 11 ms | 4968% slower than Chromium | 3309% slower than Firefox |
| js-regex | 146 ms | 9 ms | 12 ms | 1487% slower than Chromium | 1117% slower than Firefox |
| js-json | 124 ms | 15 ms | 14 ms | 716% slower than Chromium | 786% slower than Firefox |
| js-loop | 535 ms | 68 ms | 34 ms | 682% slower than Chromium | 1474% slower than Firefox |
| js-array-sort | 136 ms | 19 ms | 8 ms | 620% slower than Chromium | 1600% slower than Firefox |
| js-calls | 13 ms | 3 ms | 2 ms | 348% slower than Chromium | 550% slower than Firefox |
| layout-table | 100 ms | 23 ms | 39 ms | 341% slower than Chromium | 158% slower than Firefox |
| js-strings | 48 ms | 12 ms | 12 ms | 300% slower than Chromium | 300% slower than Firefox |
| layout-grid | 102 ms | 26 ms | 32 ms | 298% slower than Chromium | 216% slower than Firefox |
| layout-flex | 56 ms | 20 ms | 38 ms | 178% slower than Chromium | 51% slower than Firefox |
| dom-style-reflow | 47 ms | 18 ms | 7 ms | 169% slower than Chromium | 571% slower than Firefox |
| css-selectors | 71 ms | 29 ms | 35 ms | 150% slower than Chromium | 103% slower than Firefox |
| layout-inline-block | 61 ms | 26 ms | 35 ms | 137% slower than Chromium | 73% slower than Firefox |
| css-transform | 46 ms | 20 ms | 35 ms | 133% slower than Chromium | 34% slower than Firefox |
| css-position-sticky | 50 ms | 22 ms | 33 ms | 126% slower than Chromium | 54% slower than Firefox |
| css-box-shadow | 62 ms | 28 ms | 31 ms | 121% slower than Chromium | 98% slower than Firefox |
| css-plain | 47 ms | 22 ms | 33 ms | 118% slower than Chromium | 43% slower than Firefox |
| css-border-radius | 48 ms | 22 ms | 33 ms | 118% slower than Chromium | 46% slower than Firefox |
| css-text-shadow | 47 ms | 22 ms | 32 ms | 115% slower than Chromium | 50% slower than Firefox |
| css-gradient | 47 ms | 23 ms | 33 ms | 103% slower than Chromium | 41% slower than Firefox |
| layout-block | 47 ms | 25 ms | 28 ms | 90% slower than Chromium | 68% slower than Firefox |
| css-opacity | 47 ms | 26 ms | 33 ms | 83% slower than Chromium | 43% slower than Firefox |
| css-filter-blur | 46 ms | 33 ms | 35 ms | 39% slower than Chromium | 30% slower than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| js.turn | 31,581 ms |
| net.headers | 21,503 ms |
| js.script | 15,000 ms |
| frame | 10,389 ms |
| net.body | 2,182 ms |
| layout | 655 ms |
| style | 553 ms |
| text | 407 ms |
| construct | 194 ms |
| parse | 129 ms |
| media.decode.video | 5 ms |
| media.decode.audio | 1 ms |

<details><summary>example: 118 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 91 ms, summed 91 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 91 ms | 2 |
| frame | 23 ms | 5 |
| text | 5 ms | 7 |
| construct | 3 ms | 10 |
| style | 2 ms | 11 |
| js.turn | 1 ms | 8 |
| layout | 1 ms | 11 |
| parse | 0 ms | 1 |
| js.script | 0 ms | 1 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 81 ms | 1 ms | https://example.com/ |
| net.headers | 10 ms | 83 ms | https://example.com/s.js |
| frame | 9 ms | 118 ms |  |
| frame | 6 ms | 90 ms |  |
| frame | 3 ms | 127 ms |  |
| frame | 3 ms | 131 ms |  |
| construct | 2 ms | 2 ms |  |
| text | 2 ms | 119 ms |  |
| text | 2 ms | 5 ms |  |
| frame | 1 ms | 12 ms |  |
| text | 1 ms | 90 ms |  |
| style | 1 ms | -3 ms |  |
| style | 0 ms | 2 ms |  |
| parse | 0 ms | 82 ms | https://example.com/ |
| js.turn | 0 ms | 117 ms | https://example.com/ |

</details>

<details><summary>github: 3,824 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 824 ms, summed 3,350 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| js.turn | 3,365 ms | 150 |
| net.headers | 3,011 ms | 108 |
| js.script | 1,108 ms | 6 |
| frame | 391 ms | 55 |
| net.body | 340 ms | 108 |
| style | 57 ms | 99 |
| layout | 28 ms | 99 |
| text | 17 ms | 58 |
| parse | 16 ms | 1 |
| construct | 12 ms | 99 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,054 ms | 2,134 ms | timer |
| js.turn | 666 ms | 1,429 ms | timer |
| js.turn | 598 ms | 744 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 598 ms | 744 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 440 ms | 235 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 440 ms | 235 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 182 ms | 3,221 ms | timer |
| net.headers | 125 ms | 108 ms | https://avatars.githubusercontent.com/u/56775178?s=60&v=4 |
| net.headers | 90 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| net.headers | 83 ms | 102 ms | https://github.githubassets.com/assets/38963.3fa46f47cc7b4aee.module.css |
| js.turn | 81 ms | 3,812 ms | timer |
| net.headers | 78 ms | 105 ms | https://github.githubassets.com/assets/changelog-dark-8aa733db00350e61.webp |
| net.headers | 78 ms | 100 ms | https://github.githubassets.com/assets/tailwind-d68648b235857863.css |
| net.headers | 78 ms | 107 ms | https://github.githubassets.com/assets/81758.7390f6bcb74958e3.module.css |
| net.headers | 75 ms | 101 ms | https://github.githubassets.com/assets/dark-501a487bcb1eb636.css |

</details>

<details><summary>duckduckgo: 944 ms</summary>

73 requests, 3,473 KiB decoded, up to 27 at once; network busy 217 ms, summed 991 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| frame | 4,309 ms | 463 |
| js.turn | 1,286 ms | 1013 |
| net.headers | 752 ms | 73 |
| net.body | 239 ms | 73 |
| style | 143 ms | 930 |
| js.script | 142 ms | 35 |
| layout | 120 ms | 930 |
| construct | 31 ms | 930 |
| text | 14 ms | 321 |
| parse | 9 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 384 ms | 519 ms | timer |
| js.turn | 153 ms | 1,460 ms | timer |
| js.turn | 145 ms | 323 ms | timer |
| net.headers | 78 ms | 0 ms | https://duckduckgo.com/ |
| frame | 45 ms | 912 ms |  |
| js.turn | 34 ms | 189 ms | https://duckduckgo.com/ |
| js.script | 34 ms | 189 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| js.turn | 28 ms | 470 ms | response |
| net.body | 20 ms | 111 ms | https://duckduckgo.com/static-assets/font/DuckSansDisplay-Regular.woff2 |
| net.body | 20 ms | 111 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| js.turn | 20 ms | 1,197 ms | timer |
| net.headers | 19 ms | 755 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/media/the-verge-light.2guixshqzw1gq.svg |
| frame | 19 ms | 106 ms |  |
| net.headers | 19 ms | 754 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/media/feature-cookie-popups-light.3aoq7npnw56c0. |
| net.headers | 19 ms | 755 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/media/avatar-theverge.2cno0jctjy1xr.png |

</details>

<details><summary>google: 347 ms</summary>

7 requests, 781 KiB decoded, up to 2 at once; network busy 261 ms, summed 326 ms; protocols {'HTTP/2.0': 7}.

| step | total | times |
|---|---|---|
| net.headers | 271 ms | 7 |
| js.turn | 230 ms | 28 |
| js.script | 138 ms | 10 |
| net.body | 56 ms | 7 |
| frame | 23 ms | 5 |
| style | 4 ms | 15 |
| construct | 3 ms | 15 |
| parse | 3 ms | 1 |
| text | 2 ms | 9 |
| layout | 1 ms | 15 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 130 ms | 170 ms | https://www.google.com/ |
| js.script | 130 ms | 170 ms | https://www.google.com/#inline-7 |
| net.headers | 127 ms | 0 ms | https://www.google.com/ |
| js.turn | 90 ms | 315 ms | timer |
| net.headers | 56 ms | 172 ms | https://www.gstatic.com/og/_/js/k=og.qtm.en_US.UTZ9UvtG7Dk.es5.O/rt=j/m=qabr,q_dnp,qcwid,qapid,qald,qads/exm=q |
| net.headers | 50 ms | 172 ms | https://www.gstatic.com/og/_/ss/k=og.qtm.rdydnOekVZs.L.X.O/m=qcwid,d_b_gm3,d_wi_gm3,d_lo_gm3/excm=qaaw,qadd,qa |
| net.body | 22 ms | 325 ms | https://www.google.com/xjs/_/js/k=xjs.hp.en.F37WEs4CnIk.es5.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.body | 19 ms | 228 ms | https://www.gstatic.com/og/_/js/k=og.qtm.en_US.UTZ9UvtG7Dk.es5.O/rt=j/m=qabr,q_dnp,qcwid,qapid,qald,qads/exm=q |
| frame | 13 ms | 302 ms |  |
| net.headers | 10 ms | 315 ms | https://www.google.com/xjs/_/js/k=xjs.hp.en.F37WEs4CnIk.es5.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.headers | 9 ms | 288 ms | https://www.google.com/images/nav_logo229.png |
| net.headers | 9 ms | 136 ms | https://www.google.com/images/branding/google_wordmark/v1/1x/googlelogo_color_white_background_272x92dp.png |
| net.headers | 8 ms | 136 ms | https://www.google.com/xjs/_/ss/k=xjs.hp.qqqDpKigSi0.L.X.O/am=IAAAAAAAAAAAAgAAAAAAIAAAAAAAAAAAgAAAAAAAAAAAAAAA |
| net.body | 7 ms | 127 ms | https://www.google.com/ |
| js.turn | 6 ms | 162 ms | https://www.google.com/ |

</details>

<details><summary>stringmanolo: 3,331 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 262 ms, summed 321 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| js.turn | 295 ms | 46 |
| net.headers | 267 ms | 6 |
| frame | 65 ms | 16 |
| js.script | 54 ms | 2 |
| net.body | 54 ms | 6 |
| construct | 4 ms | 28 |
| text | 4 ms | 18 |
| style | 2 ms | 31 |
| layout | 2 ms | 31 |
| parse | 1 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 178 ms | 3,233 ms | timer |
| net.headers | 107 ms | 0 ms | https://stringmanolo.qzz.io/ |
| js.script | 54 ms | 178 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.turn | 54 ms | 178 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 52 ms | 3,234 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.body | 45 ms | 3,286 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 39 ms | 109 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.turn | 35 ms | 3,417 ms | timer |
| net.headers | 33 ms | 132 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| net.headers | 24 ms | 108 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| js.turn | 17 ms | 236 ms | timer |
| frame | 12 ms | 252 ms |  |
| net.headers | 12 ms | 132 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.body | 8 ms | 148 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| frame | 6 ms | 274 ms |  |

</details>

<details><summary>kyanitechat: 564 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 356 ms, summed 374 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.script | 415 ms | 4 |
| js.turn | 408 ms | 431 |
| net.headers | 339 ms | 18 |
| net.body | 36 ms | 18 |
| frame | 23 ms | 5 |
| text | 4 ms | 10 |
| construct | 4 ms | 11 |
| style | 4 ms | 11 |
| parse | 3 ms | 1 |
| layout | 2 ms | 11 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 413 ms | 150 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 323 ms | 150 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 106 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 89 ms | 472 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 20 ms | 273 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 10 ms | 458 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.body | 10 ms | 307 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| net.headers | 9 ms | 110 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 9 ms | 191 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| net.headers | 9 ms | 299 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| net.headers | 9 ms | 107 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |
| net.headers | 9 ms | 228 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |
| net.headers | 8 ms | 156 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |
| net.headers | 8 ms | 214 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.body | 8 ms | 468 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |

</details>

<details><summary>w3schools-video: 3,193 ms</summary>

70 requests, 6,687 KiB decoded, up to 43 at once; network busy 1,196 ms, summed 9,060 ms; protocols {'HTTP/2.0': 70}.

| step | total | times |
|---|---|---|
| net.headers | 8,564 ms | 70 |
| js.turn | 3,330 ms | 1765 |
| frame | 3,209 ms | 1133 |
| js.script | 1,267 ms | 23 |
| net.body | 496 ms | 70 |
| layout | 122 ms | 2264 |
| style | 110 ms | 2264 |
| construct | 27 ms | 2264 |
| text | 20 ms | 333 |
| parse | 12 ms | 1 |
| media.decode.video | 5 ms | 2 |
| media.decode.audio | 1 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 663 ms | 622 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 663 ms | 622 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| js.turn | 444 ms | 1,652 ms | __loaded |
| js.turn | 423 ms | 2,773 ms | response |
| net.headers | 374 ms | 861 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 249 ms | 148 ms | https://www.w3schools.com/lib/topnav/images/colorpicker2000.png |
| net.headers | 237 ms | 148 ms | https://www.w3schools.com/lib/topnav/images/lynxlogo.svg |
| js.turn | 234 ms | 385 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 234 ms | 385 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| net.headers | 233 ms | 152 ms | https://www.w3schools.com/adventure/img/map/oakTree.webp |
| net.headers | 201 ms | 147 ms | https://www.w3schools.com/lib/topnav/adventure-app/images/screen-map.png |
| net.headers | 196 ms | 152 ms | https://www.w3schools.com/adventure/img/map/chest.webp |
| net.headers | 196 ms | 152 ms | https://www.w3schools.com/adventure/img/map/leaf.png |
| net.headers | 194 ms | 156 ms | https://www.w3schools.com/lib/my-learning/main.v1.0.109.js |
| net.headers | 193 ms | 194 ms | https://www.w3schools.com/lib/fonts/SourceSansPro-Regular.woff2 |

</details>

<details><summary>youtube: 12,043 ms</summary>

99 requests, 25,128 KiB decoded, up to 54 at once; network busy 1,482 ms, summed 9,063 ms; protocols {'HTTP/2.0': 99}.

| step | total | times |
|---|---|---|
| js.turn | 13,042 ms | 934 |
| net.headers | 8,112 ms | 99 |
| js.script | 2,331 ms | 52 |
| frame | 1,428 ms | 207 |
| net.body | 951 ms | 99 |
| style | 148 ms | 584 |
| layout | 109 ms | 590 |
| construct | 31 ms | 590 |
| text | 14 ms | 295 |
| parse | 4 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 2,725 ms | 5,318 ms | timer |
| js.turn | 1,577 ms | 1,591 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.script | 1,577 ms | 1,591 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.ezO2zNYZiOI.es5.O/am=AAAAAA |
| js.turn | 1,351 ms | 8,141 ms | timer |
| js.turn | 1,312 ms | 3,983 ms | timer |
| js.turn | 581 ms | 12,643 ms | response |
| net.body | 527 ms | 190 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 461 ms | 9,727 ms | response |
| js.turn | 410 ms | 1,040 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.script | 410 ms | 1,040 ms | https://www.youtube.com/s/player/e03ac44d/player_ias_tcl.vflset/en_US/base.js |
| js.turn | 332 ms | 3,389 ms | timer |
| js.turn | 210 ms | 9,515 ms | timer |
| net.headers | 202 ms | 724 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.ezO2zNYZiOI.es5.O/am=AAAAAA |
| js.turn | 192 ms | 10,868 ms | timer |
| net.headers | 190 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | kyanite | with debug | False | True | 0.0 | True |
| youtube | kyanite | with debug | False | False | 0.0 | True |
| youtube | kyanite | without debug | None | None | n/a | True |

### Errors

| site | errors | distinct | in Chromium | in Firefox |
|---|---|---|---|---|
| w3schools-video | 10 | 3 | 171 | 168 |

<details><summary>w3schools-video</summary>

```
8 x [js error] %cHBDBRK%cN:N:N.N display: inline-block; color: #fff; background: #NEN; padding: Npx Npx; border-radius: Npx; display: inline-block; color: #N; background: #eee; padding: Npx Npx; border-radius: Npx; ERROR| HBDBRK | Invalid XPath
1 x [js error] [FastCMP] EU CMP bootstrap wait failed: CMP status is in an error state.
1 x media: no sound, no sound device (waveOut error N)
```
</details>

## Compression speed (codecs-linux-arm64)

The same decoder libraries the browser uses, on 4 MiB of HTML-like text. Requests are not compressed by any browser tested.

```
gzip compress          55.4 ms      68 MB/s  result 427112 bytes
gzip decompress         7.1 ms     532 MB/s  result 3776065 bytes
brotli compress        67.9 ms      56 MB/s  result 277731 bytes
brotli decompress       3.3 ms    1158 MB/s  result 3776065 bytes
```

## Compression speed (codecs-linux)

The same decoder libraries the browser uses, on 4 MiB of HTML-like text. Requests are not compressed by any browser tested.

```
gzip compress          53.8 ms      70 MB/s  result 427112 bytes
gzip decompress         3.8 ms    1000 MB/s  result 3776065 bytes
brotli compress        46.9 ms      81 MB/s  result 277731 bytes
brotli decompress       2.7 ms    1406 MB/s  result 3776065 bytes
```

