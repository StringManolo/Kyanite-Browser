# Kyanite Browser: performance and errors

A load is complete at the last network or script activity before 4 s of quiet. Times are the median of the runs. Public sites change and CI machines vary, so compare trends and large gaps, not small differences.

Chromium and Firefox run on the Linux runner of the same architecture; for Windows and Android they are a reference from another machine, not a like for like comparison.
## Since the previous report

8 new errors, 450 gone.

| platform | site | before | now | change over 10% |
|---|---|---|---|---|
| android | example | 399 ms | 838 ms | +110% |
| android | github | 4,472 ms | 5,257 ms | +18% |
| android | duckduckgo | 1,270 ms | 1,914 ms | +51% |
| android | google | 1,340 ms | 856 ms | -36% |
| android | kyanitechat | 1,704 ms | 2,869 ms | +68% |
| android | w3schools-video | 4,830 ms | 5,655 ms | +17% |
| android | youtube | 11,620 ms | 5,671 ms | -51% |
| android | css-plain | 265 ms | 292 ms | +10% |
| android | css-box-shadow | 217 ms | 351 ms | +62% |
| android | css-border-radius | 184 ms | 316 ms | +72% |
| android | css-gradient | 181 ms | 315 ms | +74% |
| android | css-opacity | 173 ms | 279 ms | +61% |
| android | css-transform | 186 ms | 279 ms | +50% |
| android | css-filter-blur | 207 ms | 332 ms | +60% |
| android | css-text-shadow | 188 ms | 308 ms | +64% |
| android | css-position-sticky | 190 ms | 334 ms | +76% |
| android | layout-block | 206 ms | 314 ms | +53% |
| android | layout-inline-block | 198 ms | 310 ms | +57% |
| android | layout-flex | 196 ms | 328 ms | +68% |
| android | layout-grid | 218 ms | 332 ms | +52% |
| android | layout-table | 192 ms | 350 ms | +83% |
| android | css-selectors | 190 ms | 316 ms | +66% |
| android | js-loop | 390 ms | 539 ms | +38% |
| android | js-calls | 195 ms | 285 ms | +46% |
| android | js-array-sort | 216 ms | 359 ms | +66% |
| android | js-strings | 211 ms | 303 ms | +44% |
| android | js-regex | 226 ms | 366 ms | +62% |
| android | js-json | 251 ms | 393 ms | +56% |
| android | dom-create | 7,555 ms | 903 ms | -88% |
| android | dom-query | 560 ms | 451 ms | -20% |
| android | dom-style-reflow | 221 ms | 376 ms | +71% |
| windows | example | 118 ms | 181 ms | +54% |
| windows | google | 347 ms | 1,443 ms | +316% |
| windows | kyanitechat | 564 ms | 486 ms | -14% |
| windows | w3schools-video | 3,193 ms | 5,802 ms | +82% |
| windows | youtube | 12,043 ms | 10,308 ms | -14% |
| windows | css-border-radius | 48 ms | 83 ms | +73% |
| windows | css-opacity | 47 ms | 176 ms | +273% |
| windows | css-transform | 46 ms | 81 ms | +74% |
| windows | css-text-shadow | 47 ms | 52 ms | +11% |
| windows | layout-inline-block | 61 ms | 51 ms | -17% |
| windows | layout-grid | 102 ms | 64 ms | -36% |
| windows | layout-table | 100 ms | 71 ms | -28% |
| windows | dom-create | 8,232 ms | 594 ms | -93% |
| windows | dom-query | 442 ms | 234 ms | -47% |

### New errors

```
linux-arm64/kyanite google: [js error] TypeError: cannot read property 'getBoundingClientRect' of null
linux-arm64/kyanite google: [js error] TypeError: cannot read property 'insertRule' of undefined
linux-arm64/kyanite w3schools-video: [js error] [FastCMP] EU CMP bootstrap wait failed: CMP status is in an error state.
linux/kyanite google: [js error] TypeError: cannot read property 'getBoundingClientRect' of null
linux/kyanite google: [js error] TypeError: cannot read property 'insertRule' of undefined
linux/kyanite w3schools-video: [js error] [FastCMP] EU CMP bootstrap wait failed: CMP status is in an error state.
windows/kyanite google: [js error] TypeError: cannot read property 'getBoundingClientRect' of null
windows/kyanite google: [js error] TypeError: cannot read property 'insertRule' of undefined
```

### Gone

```
android/kyanite w3schools-video: [js error] %cHBDBRK%cN:N:N.N display: inline-block; color: #fff; background: #NEN; padding: Npx Npx; border-radius: Npx; display: inline-block; color: #N; background: #eee; padding: Npx Npx; border-radius: Npx; ERROR| HBDBRK | Invalid XPath
linux-arm64/kyanite css-border-radius: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite css-border-radius: N: core::panicking::panic_fmt
linux-arm64/kyanite css-border-radius: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite css-border-radius: N: std::panicking::panic_with_hook
linux-arm64/kyanite css-border-radius: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite css-border-radius: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite css-border-radius: kyanite-browser stopped: exit code N
linux-arm64/kyanite css-box-shadow: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite css-box-shadow: N: core::panicking::panic_fmt
linux-arm64/kyanite css-box-shadow: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite css-box-shadow: N: std::panicking::panic_with_hook
linux-arm64/kyanite css-box-shadow: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite css-box-shadow: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite css-box-shadow: kyanite-browser stopped: exit code N
linux-arm64/kyanite css-filter-blur: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite css-filter-blur: N: core::panicking::panic_fmt
linux-arm64/kyanite css-filter-blur: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite css-filter-blur: N: std::panicking::panic_with_hook
linux-arm64/kyanite css-filter-blur: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite css-filter-blur: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite css-filter-blur: kyanite-browser stopped: exit code N
linux-arm64/kyanite css-gradient: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite css-gradient: N: core::panicking::panic_fmt
linux-arm64/kyanite css-gradient: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite css-gradient: N: std::panicking::panic_with_hook
linux-arm64/kyanite css-gradient: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite css-gradient: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite css-gradient: kyanite-browser stopped: exit code N
linux-arm64/kyanite css-opacity: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite css-opacity: N: core::panicking::panic_fmt
linux-arm64/kyanite css-opacity: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite css-opacity: N: std::panicking::panic_with_hook
linux-arm64/kyanite css-opacity: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite css-opacity: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite css-opacity: kyanite-browser stopped: exit code N
linux-arm64/kyanite css-plain: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite css-plain: N: core::panicking::panic_fmt
linux-arm64/kyanite css-plain: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite css-plain: N: std::panicking::panic_with_hook
linux-arm64/kyanite css-plain: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite css-plain: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite css-plain: kyanite-browser stopped: exit code N
linux-arm64/kyanite css-position-sticky: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite css-position-sticky: N: core::panicking::panic_fmt
linux-arm64/kyanite css-position-sticky: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite css-position-sticky: N: std::panicking::panic_with_hook
linux-arm64/kyanite css-position-sticky: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite css-position-sticky: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite css-position-sticky: kyanite-browser stopped: exit code N
linux-arm64/kyanite css-selectors: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite css-selectors: N: core::panicking::panic_fmt
linux-arm64/kyanite css-selectors: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite css-selectors: N: std::panicking::panic_with_hook
linux-arm64/kyanite css-selectors: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite css-selectors: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite css-selectors: kyanite-browser stopped: exit code N
linux-arm64/kyanite css-text-shadow: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite css-text-shadow: N: core::panicking::panic_fmt
linux-arm64/kyanite css-text-shadow: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite css-text-shadow: N: std::panicking::panic_with_hook
linux-arm64/kyanite css-text-shadow: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite css-text-shadow: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite css-text-shadow: kyanite-browser stopped: exit code N
linux-arm64/kyanite css-transform: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite css-transform: N: core::panicking::panic_fmt
linux-arm64/kyanite css-transform: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite css-transform: N: std::panicking::panic_with_hook
linux-arm64/kyanite css-transform: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite css-transform: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite css-transform: kyanite-browser stopped: exit code N
linux-arm64/kyanite dom-create: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite dom-create: N: core::panicking::panic_fmt
linux-arm64/kyanite dom-create: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite dom-create: N: std::panicking::panic_with_hook
linux-arm64/kyanite dom-create: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite dom-create: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite dom-create: kyanite-browser stopped: exit code N
linux-arm64/kyanite dom-query: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite dom-query: N: core::panicking::panic_fmt
linux-arm64/kyanite dom-query: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite dom-query: N: std::panicking::panic_with_hook
linux-arm64/kyanite dom-query: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite dom-query: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite dom-query: kyanite-browser stopped: exit code N
linux-arm64/kyanite dom-style-reflow: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite dom-style-reflow: N: core::panicking::panic_fmt
linux-arm64/kyanite dom-style-reflow: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite dom-style-reflow: N: std::panicking::panic_with_hook
linux-arm64/kyanite dom-style-reflow: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite dom-style-reflow: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite dom-style-reflow: kyanite-browser stopped: exit code N
linux-arm64/kyanite duckduckgo: Library libxkbcommon-xN.so could not be loaded.
linux-arm64/kyanite duckduckgo: N: core::panicking::panic_fmt
linux-arm64/kyanite duckduckgo: N: std::panicking::panic_handler::{closure#N}
linux-arm64/kyanite duckduckgo: N: std::panicking::panic_with_hook
linux-arm64/kyanite duckduckgo: N: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#N}, !>
linux-arm64/kyanite duckduckgo: PANIC panicked at /usr/local/cargo/registry/src/index.crates.io-NcfNcNbNbNf/xkbcommon-dl-N.N.N/src/xN.rs:N:N:
linux-arm64/kyanite duckduckgo: kyanite-browser stopped: exit code N
linux-arm64/kyanite example: Library libxkbcommon-xN.so could not be loaded.
```


## android

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 788 ms | 838 ms | 83 ms | 86 ms | 905% slower than Chromium | 879% slower than Firefox | ok |
| github | 1,011 ms | 5,257 ms | 1,070 ms | 1,160 ms | 391% slower than Chromium | 353% slower than Firefox | ok |
| duckduckgo | 727 ms | 1,914 ms | 522 ms | 617 ms | 267% slower than Chromium | 210% slower than Firefox | ok |
| google | 710 ms | 856 ms | 1,360 ms | 1,449 ms | 59% faster than Chromium | 69% faster than Firefox | ok |
| stringmanolo | 783 ms | 4,550 ms | 3,391 ms | 3,538 ms | 34% slower than Chromium | 29% slower than Firefox | ok |
| kyanitechat | 741 ms | 2,869 ms | 696 ms | 569 ms | 312% slower than Chromium | 404% slower than Firefox | ok |
| w3schools-video | 754 ms | 5,655 ms | 43,150 ms | 44,644 ms | not comparable | not comparable | ok |
| youtube | 1,657 ms | 5,671 ms | 2,790 ms | 5,206 ms | 103% slower than Chromium | 9% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| dom-create | 552 ms | 7 ms | 8 ms | 7900% slower than Chromium | 6800% slower than Firefox |
| css-box-shadow | 351 ms | 31 ms | 62 ms | 1022% slower than Chromium | 471% slower than Firefox |
| layout-table | 350 ms | 33 ms | 58 ms | 965% slower than Chromium | 508% slower than Firefox |
| css-position-sticky | 334 ms | 34 ms | 55 ms | 895% slower than Chromium | 508% slower than Firefox |
| layout-inline-block | 310 ms | 31 ms | 50 ms | 892% slower than Chromium | 522% slower than Firefox |
| layout-grid | 332 ms | 35 ms | 55 ms | 858% slower than Chromium | 503% slower than Firefox |
| css-text-shadow | 308 ms | 32 ms | 53 ms | 855% slower than Chromium | 481% slower than Firefox |
| css-border-radius | 316 ms | 34 ms | 51 ms | 844% slower than Chromium | 524% slower than Firefox |
| css-gradient | 315 ms | 34 ms | 53 ms | 836% slower than Chromium | 497% slower than Firefox |
| layout-flex | 328 ms | 37 ms | 50 ms | 795% slower than Chromium | 553% slower than Firefox |
| css-filter-blur | 332 ms | 38 ms | 59 ms | 768% slower than Chromium | 462% slower than Firefox |
| layout-block | 314 ms | 36 ms | 56 ms | 767% slower than Chromium | 466% slower than Firefox |
| css-transform | 279 ms | 33 ms | 59 ms | 746% slower than Chromium | 375% slower than Firefox |
| css-opacity | 279 ms | 36 ms | 61 ms | 687% slower than Chromium | 357% slower than Firefox |
| css-plain | 292 ms | 39 ms | 66 ms | 648% slower than Chromium | 341% slower than Firefox |
| dom-query | 140 ms | 19 ms | 15 ms | 637% slower than Chromium | 833% slower than Firefox |
| css-selectors | 316 ms | 45 ms | 58 ms | 596% slower than Chromium | 449% slower than Firefox |
| js-regex | 94 ms | 15 ms | 16 ms | 523% slower than Chromium | 488% slower than Firefox |
| js-json | 79 ms | 21 ms | 25 ms | 274% slower than Chromium | 216% slower than Firefox |
| js-loop | 235 ms | 95 ms | 41 ms | 147% slower than Chromium | 473% slower than Firefox |
| js-array-sort | 66 ms | 34 ms | 10 ms | 91% slower than Chromium | 560% slower than Firefox |
| dom-style-reflow | 45 ms | 28 ms | 14 ms | 64% slower than Chromium | 221% slower than Firefox |
| js-calls | 6 ms | 4 ms | 2 ms | 43% slower than Chromium | 200% slower than Firefox |
| js-strings | 28 ms | 21 ms | 16 ms | 35% slower than Chromium | 75% slower than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| net.headers | 57,510 ms |
| frame | 28,642 ms |
| js.turn | 20,153 ms |
| js.script | 8,603 ms |
| net.body | 6,544 ms |
| style | 651 ms |
| layout | 568 ms |
| text | 473 ms |
| parse | 437 ms |
| construct | 100 ms |
| media.decode.video | 20 ms |
| media.decode.audio | 1 ms |

<details><summary>example: 838 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 641 ms, summed 641 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| frame | 728 ms | 6 |
| net.headers | 640 ms | 2 |
| parse | 22 ms | 1 |
| text | 12 ms | 10 |
| layout | 7 ms | 12 |
| style | 2 ms | 12 |
| js.turn | 1 ms | 7 |
| construct | 1 ms | 12 |
| js.script | 0 ms | 1 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 630 ms | 0 ms | https://example.com/ |
| frame | 247 ms | 470 ms |  |
| frame | 169 ms | 949 ms |  |
| frame | 111 ms | 838 ms |  |
| frame | 92 ms | 377 ms |  |
| frame | 62 ms | 1,118 ms |  |
| frame | 48 ms | 741 ms |  |
| parse | 22 ms | 716 ms | https://example.com/ |
| text | 11 ms | 839 ms |  |
| net.headers | 10 ms | 739 ms | https://example.com/s.js |
| layout | 7 ms | 1 ms |  |
| style | 1 ms | -1 ms |  |
| text | 0 ms | 742 ms |  |
| js.script | 0 ms | 837 ms | https://example.com/s.js |
| style | 0 ms | 0 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 8 | 0 ms |
| __root | 32 | 0 ms |
| __query | 10 | 0 ms |
| __insert | 9 | 0 ms |
| __tag | 36 | 0 ms |
| __children | 5 | 0 ms |
| __kind | 15 | 0 ms |
| __create | 2 | 0 ms |
| __document | 1 | 0 ms |
| __setAttr | 1 | 0 ms |
| __connected | 9 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 5,257 ms</summary>

108 requests, 7,777 KiB decoded, up to 35 at once; network busy 1,785 ms, summed 11,418 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| net.headers | 10,712 ms | 108 |
| js.turn | 2,505 ms | 150 |
| frame | 2,414 ms | 48 |
| js.script | 873 ms | 6 |
| net.body | 706 ms | 108 |
| style | 189 ms | 94 |
| layout | 58 ms | 94 |
| parse | 26 ms | 1 |
| text | 14 ms | 85 |
| construct | 10 ms | 94 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 850 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| js.turn | 764 ms | 3,052 ms | timer |
| net.headers | 492 ms | 902 ms | https://avatars.githubusercontent.com/u/56775178?s=60&v=4 |
| js.turn | 460 ms | 1,945 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 460 ms | 1,945 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| net.headers | 435 ms | 888 ms | https://github.githubassets.com/assets/light-8a97673f00e497fa.css |
| js.turn | 421 ms | 2,524 ms | timer |
| net.headers | 419 ms | 899 ms | https://github.githubassets.com/assets/universe-9af583553ea01049.webp |
| net.headers | 418 ms | 890 ms | https://github.githubassets.com/assets/code-view.bba9de0cc81e71ba.module.css |
| net.headers | 408 ms | 897 ms | https://github.githubassets.com/assets/changelog-dark-8aa733db00350e61.webp |
| net.headers | 400 ms | 897 ms | https://github.githubassets.com/assets/changelog-f3cfe2d3a6b4818b.webp |
| net.headers | 394 ms | 890 ms | https://github.githubassets.com/assets/github-ce3043acec3c407e.css |
| net.headers | 383 ms | 895 ms | https://github.githubassets.com/assets/copilot-dark-16171b0d3080e70f.webp |
| net.headers | 382 ms | 890 ms | https://github.githubassets.com/assets/dark_high_contrast-a35cd2e5c78dec3e.css |
| net.headers | 372 ms | 894 ms | https://github.githubassets.com/assets/copilot-200a1ebea10c78ed.webp |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 9147 | 682 ms |
| __parent | 565270 | 301 ms |
| __root | 590105 | 294 ms |
| __query | 730 | 60 ms |
| __rect | 91 | 8 ms |
| __tag | 8556 | 8 ms |
| __getAttr | 7233 | 8 ms |
| __setAttr | 2097 | 7 ms |
| __insert | 796 | 4 ms |
| __create | 748 | 3 ms |
| __url | 266 | 2 ms |
| __kind | 3036 | 2 ms |
| __setHtml | 16 | 1 ms |
| __namespace | 948 | 1 ms |
| __computed | 6 | 1 ms |
| __connected | 1685 | 1 ms |
| __cookieSet | 3 | 1 ms |
| __clone | 23 | 1 ms |
| __child | 694 | 1 ms |
| __setText | 128 | 1 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 1,914 ms</summary>

68 requests, 3,415 KiB decoded, up to 23 at once; network busy 1,257 ms, summed 4,975 ms; protocols {'HTTP/2.0': 68}.

| step | total | times |
|---|---|---|
| net.headers | 3,991 ms | 68 |
| frame | 2,633 ms | 43 |
| js.turn | 1,176 ms | 167 |
| net.body | 984 ms | 68 |
| js.script | 102 ms | 32 |
| layout | 27 ms | 102 |
| style | 17 ms | 102 |
| parse | 14 ms | 1 |
| text | 6 ms | 70 |
| construct | 4 ms | 101 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 653 ms | 0 ms | https://duckduckgo.com/ |
| js.turn | 389 ms | 1,047 ms | timer |
| js.turn | 354 ms | 1,507 ms | timer |
| js.turn | 131 ms | 3,976 ms | timer |
| frame | 94 ms | 1,862 ms |  |
| net.body | 84 ms | 763 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Bold.woff2 |
| net.headers | 82 ms | 695 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/2-i8to-o60gg6.js |
| net.headers | 82 ms | 695 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/turbopack-296gdn0ck-4uf.js |
| net.headers | 82 ms | 695 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/O9ecqsH9VqjIIio6U6aIa/_buildManifest.js |
| net.headers | 82 ms | 695 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/O9ecqsH9VqjIIio6U6aIa/_ssgManifest.js |
| net.headers | 82 ms | 696 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/O9ecqsH9VqjIIio6U6aIa/_clientMiddlewareManifest.j |
| net.headers | 82 ms | 695 ms | https://duckduckgo.com/static-pages/home-mobile/_next/static/chunks/3-ritli7rlsbp.js |
| net.body | 78 ms | 763 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Medium.woff2 |
| frame | 78 ms | 2,450 ms |  |
| net.headers | 74 ms | 689 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Regular.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 9 | 316 ms |
| __matches | 208 | 25 ms |
| __query | 437 | 20 ms |
| __setAttr | 4616 | 11 ms |
| __insert | 1866 | 7 ms |
| __tag | 7929 | 7 ms |
| __root | 8111 | 7 ms |
| __computed | 39 | 6 ms |
| __parent | 8992 | 6 ms |
| __create | 1832 | 6 ms |
| __getAttr | 4506 | 5 ms |
| __url | 691 | 3 ms |
| __kind | 2480 | 2 ms |
| __namespace | 1255 | 1 ms |
| __connected | 1949 | 1 ms |
| __outer | 318 | 0 ms |
| __remove | 40 | 0 ms |
| __text | 205 | 0 ms |
| __child | 308 | 0 ms |
| __getText | 73 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 856 ms</summary>

4 requests, 521 KiB decoded, up to 2 at once; network busy 820 ms, summed 829 ms; protocols {'HTTP/2.0': 4}.

| step | total | times |
|---|---|---|
| frame | 4,213 ms | 114 |
| net.headers | 715 ms | 4 |
| js.turn | 245 ms | 339 |
| net.body | 114 ms | 4 |
| parse | 7 ms | 1 |
| layout | 4 ms | 231 |
| style | 3 ms | 231 |
| text | 2 ms | 122 |
| js.script | 2 ms | 3 |
| construct | 2 ms | 231 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 645 ms | 1 ms | https://www.google.com/ |
| js.turn | 211 ms | 710 ms | timer |
| net.body | 112 ms | 744 ms | https://www.google.com/xjs/_/js/k=xjs.mhp.en.x-7XP4w__2E.es5.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| frame | 94 ms | 244 ms |  |
| frame | 92 ms | 152 ms |  |
| frame | 46 ms | 3,058 ms |  |
| frame | 45 ms | 1,610 ms |  |
| frame | 44 ms | 2,225 ms |  |
| frame | 44 ms | 3,692 ms |  |
| frame | 44 ms | 4,492 ms |  |
| frame | 44 ms | 3,814 ms |  |
| frame | 43 ms | 3,648 ms |  |
| frame | 43 ms | 1,567 ms |  |
| frame | 42 ms | 3,858 ms |  |
| frame | 41 ms | 2,724 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 130 ms |
| __matches | 1586 | 26 ms |
| __query | 1605 | 11 ms |
| __root | 4793 | 8 ms |
| __value | 525 | 2 ms |
| __insert | 11 | 0 ms |
| __computed | 1 | 0 ms |
| __rect | 1 | 0 ms |
| __url | 21 | 0 ms |
| __setAttr | 24 | 0 ms |
| __getAttr | 73 | 0 ms |
| __tag | 77 | 0 ms |
| __create | 13 | 0 ms |
| __kind | 41 | 0 ms |
| __storeSet | 7 | 0 ms |
| __parent | 15 | 0 ms |
| __connected | 13 | 0 ms |
| __document | 1 | 0 ms |
| __storeRemove | 4 | 0 ms |
| __children | 6 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 4,550 ms</summary>

6 requests, 985 KiB decoded, up to 2 at once; network busy 1,510 ms, summed 1,572 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| net.headers | 1,472 ms | 6 |
| js.turn | 825 ms | 31 |
| frame | 554 ms | 13 |
| net.body | 100 ms | 6 |
| js.script | 45 ms | 2 |
| parse | 6 ms | 1 |
| style | 3 ms | 23 |
| text | 2 ms | 19 |
| layout | 2 ms | 23 |
| construct | 1 ms | 23 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 751 ms | 0 ms | https://stringmanolo.qzz.io/ |
| js.turn | 717 ms | 3,908 ms | timer |
| net.headers | 586 ms | 3,909 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| frame | 73 ms | 233 ms |  |
| frame | 68 ms | 165 ms |  |
| net.body | 56 ms | 4,494 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| frame | 48 ms | 4,730 ms |  |
| frame | 47 ms | 783 ms |  |
| js.turn | 45 ms | 862 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 45 ms | 862 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| frame | 44 ms | 1,047 ms |  |
| frame | 40 ms | 965 ms |  |
| frame | 39 ms | 4,779 ms |  |
| frame | 38 ms | 1,006 ms |  |
| net.headers | 37 ms | 759 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 663 ms |
| __setAttr | 258 | 5 ms |
| __matches | 50 | 1 ms |
| __getAttr | 529 | 1 ms |
| __url | 84 | 1 ms |
| __cookieSet | 5 | 1 ms |
| __root | 483 | 1 ms |
| __insert | 97 | 1 ms |
| __query | 63 | 0 ms |
| __tag | 400 | 0 ms |
| __setText | 55 | 0 ms |
| __create | 96 | 0 ms |
| __kind | 173 | 0 ms |
| __connected | 103 | 0 ms |
| __parent | 259 | 0 ms |
| __children | 110 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |
| __text | 8 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 2,869 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 2,696 ms, summed 3,061 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 6,696 ms | 535 |
| net.headers | 3,012 ms | 18 |
| js.script | 1,884 ms | 4 |
| frame | 526 ms | 11 |
| net.body | 49 ms | 18 |
| parse | 9 ms | 1 |
| style | 7 ms | 25 |
| layout | 4 ms | 25 |
| text | 2 ms | 21 |
| construct | 1 ms | 25 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 4,816 ms | 2,841 ms | __deliver |
| js.script | 1,882 ms | 917 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 1,740 ms | 917 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 707 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 255 ms | 2,274 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| net.headers | 209 ms | 2,644 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 178 ms | 1,384 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 169 ms | 718 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 144 ms | 1,566 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |
| net.headers | 140 ms | 718 ms | https://stringmanolo.github.io/KyaniteChat/invite.js |
| net.headers | 140 ms | 2,657 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| net.headers | 135 ms | 1,059 ms | https://stringmanolo.github.io/KyaniteChat/modules/vault.js |
| net.headers | 130 ms | 2,011 ms | https://stringmanolo.github.io/KyaniteChat/modules/sas.js |
| net.headers | 125 ms | 2,141 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 119 ms | 922 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 9,304 ms |
| __matches | 1771 | 83 ms |
| __query | 19415 | 82 ms |
| __getAttr | 35504 | 38 ms |
| __root | 7487 | 11 ms |
| __getText | 9100 | 10 ms |
| __rect | 9 | 4 ms |
| __computed | 1 | 2 ms |
| __setHtml | 25 | 2 ms |
| __setText | 349 | 2 ms |
| __wasmInstantiate | 7 | 1 ms |
| __parent | 1947 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __children | 911 | 1 ms |
| __tag | 867 | 1 ms |
| __crypto | 15 | 1 ms |
| __setAttr | 210 | 1 ms |
| __wasmSpan | 422 | 1 ms |
| __kind | 745 | 0 ms |
| __create | 149 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 5,655 ms</summary>

68 requests, 6,696 KiB decoded, up to 34 at once; network busy 3,424 ms, summed 6,927 ms; protocols {'HTTP/2.0': 68}.

| step | total | times |
|---|---|---|
| net.headers | 6,412 ms | 68 |
| frame | 5,369 ms | 129 |
| js.turn | 3,964 ms | 411 |
| js.script | 2,922 ms | 23 |
| net.body | 515 ms | 68 |
| style | 66 ms | 261 |
| parse | 28 ms | 1 |
| layout | 26 ms | 261 |
| media.decode.video | 20 ms | 2 |
| text | 15 ms | 198 |
| construct | 12 ms | 261 |
| media.decode.audio | 1 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 2,320 ms | 1,153 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| js.turn | 2,320 ms | 1,153 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 994 ms | 1,891 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 671 ms | 1 ms | https://www.w3schools.com/html/html5_video.asp |
| net.headers | 535 ms | 1,153 ms | https://www.flashb.id/universal/55f786fc-6e0e-5368-ade6-451e5d54251d.js |
| net.headers | 530 ms | 2,941 ms | https://assets.sparteo.com/dependencies.js |
| js.turn | 364 ms | 3,800 ms | __loaded |
| js.turn | 349 ms | 5,311 ms | response |
| js.script | 265 ms | 884 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| js.turn | 265 ms | 884 ms | https://www.w3schools.com/html/html5_video.asp |
| js.turn | 128 ms | 3,473 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 128 ms | 3,473 ms | https://www.w3schools.com/html/html5_video.asp#inline-6 |
| net.body | 118 ms | 808 ms | https://www.w3schools.com/html/mov_bbb.mp4 |
| net.headers | 114 ms | 707 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| net.headers | 112 ms | 702 ms | https://www.w3schools.com/adventure/img/map/Computer.webp |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 11 | 2,789 ms |
| __matches | 884 | 368 ms |
| __query | 1316 | 188 ms |
| __child | 107017 | 63 ms |
| __root | 119142 | 59 ms |
| __sibling | 90465 | 57 ms |
| __parent | 103821 | 50 ms |
| __tag | 51966 | 35 ms |
| __namespace | 44950 | 34 ms |
| __children | 4045 | 29 ms |
| __rect | 323 | 20 ms |
| __getAttr | 17242 | 18 ms |
| __utf8Decode | 5 | 12 ms |
| __url | 2559 | 10 ms |
| __setHtml | 220 | 9 ms |
| __setAttr | 2587 | 7 ms |
| __attrNames | 2982 | 5 ms |
| __kind | 8381 | 4 ms |
| __create | 1715 | 4 ms |
| __insert | 191 | 2 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 5,671 ms</summary>

159 requests, 13,004 KiB decoded, up to 76 at once; network busy 4,143 ms, summed 34,030 ms; protocols {'HTTP/2.0': 159}.

| step | total | times |
|---|---|---|
| net.headers | 30,042 ms | 159 |
| frame | 5,253 ms | 105 |
| net.body | 3,988 ms | 159 |
| js.turn | 3,468 ms | 389 |
| js.script | 1,522 ms | 28 |
| style | 150 ms | 404 |
| layout | 94 ms | 404 |
| text | 38 ms | 269 |
| construct | 16 ms | 404 |
| parse | 13 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 1,233 ms | 9 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.script | 958 ms | 2,691 ms | https://m.youtube.com/s/_/ytmweb/_/js/k=ytmweb.c3_base.en_US.8Y8pSGmIg28.2021.O/am=AAAAAAAAAwQACMD-AQ/d=1/excm |
| js.turn | 940 ms | 2,709 ms | https://m.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 563 ms | 3,749 ms | timer |
| net.headers | 550 ms | 3,761 ms | https://static.doubleclick.net/instream/ad_status.js |
| net.headers | 529 ms | 3,100 ms | https://www.google.com/js/th/nKLRcHtW_TigpJtdLQ2WeF90rKv1zjHUtN6f6v7nnck.js |
| net.headers | 377 ms | 1,760 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMawCUBHMdazTgWw.woff2 |
| net.headers | 376 ms | 1,750 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMa3CUBHMdazTgWw.woff2 |
| net.headers | 373 ms | 1,761 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMa3OUBHMdazTgWw.woff2 |
| net.headers | 368 ms | 1,758 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMawCUBHMdazTgWw.woff2 |
| net.headers | 366 ms | 1,760 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMa3OUBHMdazTgWw.woff2 |
| net.headers | 365 ms | 1,749 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMa3GUBHMdazTgWw.woff2 |
| net.body | 364 ms | 1,242 ms | https://m.youtube.com/watch?v=Q340lUPsjqk |
| net.headers | 362 ms | 1,617 ms | https://accounts.google.com/ServiceLogin?ltmpl=mobile&service=youtube&uilel=3&passive=true&continue=https%3A%2 |
| net.headers | 361 ms | 1,758 ms | https://fonts.gstatic.com/s/roboto/v51/KFO7CnqEu92Fr1ME7kSn66aGLdTylUAMa3iUBHMdazTgWw.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 10 | 1,304 ms |
| __matches | 1095 | 83 ms |
| __rect | 400 | 54 ms |
| __query | 1351 | 35 ms |
| __setAttr | 2017 | 24 ms |
| __insert | 1333 | 12 ms |
| __tag | 9074 | 8 ms |
| __root | 4373 | 6 ms |
| __getAttr | 4645 | 6 ms |
| __namespace | 4601 | 5 ms |
| __create | 1065 | 4 ms |
| __connected | 2137 | 2 ms |
| __parent | 2160 | 2 ms |
| __setHtml | 37 | 2 ms |
| __computed | 231 | 2 ms |
| __text | 415 | 1 ms |
| __url | 91 | 1 ms |
| __kind | 1641 | 1 ms |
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
| w3schools-video | 1 | 1 | 252 | 163 |

<details><summary>w3schools-video</summary>

```
1 x [js error] [FastCMP] EU CMP bootstrap wait failed: CMP status is in an error state.
```
</details>

## linux

### Load times

| site | Kyanite first content | Kyanite complete | Chromium | Firefox | vs Chromium | vs Firefox | state |
|---|---|---|---|---|---|---|---|
| example | 52 ms | 80 ms | 83 ms | 86 ms | 4% faster than Chromium | 7% faster than Firefox | ok |
| github | 505 ms | 3,847 ms | 1,070 ms | 1,160 ms | 260% slower than Chromium | 232% slower than Firefox | ok |
| duckduckgo | 61 ms | 783 ms | 522 ms | 617 ms | 50% slower than Chromium | 27% slower than Firefox | ok |
| google | 181 ms | 1,549 ms | 1,360 ms | 1,449 ms | 14% slower than Chromium | 7% slower than Firefox | ok |
| stringmanolo | 91 ms | 3,350 ms | 3,391 ms | 3,538 ms | 1% faster than Chromium | 6% faster than Firefox | ok |
| kyanitechat | 220 ms | 2,074 ms | 696 ms | 569 ms | 198% slower than Chromium | 264% slower than Firefox | ok |
| w3schools-video | 162 ms | 5,132 ms | 43,150 ms | 44,644 ms | not comparable | not comparable | ok |
| youtube | 866 ms | 9,903 ms | 2,790 ms | 5,206 ms | 255% slower than Chromium | 90% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| dom-create | 436 ms | 7 ms | 8 ms | 6219% slower than Chromium | 5350% slower than Firefox |
| js-regex | 116 ms | 15 ms | 16 ms | 668% slower than Chromium | 625% slower than Firefox |
| dom-query | 133 ms | 19 ms | 15 ms | 600% slower than Chromium | 787% slower than Firefox |
| js-json | 100 ms | 21 ms | 25 ms | 374% slower than Chromium | 300% slower than Firefox |
| js-loop | 344 ms | 95 ms | 41 ms | 262% slower than Chromium | 739% slower than Firefox |
| js-array-sort | 84 ms | 34 ms | 10 ms | 143% slower than Chromium | 740% slower than Firefox |
| js-calls | 9 ms | 4 ms | 2 ms | 114% slower than Chromium | 350% slower than Firefox |
| layout-table | 68 ms | 33 ms | 58 ms | 106% slower than Chromium | 18% slower than Firefox |
| js-strings | 39 ms | 21 ms | 16 ms | 88% slower than Chromium | 144% slower than Firefox |
| layout-grid | 62 ms | 35 ms | 55 ms | 80% slower than Chromium | 13% slower than Firefox |
| css-box-shadow | 51 ms | 31 ms | 62 ms | 64% slower than Chromium | 20% faster than Firefox |
| css-selectors | 73 ms | 45 ms | 58 ms | 62% slower than Chromium | 27% slower than Firefox |
| layout-inline-block | 50 ms | 31 ms | 50 ms | 60% slower than Chromium | 0% slower than Firefox |
| css-text-shadow | 50 ms | 32 ms | 53 ms | 56% slower than Chromium | 6% faster than Firefox |
| dom-style-reflow | 42 ms | 28 ms | 14 ms | 53% slower than Chromium | 200% slower than Firefox |
| layout-flex | 55 ms | 37 ms | 50 ms | 49% slower than Chromium | 9% slower than Firefox |
| css-border-radius | 50 ms | 34 ms | 51 ms | 48% slower than Chromium | 2% faster than Firefox |
| css-transform | 49 ms | 33 ms | 59 ms | 48% slower than Chromium | 21% faster than Firefox |
| css-gradient | 49 ms | 34 ms | 53 ms | 46% slower than Chromium | 8% faster than Firefox |
| css-position-sticky | 49 ms | 34 ms | 55 ms | 45% slower than Chromium | 13% faster than Firefox |
| css-opacity | 49 ms | 36 ms | 61 ms | 39% slower than Chromium | 24% faster than Firefox |
| layout-block | 48 ms | 36 ms | 56 ms | 33% slower than Chromium | 15% faster than Firefox |
| css-filter-blur | 49 ms | 38 ms | 59 ms | 27% slower than Chromium | 22% faster than Firefox |
| css-plain | 48 ms | 39 ms | 66 ms | 24% slower than Chromium | 36% faster than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| js.turn | 25,179 ms |
| net.headers | 19,817 ms |
| frame | 9,589 ms |
| js.script | 7,971 ms |
| net.body | 3,103 ms |
| text | 719 ms |
| layout | 649 ms |
| style | 625 ms |
| parse | 434 ms |
| construct | 176 ms |
| media.decode.video | 8 ms |
| media.decode.audio | 1 ms |

<details><summary>example: 80 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 49 ms, summed 49 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 49 ms | 2 |
| frame | 36 ms | 7 |
| parse | 10 ms | 1 |
| construct | 6 ms | 13 |
| text | 5 ms | 12 |
| style | 1 ms | 14 |
| js.turn | 1 ms | 7 |
| js.script | 0 ms | 1 |
| layout | 0 ms | 14 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 37 ms | 0 ms | https://example.com/ |
| net.headers | 12 ms | 48 ms | https://example.com/s.js |
| frame | 11 ms | 0 ms |  |
| frame | 11 ms | 80 ms |  |
| parse | 10 ms | 37 ms | https://example.com/ |
| construct | 6 ms | 0 ms |  |
| frame | 4 ms | 48 ms |  |
| frame | 3 ms | 91 ms |  |
| text | 3 ms | 80 ms |  |
| frame | 3 ms | 95 ms |  |
| frame | 2 ms | 52 ms |  |
| frame | 1 ms | 14 ms |  |
| text | 1 ms | 49 ms |  |
| text | 1 ms | 7 ms |  |
| js.turn | 0 ms | 80 ms | https://example.com/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 8 | 0 ms |
| __query | 10 | 0 ms |
| __root | 32 | 0 ms |
| __insert | 9 | 0 ms |
| __tag | 36 | 0 ms |
| __kind | 15 | 0 ms |
| __create | 2 | 0 ms |
| __children | 5 | 0 ms |
| __connected | 9 | 0 ms |
| __setAttr | 1 | 0 ms |
| __document | 1 | 0 ms |
| __sibling | 6 | 0 ms |
| __parent | 6 | 0 ms |
| __child | 3 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 3,847 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 1,314 ms, summed 3,557 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| js.turn | 3,744 ms | 160 |
| net.headers | 3,040 ms | 108 |
| js.script | 1,126 ms | 6 |
| net.body | 517 ms | 108 |
| frame | 441 ms | 59 |
| text | 100 ms | 76 |
| style | 56 ms | 106 |
| layout | 26 ms | 106 |
| parse | 26 ms | 1 |
| construct | 12 ms | 106 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 816 ms | 2,514 ms | timer |
| js.script | 653 ms | 1,158 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 653 ms | 1,158 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 550 ms | 1,936 ms | timer |
| net.headers | 465 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| js.turn | 418 ms | 686 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 418 ms | 686 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 210 ms | 8,519 ms | timer |
| js.turn | 209 ms | 4,891 ms | timer |
| js.turn | 208 ms | 7,310 ms | timer |
| js.turn | 208 ms | 6,101 ms | timer |
| js.turn | 138 ms | 3,390 ms | timer |
| frame | 110 ms | 1,824 ms |  |
| net.headers | 84 ms | 541 ms | https://github.githubassets.com/assets/light-8a97673f00e497fa.css |
| net.headers | 82 ms | 541 ms | https://github.githubassets.com/assets/dark-501a487bcb1eb636.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 10786 | 808 ms |
| __parent | 642347 | 381 ms |
| __root | 670560 | 373 ms |
| __query | 740 | 60 ms |
| __getAttr | 7638 | 8 ms |
| __tag | 8556 | 7 ms |
| __setAttr | 2097 | 5 ms |
| __rect | 74 | 4 ms |
| __insert | 796 | 3 ms |
| __cookieSet | 3 | 2 ms |
| __create | 748 | 2 ms |
| __kind | 3036 | 2 ms |
| __url | 261 | 2 ms |
| __connected | 1715 | 1 ms |
| __namespace | 948 | 1 ms |
| __setHtml | 16 | 1 ms |
| __computed | 4 | 1 ms |
| __child | 694 | 1 ms |
| __setText | 128 | 1 ms |
| __sibling | 621 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 783 ms</summary>

74 requests, 3,492 KiB decoded, up to 26 at once; network busy 63 ms, summed 509 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 3,578 ms | 504 |
| js.turn | 1,093 ms | 974 |
| net.headers | 494 ms | 74 |
| style | 163 ms | 1012 |
| js.script | 138 ms | 35 |
| layout | 121 ms | 1012 |
| text | 75 ms | 639 |
| construct | 34 ms | 1012 |
| parse | 18 ms | 1 |
| net.body | 14 ms | 74 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 318 ms | 395 ms | timer |
| js.turn | 120 ms | 1,162 ms | timer |
| js.turn | 117 ms | 243 ms | timer |
| frame | 84 ms | 715 ms |  |
| text | 49 ms | 732 ms |  |
| js.script | 34 ms | 107 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| js.turn | 33 ms | 108 ms | https://duckduckgo.com/ |
| frame | 24 ms | 36 ms |  |
| frame | 22 ms | 221 ms |  |
| js.turn | 21 ms | 992 ms | timer |
| js.turn | 20 ms | 361 ms | response |
| parse | 18 ms | 17 ms | https://duckduckgo.com/ |
| net.headers | 15 ms | 0 ms | https://duckduckgo.com/ |
| net.headers | 14 ms | 36 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2tjqqzyhfma-a.js |
| net.headers | 14 ms | 36 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/iNjP32Eapdc1ogYurrvFA/_buildManifest.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 5249 | 707 ms |
| __query | 5387 | 324 ms |
| __runScript | 4 | 54 ms |
| __root | 29194 | 32 ms |
| __setAttr | 5431 | 31 ms |
| __parent | 14938 | 13 ms |
| __getAttr | 6239 | 10 ms |
| __tag | 7628 | 6 ms |
| __insert | 1679 | 4 ms |
| __create | 1715 | 4 ms |
| __url | 714 | 2 ms |
| __kind | 2330 | 2 ms |
| __computed | 24 | 1 ms |
| __connected | 1726 | 1 ms |
| __namespace | 1483 | 1 ms |
| __rect | 16 | 1 ms |
| __outer | 436 | 1 ms |
| __text | 197 | 0 ms |
| __setText | 92 | 0 ms |
| __child | 283 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 1,549 ms</summary>

15 requests, 3,085 KiB decoded, up to 6 at once; network busy 752 ms, summed 1,168 ms; protocols {'HTTP/2.0': 15}.

| step | total | times |
|---|---|---|
| js.turn | 1,121 ms | 89 |
| net.headers | 851 ms | 15 |
| net.body | 317 ms | 15 |
| js.script | 307 ms | 16 |
| frame | 108 ms | 26 |
| parse | 19 ms | 1 |
| style | 16 ms | 61 |
| text | 13 ms | 40 |
| layout | 5 ms | 61 |
| construct | 2 ms | 61 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 484 ms | 909 ms | timer |
| js.script | 249 ms | 448 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 246 ms | 451 ms | https://www.google.com/ |
| js.turn | 195 ms | 702 ms | timer |
| net.headers | 149 ms | 0 ms | https://www.google.com/ |
| net.body | 143 ms | 225 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 109 ms | 1,442 ms | response |
| net.headers | 106 ms | 183 ms | https://fonts.gstatic.com/s/googlesans/v29/4UaGrENHsxJlGDuGo1OIlL3Owp4.woff2 |
| net.headers | 86 ms | 177 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| net.headers | 64 ms | 946 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 61 ms | 184 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| net.headers | 61 ms | 219 ms | https://www.google.com/images/searchbox/icons/nano_banana_3_icon.png |
| net.body | 53 ms | 1,010 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 48 ms | 720 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 44 ms | 827 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 395 ms |
| __computed | 147 | 19 ms |
| __matches | 441 | 14 ms |
| __query | 493 | 11 ms |
| __getAttr | 8792 | 8 ms |
| __parent | 11603 | 7 ms |
| __root | 10867 | 6 ms |
| __insert | 31 | 4 ms |
| __rect | 93 | 4 ms |
| __url | 205 | 1 ms |
| __setHtml | 10 | 1 ms |
| __setAttr | 188 | 1 ms |
| __tag | 853 | 1 ms |
| __connected | 566 | 0 ms |
| __kind | 489 | 0 ms |
| __setText | 2 | 0 ms |
| __namespace | 272 | 0 ms |
| __removeAttr | 102 | 0 ms |
| __create | 35 | 0 ms |
| __getHtml | 68 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,350 ms</summary>

6 requests, 986 KiB decoded, up to 3 at once; network busy 272 ms, summed 345 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| js.turn | 325 ms | 42 |
| net.headers | 272 ms | 6 |
| net.body | 73 ms | 6 |
| frame | 61 ms | 15 |
| js.script | 50 ms | 2 |
| text | 13 ms | 20 |
| parse | 10 ms | 1 |
| style | 2 ms | 28 |
| construct | 1 ms | 27 |
| layout | 1 ms | 28 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 234 ms | 3,193 ms | timer |
| net.headers | 96 ms | 3,193 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.headers | 69 ms | 0 ms | https://stringmanolo.qzz.io/ |
| net.body | 61 ms | 3,289 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| js.turn | 50 ms | 142 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 50 ms | 142 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 33 ms | 80 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 31 ms | 94 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 29 ms | 94 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| js.turn | 22 ms | 3,432 ms | timer |
| frame | 19 ms | 209 ms |  |
| net.headers | 15 ms | 80 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| js.turn | 12 ms | 197 ms | timer |
| text | 11 ms | 209 ms |  |
| parse | 10 ms | 69 ms | https://stringmanolo.qzz.io/ |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 235 ms |
| __setAttr | 258 | 1 ms |
| __matches | 56 | 1 ms |
| __getAttr | 529 | 1 ms |
| __cookieSet | 5 | 1 ms |
| __query | 69 | 0 ms |
| __root | 501 | 0 ms |
| __url | 84 | 0 ms |
| __setText | 55 | 0 ms |
| __tag | 400 | 0 ms |
| __insert | 97 | 0 ms |
| __create | 96 | 0 ms |
| __children | 110 | 0 ms |
| __parent | 259 | 0 ms |
| __kind | 173 | 0 ms |
| __connected | 103 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |
| __text | 8 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 2,074 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 1,912 ms, summed 2,143 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| net.headers | 2,102 ms | 18 |
| js.turn | 1,646 ms | 502 |
| js.script | 1,607 ms | 4 |
| net.body | 41 ms | 18 |
| frame | 27 ms | 7 |
| parse | 12 ms | 1 |
| text | 5 ms | 10 |
| construct | 2 ms | 14 |
| style | 2 ms | 14 |
| layout | 1 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 1,605 ms | 339 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 1,536 ms | 339 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 205 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 204 ms | 1,865 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 189 ms | 1,544 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| net.headers | 154 ms | 1,385 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| net.headers | 128 ms | 816 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 125 ms | 216 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |
| net.headers | 122 ms | 585 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| net.headers | 121 ms | 464 ms | https://stringmanolo.github.io/KyaniteChat/modules/vault.js |
| net.headers | 111 ms | 1,010 ms | https://stringmanolo.github.io/KyaniteChat/modules/onion-transport.js |
| net.headers | 103 ms | 711 ms | https://stringmanolo.github.io/KyaniteChat/i18n.js |
| net.headers | 102 ms | 1,122 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-torrent.js |
| net.headers | 100 ms | 218 ms | https://stringmanolo.github.io/KyaniteChat/invite.js |
| net.headers | 98 ms | 1,287 ms | https://stringmanolo.github.io/KyaniteChat/modules/sas.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 11,300 ms |
| __matches | 1914 | 103 ms |
| __query | 20985 | 98 ms |
| __getAttr | 38364 | 45 ms |
| __root | 7904 | 12 ms |
| __getText | 9815 | 12 ms |
| __computed | 1 | 5 ms |
| __rect | 8 | 3 ms |
| __parent | 1939 | 1 ms |
| __setText | 348 | 1 ms |
| __setHtml | 23 | 1 ms |
| __children | 903 | 1 ms |
| __crypto | 15 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __tag | 859 | 1 ms |
| __wasmSpan | 422 | 0 ms |
| __kind | 738 | 0 ms |
| __setAttr | 210 | 0 ms |
| __setValue | 3 | 0 ms |
| __create | 149 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 5,132 ms</summary>

73 requests, 7,136 KiB decoded, up to 40 at once; network busy 2,877 ms, summed 4,627 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| js.turn | 5,531 ms | 1879 |
| net.headers | 4,041 ms | 73 |
| frame | 3,242 ms | 1283 |
| js.script | 1,428 ms | 23 |
| net.body | 586 ms | 73 |
| style | 167 ms | 2572 |
| layout | 122 ms | 2572 |
| text | 99 ms | 1341 |
| construct | 34 ms | 2572 |
| parse | 21 ms | 1 |
| media.decode.video | 8 ms | 2 |
| media.decode.audio | 1 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,300 ms | 4,034 ms | timer |
| js.turn | 1,017 ms | 3,007 ms | response |
| js.turn | 830 ms | 482 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 830 ms | 482 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 610 ms | 4,038 ms | https://sonar.viously.com/9058646466111/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 550 ms | 717 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 534 ms | 3,477 ms | https://cdn.viously.com/js/sdk/boot.js |
| js.turn | 455 ms | 5,340 ms | timer |
| js.turn | 427 ms | 1,697 ms | __loaded |
| net.body | 321 ms | 4,647 ms | https://sonar.viously.com/9058646466111/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 210 ms | 269 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 210 ms | 269 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| js.turn | 174 ms | 1,312 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 174 ms | 1,312 ms | https://www.w3schools.com/html/html5_video.asp#inline-6 |
| net.headers | 136 ms | 0 ms | https://www.w3schools.com/html/html5_video.asp |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 2,944 ms |
| __matches | 4376 | 1,324 ms |
| __query | 4828 | 650 ms |
| __root | 187877 | 115 ms |
| __child | 151581 | 107 ms |
| __sibling | 128552 | 92 ms |
| __parent | 155945 | 90 ms |
| __rect | 383 | 70 ms |
| __namespace | 63030 | 50 ms |
| __tag | 72042 | 49 ms |
| __children | 5607 | 45 ms |
| __getAttr | 22710 | 22 ms |
| __utf8Decode | 6 | 16 ms |
| __url | 2585 | 9 ms |
| __setHtml | 227 | 8 ms |
| __setAttr | 3607 | 7 ms |
| __attrNames | 4248 | 6 ms |
| __kind | 9360 | 6 ms |
| __create | 2681 | 5 ms |
| __insert | 220 | 2 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 9,903 ms</summary>

119 requests, 21,587 KiB decoded, up to 43 at once; network busy 2,032 ms, summed 10,493 ms; protocols {'HTTP/2.0': 119}.

| step | total | times |
|---|---|---|
| js.turn | 10,401 ms | 888 |
| net.headers | 8,945 ms | 119 |
| js.script | 2,004 ms | 47 |
| net.body | 1,548 ms | 119 |
| frame | 1,247 ms | 190 |
| style | 158 ms | 598 |
| layout | 131 ms | 599 |
| text | 114 ms | 383 |
| construct | 41 ms | 599 |
| parse | 14 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 2,018 ms | 4,319 ms | timer |
| js.script | 1,195 ms | 1,640 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 1,192 ms | 1,644 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 1,115 ms | 6,490 ms | timer |
| js.turn | 745 ms | 3,555 ms | timer |
| net.body | 592 ms | 230 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 484 ms | 10,246 ms | response |
| js.turn | 480 ms | 7,791 ms | response |
| js.turn | 478 ms | 9,489 ms | timer |
| js.script | 386 ms | 1,050 ms | https://www.youtube.com/s/player/4c4e7363/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 378 ms | 1,058 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 251 ms | 3,052 ms | timer |
| net.headers | 230 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 194 ms | 1,436 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.script | 194 ms | 1,436 ms | https://www.youtube.com/watch?v=Q340lUPsjqk#inline-22 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 17408 | 2,692 ms |
| __query | 6676 | 1,651 ms |
| __runScript | 9 | 1,500 ms |
| __parent | 666914 | 405 ms |
| __root | 697502 | 390 ms |
| __rect | 1784 | 197 ms |
| __tag | 74569 | 58 ms |
| __getAttr | 51088 | 52 ms |
| __setAttr | 9350 | 36 ms |
| __namespace | 42317 | 36 ms |
| __sibling | 33442 | 25 ms |
| __insert | 6827 | 20 ms |
| __computed | 523 | 18 ms |
| __child | 17760 | 17 ms |
| __connected | 22768 | 17 ms |
| __setHtml | 296 | 16 ms |
| __create | 3431 | 11 ms |
| __kind | 12246 | 9 ms |
| __clone | 613 | 5 ms |
| __removeAttr | 3325 | 5 ms |

missing APIs the scripts mention: document.createElement('div').showPopover, globalThis.EventSource, globalThis.WebGLRenderingContext, navigator.mediaCapabilities, navigator.mediaSession, navigator.serviceWorker

</details>

### Video and sound

Without debug, video is judged by whether the screen changes, which an advert or animation also does. `None` means not measurable there.

| site | browser | run | video | audio | fps | found or alive |
|---|---|---|---|---|---|---|
| w3schools-video | chromium | with debug | True | True | 21.1 | True |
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
| w3schools-video | 1 | 1 | 252 | 163 |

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
| example | 38 ms | 61 ms | 65 ms | 80 ms | 7% faster than Chromium | 32% faster than Firefox | ok |
| github | 152 ms | 2,955 ms | 1,005 ms | 901 ms | 194% slower than Chromium | 228% slower than Firefox | ok |
| duckduckgo | 112 ms | 773 ms | 511 ms | 563 ms | 51% slower than Chromium | 37% slower than Firefox | ok |
| google | 247 ms | 1,227 ms | 1,542 ms | 1,409 ms | 26% faster than Chromium | 15% faster than Firefox | ok |
| stringmanolo | 72 ms | 3,244 ms | 3,355 ms | 3,389 ms | 3% faster than Chromium | 4% faster than Firefox | ok |
| kyanitechat | 29 ms | 235 ms | 195 ms | 202 ms | 21% slower than Chromium | 16% slower than Firefox | ok |
| w3schools-video | 93 ms | 4,294 ms | 44,955 ms | 44,808 ms | not comparable | not comparable | ok |
| youtube | 693 ms | 9,619 ms | 2,734 ms | 4,608 ms | 252% slower than Chromium | 109% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| dom-create | 499 ms | 8 ms | 7 ms | 6216% slower than Chromium | 7029% slower than Firefox |
| dom-query | 118 ms | 11 ms | 12 ms | 963% slower than Chromium | 883% slower than Firefox |
| js-regex | 90 ms | 10 ms | 12 ms | 800% slower than Chromium | 650% slower than Firefox |
| js-loop | 314 ms | 40 ms | 28 ms | 689% slower than Chromium | 1021% slower than Firefox |
| js-json | 74 ms | 18 ms | 19 ms | 313% slower than Chromium | 289% slower than Firefox |
| js-calls | 8 ms | 2 ms | 1 ms | 220% slower than Chromium | 700% slower than Firefox |
| js-array-sort | 70 ms | 26 ms | 7 ms | 171% slower than Chromium | 900% slower than Firefox |
| js-strings | 26 ms | 15 ms | 13 ms | 76% slower than Chromium | 100% slower than Firefox |
| layout-grid | 50 ms | 32 ms | 50 ms | 57% slower than Chromium | 1% faster than Firefox |
| css-box-shadow | 43 ms | 29 ms | 49 ms | 46% slower than Chromium | 14% faster than Firefox |
| layout-flex | 45 ms | 32 ms | 42 ms | 39% slower than Chromium | 8% slower than Firefox |
| layout-table | 55 ms | 39 ms | 49 ms | 39% slower than Chromium | 12% slower than Firefox |
| css-opacity | 40 ms | 30 ms | 48 ms | 35% slower than Chromium | 18% faster than Firefox |
| css-border-radius | 40 ms | 30 ms | 46 ms | 33% slower than Chromium | 16% faster than Firefox |
| css-gradient | 41 ms | 31 ms | 47 ms | 31% slower than Chromium | 16% faster than Firefox |
| dom-style-reflow | 38 ms | 29 ms | 15 ms | 31% slower than Chromium | 153% slower than Firefox |
| css-transform | 40 ms | 31 ms | 50 ms | 29% slower than Chromium | 24% faster than Firefox |
| css-filter-blur | 41 ms | 32 ms | 53 ms | 29% slower than Chromium | 29% faster than Firefox |
| css-position-sticky | 40 ms | 32 ms | 50 ms | 27% slower than Chromium | 22% faster than Firefox |
| css-selectors | 57 ms | 45 ms | 50 ms | 27% slower than Chromium | 13% slower than Firefox |
| layout-inline-block | 41 ms | 32 ms | 46 ms | 27% slower than Chromium | 12% faster than Firefox |
| css-text-shadow | 41 ms | 33 ms | 49 ms | 23% slower than Chromium | 20% faster than Firefox |
| layout-block | 41 ms | 34 ms | 42 ms | 18% slower than Chromium | 5% faster than Firefox |
| css-plain | 40 ms | 39 ms | 50 ms | 5% slower than Chromium | 23% faster than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| js.turn | 25,440 ms |
| net.headers | 21,421 ms |
| frame | 8,656 ms |
| js.script | 5,192 ms |
| net.body | 3,032 ms |
| text | 732 ms |
| style | 500 ms |
| layout | 478 ms |
| parse | 372 ms |
| construct | 158 ms |
| media.decode.video | 6 ms |
| media.decode.audio | 0 ms |

<details><summary>example: 61 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 37 ms, summed 37 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 37 ms | 2 |
| frame | 21 ms | 7 |
| parse | 9 ms | 1 |
| text | 4 ms | 8 |
| style | 1 ms | 14 |
| construct | 1 ms | 12 |
| js.turn | 1 ms | 7 |
| layout | 0 ms | 14 |
| js.script | 0 ms | 1 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 25 ms | 0 ms | https://example.com/ |
| net.headers | 12 ms | 35 ms | https://example.com/s.js |
| parse | 9 ms | 25 ms | https://example.com/ |
| frame | 6 ms | 61 ms |  |
| frame | 4 ms | 0 ms |  |
| frame | 3 ms | 35 ms |  |
| frame | 3 ms | 67 ms |  |
| text | 3 ms | 61 ms |  |
| frame | 3 ms | 70 ms |  |
| frame | 1 ms | 38 ms |  |
| frame | 1 ms | 6 ms |  |
| text | 1 ms | 36 ms |  |
| construct | 1 ms | 0 ms |  |
| text | 1 ms | 1 ms |  |
| js.script | 0 ms | 61 ms | https://example.com/s.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 8 | 0 ms |
| __root | 32 | 0 ms |
| __query | 10 | 0 ms |
| __insert | 9 | 0 ms |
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

<details><summary>github: 2,955 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 402 ms, summed 1,770 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| js.turn | 2,497 ms | 122 |
| net.headers | 1,393 ms | 108 |
| js.script | 700 ms | 6 |
| frame | 384 ms | 55 |
| net.body | 377 ms | 108 |
| text | 116 ms | 77 |
| style | 65 ms | 93 |
| layout | 20 ms | 93 |
| parse | 18 ms | 1 |
| construct | 13 ms | 93 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 937 ms | 1,543 ms | timer |
| js.turn | 427 ms | 1,104 ms | timer |
| js.script | 332 ms | 694 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 331 ms | 694 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 309 ms | 327 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 309 ms | 327 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 161 ms | 2,534 ms | timer |
| net.headers | 92 ms | 0 ms | https://github.com/stringmanolo/kyanite-browser |
| frame | 92 ms | 217 ms |  |
| js.turn | 74 ms | 2,946 ms | timer |
| frame | 59 ms | 1,041 ms |  |
| text | 57 ms | 241 ms |  |
| frame | 51 ms | 2,482 ms |  |
| net.headers | 50 ms | 142 ms | https://github.githubassets.com/assets/platform-025c223913033b6d.webp |
| net.headers | 46 ms | 140 ms | https://github.githubassets.com/assets/primer-primitives-83ab4ca727f90dd3.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 9123 | 918 ms |
| __parent | 565270 | 298 ms |
| __root | 590033 | 282 ms |
| __query | 705 | 64 ms |
| __tag | 8556 | 8 ms |
| __getAttr | 7226 | 6 ms |
| __setAttr | 2097 | 5 ms |
| __rect | 70 | 3 ms |
| __insert | 796 | 3 ms |
| __create | 748 | 2 ms |
| __kind | 3036 | 2 ms |
| __url | 261 | 2 ms |
| __cookieSet | 3 | 1 ms |
| __setHtml | 16 | 1 ms |
| __namespace | 948 | 1 ms |
| __connected | 1685 | 1 ms |
| __computed | 4 | 1 ms |
| __setText | 128 | 1 ms |
| __child | 694 | 0 ms |
| __children | 377 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 773 ms</summary>

74 requests, 3,492 KiB decoded, up to 30 at once; network busy 256 ms, summed 1,746 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 3,545 ms | 500 |
| net.headers | 1,312 ms | 74 |
| js.turn | 1,018 ms | 1001 |
| net.body | 434 ms | 74 |
| style | 131 ms | 1003 |
| js.script | 106 ms | 35 |
| layout | 93 ms | 1003 |
| text | 88 ms | 739 |
| construct | 34 ms | 1003 |
| parse | 15 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 239 ms | 459 ms | timer |
| js.turn | 131 ms | 298 ms | timer |
| js.turn | 100 ms | 1,064 ms | timer |
| frame | 78 ms | 699 ms |  |
| net.headers | 52 ms | 0 ms | https://duckduckgo.com/ |
| text | 48 ms | 713 ms |  |
| net.headers | 27 ms | 93 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2sxchxvxwhm13.js |
| net.headers | 27 ms | 93 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2okbg92wcq8hn.js |
| net.headers | 27 ms | 93 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/0432-1z4_z0y4.js |
| net.headers | 27 ms | 93 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2tjqqzyhfma-a.js |
| net.headers | 27 ms | 93 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/07kn9ek3n9kxe.js |
| js.script | 25 ms | 189 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| net.body | 25 ms | 52 ms | https://duckduckgo.com/ |
| net.body | 25 ms | 115 ms | https://duckduckgo.com/static-assets/font/DuckSansProduct-Medium.woff2 |
| net.body | 25 ms | 115 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 5262 | 974 ms |
| __query | 5400 | 484 ms |
| __runScript | 4 | 78 ms |
| __setAttr | 5473 | 38 ms |
| __root | 29485 | 28 ms |
| __parent | 15190 | 11 ms |
| __getAttr | 6323 | 9 ms |
| __tag | 7628 | 5 ms |
| __create | 1715 | 4 ms |
| __insert | 1679 | 4 ms |
| __url | 714 | 2 ms |
| __kind | 2330 | 1 ms |
| __computed | 24 | 1 ms |
| __connected | 1726 | 1 ms |
| __namespace | 1483 | 1 ms |
| __rect | 16 | 1 ms |
| __outer | 436 | 0 ms |
| __text | 197 | 0 ms |
| __getText | 77 | 0 ms |
| __setText | 92 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 1,227 ms</summary>

15 requests, 3,089 KiB decoded, up to 6 at once; network busy 581 ms, summed 730 ms; protocols {'HTTP/2.0': 15}.

| step | total | times |
|---|---|---|
| js.turn | 825 ms | 87 |
| net.headers | 546 ms | 15 |
| js.script | 234 ms | 17 |
| net.body | 184 ms | 15 |
| frame | 94 ms | 25 |
| parse | 15 ms | 1 |
| style | 13 ms | 58 |
| text | 13 ms | 37 |
| layout | 4 ms | 58 |
| construct | 2 ms | 58 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 385 ms | 758 ms | timer |
| js.script | 190 ms | 424 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 185 ms | 429 ms | https://www.google.com/ |
| net.headers | 140 ms | 0 ms | https://www.google.com/ |
| js.turn | 128 ms | 619 ms | timer |
| net.headers | 94 ms | 245 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.body | 89 ms | 140 ms | https://www.google.com/ |
| net.headers | 53 ms | 240 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| js.turn | 52 ms | 1,176 ms | response |
| net.body | 47 ms | 842 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 41 ms | 801 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.headers | 38 ms | 245 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.script | 33 ms | 387 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.turn | 31 ms | 388 ms | https://www.google.com/ |
| net.headers | 31 ms | 634 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 424 ms |
| __matches | 641 | 29 ms |
| __query | 579 | 12 ms |
| __computed | 147 | 9 ms |
| __parent | 15209 | 8 ms |
| __root | 14560 | 7 ms |
| __getAttr | 10129 | 7 ms |
| __insert | 32 | 4 ms |
| __url | 219 | 1 ms |
| __setHtml | 10 | 1 ms |
| __rect | 93 | 1 ms |
| __setAttr | 190 | 1 ms |
| __tag | 866 | 1 ms |
| __connected | 631 | 0 ms |
| __kind | 497 | 0 ms |
| __setText | 2 | 0 ms |
| __namespace | 274 | 0 ms |
| __create | 36 | 0 ms |
| __getHtml | 67 | 0 ms |
| __removeAttr | 102 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,244 ms</summary>

6 requests, 986 KiB decoded, up to 3 at once; network busy 204 ms, summed 256 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| net.headers | 221 ms | 6 |
| js.turn | 205 ms | 43 |
| frame | 55 ms | 16 |
| js.script | 37 ms | 2 |
| net.body | 35 ms | 6 |
| text | 12 ms | 15 |
| parse | 9 ms | 1 |
| style | 2 ms | 30 |
| layout | 1 ms | 30 |
| construct | 1 ms | 28 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 138 ms | 3,164 ms | timer |
| net.headers | 60 ms | 0 ms | https://stringmanolo.qzz.io/ |
| net.headers | 51 ms | 3,164 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| js.turn | 37 ms | 124 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 37 ms | 124 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 34 ms | 70 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 32 ms | 101 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 31 ms | 70 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| net.body | 29 ms | 3,216 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| frame | 17 ms | 174 ms |  |
| js.turn | 16 ms | 3,306 ms | timer |
| net.headers | 13 ms | 101 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| text | 11 ms | 175 ms |  |
| parse | 9 ms | 60 ms | https://stringmanolo.qzz.io/ |
| js.turn | 8 ms | 165 ms | timer |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 134 ms |
| __matches | 61 | 1 ms |
| __setAttr | 258 | 1 ms |
| __cookieSet | 5 | 1 ms |
| __getAttr | 529 | 0 ms |
| __query | 74 | 0 ms |
| __root | 516 | 0 ms |
| __url | 84 | 0 ms |
| __insert | 97 | 0 ms |
| __setText | 55 | 0 ms |
| __tag | 400 | 0 ms |
| __create | 96 | 0 ms |
| __parent | 259 | 0 ms |
| __kind | 173 | 0 ms |
| __children | 110 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __connected | 103 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |
| __text | 8 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 235 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 84 ms, summed 89 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 4,376 ms | 483 |
| js.script | 183 ms | 4 |
| net.headers | 84 ms | 18 |
| frame | 26 ms | 7 |
| parse | 10 ms | 1 |
| text | 8 ms | 13 |
| net.body | 6 ms | 18 |
| style | 3 ms | 20 |
| construct | 2 ms | 20 |
| layout | 1 ms | 20 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 4,121 ms | 261 ms | __deliver |
| js.script | 182 ms | 52 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 174 ms | 52 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 16 ms | 0 ms | https://stringmanolo.github.io/KyaniteChat |
| parse | 10 ms | 17 ms | https://stringmanolo.github.io/KyaniteChat/ |
| net.headers | 8 ms | 227 ms | https://stringmanolo.github.io/KyaniteChat/modules/crypto.worker.js |
| frame | 7 ms | 30 ms |  |
| net.headers | 7 ms | 217 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| frame | 5 ms | 236 ms |  |
| net.headers | 4 ms | 103 ms | https://stringmanolo.github.io/KyaniteChat/admin.js |
| net.headers | 4 ms | 56 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |
| net.headers | 4 ms | 90 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |
| frame | 4 ms | 0 ms |  |
| net.headers | 4 ms | 111 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-nostr.js |
| js.turn | 4 ms | 4,392 ms | message of a worker |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 8,244 ms |
| __matches | 1950 | 92 ms |
| __query | 21384 | 78 ms |
| __getAttr | 39084 | 31 ms |
| __root | 8024 | 9 ms |
| __getText | 9995 | 9 ms |
| __computed | 1 | 5 ms |
| __rect | 9 | 3 ms |
| __parent | 1947 | 1 ms |
| __setText | 349 | 1 ms |
| __setHtml | 25 | 1 ms |
| __children | 911 | 1 ms |
| __crypto | 15 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __tag | 867 | 1 ms |
| __setAttr | 210 | 0 ms |
| __wasmSpan | 422 | 0 ms |
| __kind | 745 | 0 ms |
| __setValue | 3 | 0 ms |
| __insert | 150 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 4,294 ms</summary>

73 requests, 7,168 KiB decoded, up to 40 at once; network busy 2,535 ms, summed 6,184 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| net.headers | 5,596 ms | 73 |
| js.turn | 4,917 ms | 1776 |
| frame | 2,667 ms | 1190 |
| js.script | 1,164 ms | 23 |
| net.body | 588 ms | 73 |
| style | 107 ms | 2384 |
| text | 92 ms | 1182 |
| layout | 87 ms | 2384 |
| construct | 33 ms | 2384 |
| parse | 17 ms | 1 |
| media.decode.video | 6 ms | 2 |
| media.decode.audio | 0 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,142 ms | 3,310 ms | timer |
| js.turn | 878 ms | 2,422 ms | response |
| js.turn | 716 ms | 365 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 716 ms | 365 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 560 ms | 3,315 ms | https://sonar.viously.com/1559190492791/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 520 ms | 533 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 480 ms | 2,808 ms | https://cdn.viously.com/js/sdk/boot.js |
| js.turn | 366 ms | 4,457 ms | timer |
| js.turn | 297 ms | 1,366 ms | __loaded |
| net.body | 275 ms | 3,874 ms | https://sonar.viously.com/1559190492791/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 160 ms | 202 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 160 ms | 202 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| net.body | 126 ms | 174 ms | https://www.w3schools.com/html/mov_bbb.mp4 |
| net.headers | 120 ms | 100 ms | https://www.w3schools.com/lib/fonts/W3HomeSSans-400.woff2 |
| net.headers | 119 ms | 100 ms | https://www.w3schools.com/lib/fonts/source-sans-pro-v14-latin-600.woff2 |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 2,630 ms |
| __matches | 4641 | 1,688 ms |
| __query | 5093 | 878 ms |
| __root | 188672 | 100 ms |
| __child | 151581 | 84 ms |
| __parent | 155945 | 76 ms |
| __sibling | 128552 | 75 ms |
| __rect | 383 | 70 ms |
| __tag | 72338 | 42 ms |
| __namespace | 63030 | 41 ms |
| __children | 5607 | 34 ms |
| __getAttr | 22932 | 18 ms |
| __url | 2585 | 8 ms |
| __setAttr | 3755 | 6 ms |
| __setHtml | 227 | 6 ms |
| __kind | 9508 | 5 ms |
| __attrNames | 4248 | 5 ms |
| __create | 2829 | 4 ms |
| __insert | 220 | 2 ms |
| __base | 2118 | 1 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 9,619 ms</summary>

198 requests, 27,600 KiB decoded, up to 77 at once; network busy 1,643 ms, summed 13,614 ms; protocols {'HTTP/2.0': 198}.

| step | total | times |
|---|---|---|
| net.headers | 12,209 ms | 198 |
| js.turn | 10,353 ms | 903 |
| js.script | 1,525 ms | 47 |
| net.body | 1,405 ms | 198 |
| frame | 1,184 ms | 229 |
| text | 151 ms | 463 |
| style | 130 ms | 1013 |
| layout | 103 ms | 1013 |
| construct | 37 ms | 1013 |
| parse | 12 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 2,035 ms | 4,152 ms | timer |
| js.turn | 1,258 ms | 6,268 ms | timer |
| js.script | 1,010 ms | 1,589 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 1,006 ms | 1,594 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 891 ms | 3,244 ms | timer |
| net.body | 581 ms | 205 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 543 ms | 9,813 ms | response |
| js.turn | 499 ms | 7,703 ms | response |
| net.headers | 360 ms | 799 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.script | 283 ms | 1,213 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 281 ms | 9,386 ms | timer |
| js.turn | 274 ms | 1,222 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 269 ms | 2,735 ms | timer |
| net.headers | 205 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 151 ms | 7,547 ms | timer |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 17557 | 3,911 ms |
| __query | 6753 | 2,029 ms |
| __runScript | 9 | 1,166 ms |
| __parent | 681312 | 386 ms |
| __root | 712385 | 358 ms |
| __rect | 1731 | 232 ms |
| __tag | 75636 | 55 ms |
| __getAttr | 52873 | 46 ms |
| __setAttr | 9497 | 41 ms |
| __namespace | 42622 | 31 ms |
| __computed | 551 | 28 ms |
| __sibling | 33703 | 26 ms |
| __insert | 6907 | 25 ms |
| __child | 17836 | 23 ms |
| __setHtml | 307 | 18 ms |
| __connected | 23101 | 15 ms |
| __create | 3501 | 12 ms |
| __kind | 12381 | 8 ms |
| __utf8Decode | 269 | 7 ms |
| __removeAttr | 3450 | 6 ms |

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
| w3schools-video | 1 | 1 | 148 | 194 |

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
| example | 181 ms | 181 ms | 83 ms | 86 ms | 117% slower than Chromium | 111% slower than Firefox | ok |
| github | 96 ms | 3,500 ms | 1,070 ms | 1,160 ms | 227% slower than Chromium | 202% slower than Firefox | ok |
| duckduckgo | 107 ms | 900 ms | 522 ms | 617 ms | 72% slower than Chromium | 46% slower than Firefox | ok |
| google | 199 ms | 1,443 ms | 1,360 ms | 1,449 ms | 6% slower than Chromium | 0% faster than Firefox | ok |
| stringmanolo | 109 ms | 3,302 ms | 3,391 ms | 3,538 ms | 3% faster than Chromium | 7% faster than Firefox | ok |
| kyanitechat | 113 ms | 486 ms | 696 ms | 569 ms | 43% faster than Chromium | 17% faster than Firefox | ok |
| w3schools-video | 151 ms | 5,802 ms | 43,150 ms | 44,644 ms | not comparable | not comparable | ok |
| youtube | 922 ms | 10,308 ms | 2,790 ms | 5,206 ms | 269% slower than Chromium | 98% slower than Firefox | ok |

### CSS, layout, JavaScript and DOM tests

Script tests use the time the page itself measured; the rest use load time.

| test (worst first) | Kyanite | Chromium | Firefox | vs Chromium | vs Firefox |
|---|---|---|---|---|---|
| dom-create | 481 ms | 7 ms | 8 ms | 6871% slower than Chromium | 5912% slower than Firefox |
| js-regex | 149 ms | 15 ms | 16 ms | 887% slower than Chromium | 831% slower than Firefox |
| dom-query | 166 ms | 19 ms | 15 ms | 774% slower than Chromium | 1007% slower than Firefox |
| js-loop | 540 ms | 95 ms | 41 ms | 468% slower than Chromium | 1217% slower than Firefox |
| js-json | 119 ms | 21 ms | 25 ms | 464% slower than Chromium | 376% slower than Firefox |
| css-opacity | 176 ms | 36 ms | 61 ms | 396% slower than Chromium | 188% slower than Firefox |
| js-array-sort | 135 ms | 34 ms | 10 ms | 291% slower than Chromium | 1250% slower than Firefox |
| js-calls | 13 ms | 4 ms | 2 ms | 210% slower than Chromium | 550% slower than Firefox |
| css-border-radius | 83 ms | 34 ms | 51 ms | 148% slower than Chromium | 64% slower than Firefox |
| css-transform | 81 ms | 33 ms | 59 ms | 145% slower than Chromium | 38% slower than Firefox |
| js-strings | 47 ms | 21 ms | 16 ms | 127% slower than Chromium | 194% slower than Firefox |
| layout-table | 71 ms | 33 ms | 58 ms | 117% slower than Chromium | 24% slower than Firefox |
| css-box-shadow | 65 ms | 31 ms | 62 ms | 107% slower than Chromium | 5% slower than Firefox |
| layout-grid | 64 ms | 35 ms | 55 ms | 86% slower than Chromium | 17% slower than Firefox |
| dom-style-reflow | 48 ms | 28 ms | 14 ms | 75% slower than Chromium | 243% slower than Firefox |
| css-text-shadow | 52 ms | 32 ms | 53 ms | 63% slower than Chromium | 1% faster than Firefox |
| layout-inline-block | 51 ms | 31 ms | 50 ms | 62% slower than Chromium | 1% slower than Firefox |
| layout-flex | 59 ms | 37 ms | 50 ms | 60% slower than Chromium | 17% slower than Firefox |
| css-selectors | 71 ms | 45 ms | 58 ms | 57% slower than Chromium | 24% slower than Firefox |
| css-position-sticky | 51 ms | 34 ms | 55 ms | 52% slower than Chromium | 8% faster than Firefox |
| css-gradient | 49 ms | 34 ms | 53 ms | 45% slower than Chromium | 8% faster than Firefox |
| layout-block | 49 ms | 36 ms | 56 ms | 36% slower than Chromium | 13% faster than Firefox |
| css-filter-blur | 51 ms | 38 ms | 59 ms | 32% slower than Chromium | 17% faster than Firefox |
| css-plain | 50 ms | 39 ms | 66 ms | 29% slower than Chromium | 31% faster than Firefox |

### Where Kyanite's time goes

`net.headers` includes DNS, connecting, TLS and the server's wait. `net.body` is the download including decompression. `js.turn` contains the time of `js.script`. Requests overlap, so sums can exceed the load time.

| step, all sites | total |
|---|---|
| net.headers | 33,444 ms |
| js.turn | 24,869 ms |
| frame | 9,594 ms |
| js.script | 7,377 ms |
| net.body | 3,849 ms |
| layout | 622 ms |
| style | 535 ms |
| text | 428 ms |
| construct | 202 ms |
| parse | 132 ms |
| media.decode.video | 5 ms |
| media.decode.audio | 0 ms |

<details><summary>example: 181 ms</summary>

2 requests, 2 KiB decoded, up to 1 at once; network busy 125 ms, summed 125 ms; protocols {'HTTP/2.0': 2}.

| step | total | times |
|---|---|---|
| net.headers | 125 ms | 2 |
| frame | 30 ms | 4 |
| text | 6 ms | 7 |
| construct | 3 ms | 9 |
| style | 2 ms | 9 |
| js.turn | 1 ms | 10 |
| parse | 1 ms | 1 |
| js.script | 1 ms | 1 |
| layout | 1 ms | 9 |
| net.body | 0 ms | 2 |

| slowest | took | started at | what |
|---|---|---|---|
| net.headers | 114 ms | 0 ms | https://example.com/ |
| frame | 14 ms | 166 ms |  |
| net.headers | 11 ms | 117 ms | https://example.com/s.js |
| frame | 7 ms | 181 ms |  |
| frame | 6 ms | 189 ms |  |
| text | 5 ms | 168 ms |  |
| construct | 3 ms | 6 ms |  |
| frame | 3 ms | 17 ms |  |
| text | 1 ms | 8 ms |  |
| style | 1 ms | -4 ms |  |
| parse | 1 ms | 115 ms | https://example.com/ |
| js.script | 1 ms | 166 ms | https://example.com/s.js |
| js.turn | 1 ms | 166 ms | https://example.com/ |
| style | 0 ms | 5 ms |  |
| layout | 0 ms | -3 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __setHtml | 2 | 0 ms |
| __matches | 9 | 0 ms |
| __insert | 9 | 0 ms |
| __root | 35 | 0 ms |
| __query | 11 | 0 ms |
| __tag | 36 | 0 ms |
| __kind | 15 | 0 ms |
| __create | 2 | 0 ms |
| __children | 5 | 0 ms |
| __sibling | 6 | 0 ms |
| __connected | 9 | 0 ms |
| __setAttr | 1 | 0 ms |
| __document | 1 | 0 ms |
| __child | 3 | 0 ms |
| __parent | 6 | 0 ms |
| __getAttr | 1 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>github: 3,500 ms</summary>

108 requests, 7,776 KiB decoded, up to 35 at once; network busy 701 ms, summed 3,512 ms; protocols {'HTTP/2.0': 108}.

| step | total | times |
|---|---|---|
| js.turn | 3,050 ms | 144 |
| net.headers | 2,891 ms | 108 |
| js.script | 1,047 ms | 6 |
| net.body | 621 ms | 108 |
| frame | 386 ms | 56 |
| style | 55 ms | 99 |
| layout | 26 ms | 99 |
| text | 17 ms | 38 |
| parse | 14 ms | 1 |
| construct | 11 ms | 99 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 947 ms | 1,969 ms | timer |
| js.turn | 574 ms | 697 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.script | 574 ms | 697 ms | https://github.githubassets.com/assets/code-view-c85495ffab213afc.js |
| js.turn | 570 ms | 1,363 ms | timer |
| js.turn | 415 ms | 224 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.script | 415 ms | 224 ms | https://github.githubassets.com/assets/core-ecc944df721024a4.js |
| js.turn | 160 ms | 2,953 ms | timer |
| net.headers | 85 ms | 69 ms | https://github.githubassets.com/assets/primer-tailwind-compatible-09ca927096c4fa66.css |
| net.headers | 84 ms | 68 ms | https://github.githubassets.com/assets/light-8a97673f00e497fa.css |
| net.headers | 80 ms | 69 ms | https://github.githubassets.com/assets/dark-501a487bcb1eb636.css |
| net.headers | 80 ms | 73 ms | https://github.githubassets.com/assets/copilot-200a1ebea10c78ed.webp |
| net.headers | 79 ms | 69 ms | https://github.githubassets.com/assets/primer-primitives-83ab4ca727f90dd3.css |
| net.headers | 78 ms | 77 ms | https://avatars.githubusercontent.com/u/56775178?s=60&v=4 |
| net.headers | 77 ms | 75 ms | https://github.githubassets.com/assets/81758.7390f6bcb74958e3.module.css |
| net.headers | 76 ms | 70 ms | https://github.githubassets.com/assets/global-772ec94cbdca0037.css |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 9179 | 617 ms |
| __parent | 566431 | 475 ms |
| __root | 591336 | 472 ms |
| __query | 733 | 55 ms |
| __tag | 8556 | 10 ms |
| __getAttr | 7227 | 10 ms |
| __cookieSet | 3 | 8 ms |
| __setAttr | 2097 | 7 ms |
| __insert | 796 | 4 ms |
| __kind | 3036 | 3 ms |
| __create | 748 | 2 ms |
| __url | 261 | 2 ms |
| __connected | 1685 | 2 ms |
| __rect | 74 | 2 ms |
| __namespace | 948 | 1 ms |
| __setHtml | 16 | 1 ms |
| __computed | 4 | 1 ms |
| __child | 694 | 1 ms |
| __sibling | 621 | 1 ms |
| __setText | 128 | 1 ms |

missing APIs the scripts mention: none

</details>

<details><summary>duckduckgo: 900 ms</summary>

74 requests, 3,501 KiB decoded, up to 26 at once; network busy 121 ms, summed 599 ms; protocols {'HTTP/2.0': 74}.

| step | total | times |
|---|---|---|
| frame | 3,515 ms | 239 |
| js.turn | 1,180 ms | 635 |
| net.headers | 567 ms | 74 |
| js.script | 145 ms | 35 |
| style | 89 ms | 483 |
| layout | 75 ms | 483 |
| net.body | 32 ms | 74 |
| construct | 22 ms | 483 |
| text | 14 ms | 149 |
| parse | 10 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 388 ms | 479 ms | timer |
| js.turn | 155 ms | 1,653 ms | timer |
| js.turn | 154 ms | 300 ms | timer |
| net.headers | 60 ms | 0 ms | https://duckduckgo.com/ |
| frame | 51 ms | 872 ms |  |
| js.script | 35 ms | 153 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/20bfg_ybcowxw.js |
| js.turn | 34 ms | 154 ms | https://duckduckgo.com/ |
| frame | 26 ms | 78 ms |  |
| frame | 21 ms | 278 ms |  |
| frame | 20 ms | 459 ms |  |
| js.turn | 20 ms | 1,274 ms | timer |
| frame | 19 ms | 4,714 ms |  |
| frame | 16 ms | 4,752 ms |  |
| net.headers | 16 ms | 73 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2tjqqzyhfma-a.js |
| net.headers | 16 ms | 73 ms | https://duckduckgo.com/static-pages/home-desktop/_next/static/chunks/2okbg92wcq8hn.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 4188 | 494 ms |
| __query | 4318 | 234 ms |
| __runScript | 4 | 55 ms |
| __setAttr | 5142 | 34 ms |
| __root | 25510 | 33 ms |
| __parent | 14463 | 14 ms |
| __getAttr | 6027 | 12 ms |
| __tag | 7205 | 8 ms |
| __insert | 1693 | 5 ms |
| __create | 1666 | 4 ms |
| __url | 713 | 3 ms |
| __kind | 2287 | 2 ms |
| __connected | 1737 | 2 ms |
| __namespace | 1143 | 1 ms |
| __computed | 24 | 1 ms |
| __rect | 18 | 1 ms |
| __outer | 318 | 1 ms |
| __text | 201 | 0 ms |
| __child | 283 | 0 ms |
| __remove | 39 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>google: 1,443 ms</summary>

15 requests, 3,866 KiB decoded, up to 7 at once; network busy 549 ms, summed 923 ms; protocols {'HTTP/2.0': 15}.

| step | total | times |
|---|---|---|
| js.turn | 1,059 ms | 80 |
| net.headers | 780 ms | 15 |
| js.script | 343 ms | 17 |
| net.body | 143 ms | 15 |
| frame | 113 ms | 26 |
| style | 18 ms | 62 |
| parse | 9 ms | 1 |
| layout | 7 ms | 62 |
| text | 4 ms | 32 |
| construct | 4 ms | 62 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 452 ms | 884 ms | timer |
| js.script | 280 ms | 420 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| js.turn | 276 ms | 423 ms | https://www.google.com/ |
| net.headers | 165 ms | 0 ms | https://www.google.com/ |
| js.turn | 164 ms | 706 ms | timer |
| net.headers | 140 ms | 184 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/am=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA |
| net.headers | 73 ms | 179 ms | https://fonts.gstatic.com/l/font?kit=Yq6P-KqIXTD0t4D9z1ESnKM3-HpFabt0B9NCbApLdGkN-Le66x_YHo73OOwmFCzY9mNlm3ynx |
| js.turn | 70 ms | 1,375 ms | response |
| net.headers | 60 ms | 179 ms | https://fonts.gstatic.com/s/googlesans/v29/4UaGrENHsxJlGDuGo1OIlL3Owp4.woff2 |
| net.headers | 57 ms | 177 ms | https://www.gstatic.com/og/_/ss/k=og.asy.j2eylnCa2Lw.L.F4.O/m=ll_tdm,adcgm3,ll_fw,abld/excm=/d=1/ed=1/ct=zgms/ |
| net.headers | 51 ms | 184 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.script | 47 ms | 367 ms | https://www.gstatic.com/og/_/js/k=og.asy.en_US.GGP6UZC4ddk.2019.O/rt=j/m=_ac,_awd,ada,lldp,qads,abld/exm=/d=1/ |
| js.turn | 46 ms | 368 ms | https://www.google.com/ |
| net.headers | 45 ms | 948 ms | https://www.google.com/xjs/_/js/k=xjs.hd.en.3czMdwt0UWY.2023.O/ck=xjs.hd.XDYTkIvHWIY.L.F4.O/am=AAAQAAAAAAAAAAA |
| net.body | 43 ms | 252 ms | https://fonts.gstatic.com/l/font?kit=Yq6P-KqIXTD0t4D9z1ESnKM3-HpFabt0B9NCbApLdGkN-Le66x_YHo73OOwmFCzY9mNlm3ynx |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 7 | 342 ms |
| __matches | 805 | 24 ms |
| __parent | 20613 | 18 ms |
| __root | 19653 | 17 ms |
| __getAttr | 11690 | 15 ms |
| __computed | 173 | 13 ms |
| __query | 572 | 12 ms |
| __insert | 31 | 4 ms |
| __rect | 103 | 3 ms |
| __setAttr | 180 | 1 ms |
| __url | 204 | 1 ms |
| __setHtml | 9 | 1 ms |
| __tag | 760 | 1 ms |
| __connected | 814 | 1 ms |
| __kind | 449 | 0 ms |
| __namespace | 220 | 0 ms |
| __setText | 2 | 0 ms |
| __removeAttr | 96 | 0 ms |
| __create | 35 | 0 ms |
| __getHtml | 56 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>stringmanolo: 3,302 ms</summary>

6 requests, 985 KiB decoded, up to 3 at once; network busy 373 ms, summed 425 ms; protocols {'HTTP/2.0': 6}.

| step | total | times |
|---|---|---|
| net.headers | 382 ms | 6 |
| js.turn | 275 ms | 43 |
| frame | 72 ms | 15 |
| js.script | 55 ms | 2 |
| net.body | 44 ms | 6 |
| text | 4 ms | 18 |
| construct | 4 ms | 27 |
| style | 3 ms | 29 |
| layout | 2 ms | 29 |
| parse | 1 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 168 ms | 3,216 ms | timer |
| net.headers | 164 ms | 124 ms | https://stringmanolo.qzz.io/fonts/oxygen-700.woff2 |
| net.headers | 100 ms | 0 ms | https://stringmanolo.qzz.io/ |
| js.turn | 55 ms | 161 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| js.script | 55 ms | 161 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 54 ms | 3,216 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| net.body | 32 ms | 3,270 ms | https://www.googletagmanager.com/gtag/js?id=G-30E9FN6L5S |
| js.turn | 28 ms | 3,390 ms | timer |
| net.headers | 26 ms | 102 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| net.headers | 22 ms | 101 ms | https://stringmanolo.qzz.io/assets/index-BylFwVmX.css |
| js.turn | 16 ms | 220 ms | timer |
| net.headers | 15 ms | 124 ms | https://stringmanolo.qzz.io/fonts/oxygen-regular.woff2 |
| frame | 12 ms | 236 ms |  |
| net.body | 11 ms | 128 ms | https://stringmanolo.qzz.io/assets/index-CtL5pFWs.js |
| frame | 10 ms | 289 ms |  |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 1 | 171 ms |
| __cookieSet | 5 | 2 ms |
| __setAttr | 258 | 2 ms |
| __matches | 59 | 1 ms |
| __getAttr | 529 | 1 ms |
| __root | 510 | 1 ms |
| __setText | 55 | 1 ms |
| __query | 72 | 0 ms |
| __url | 84 | 0 ms |
| __insert | 97 | 0 ms |
| __tag | 400 | 0 ms |
| __create | 96 | 0 ms |
| __parent | 259 | 0 ms |
| __kind | 173 | 0 ms |
| __children | 110 | 0 ms |
| __cookieGet | 15 | 0 ms |
| __connected | 103 | 0 ms |
| __template | 3 | 0 ms |
| __child | 52 | 0 ms |
| __namespace | 19 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>kyanitechat: 486 ms</summary>

18 requests, 1,234 KiB decoded, up to 3 at once; network busy 271 ms, summed 291 ms; protocols {'HTTP/2.0': 18}.

| step | total | times |
|---|---|---|
| js.turn | 434 ms | 435 |
| js.script | 339 ms | 4 |
| net.headers | 272 ms | 18 |
| frame | 25 ms | 5 |
| net.body | 20 ms | 18 |
| text | 4 ms | 8 |
| construct | 4 ms | 11 |
| style | 3 ms | 11 |
| parse | 3 ms | 1 |
| layout | 2 ms | 11 |

| slowest | took | started at | what |
|---|---|---|---|
| js.script | 337 ms | 147 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| js.turn | 329 ms | 147 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 102 ms | 2 ms | https://stringmanolo.github.io/KyaniteChat |
| net.headers | 24 ms | 206 ms | https://stringmanolo.github.io/KyaniteChat/modules/identity.js |
| net.headers | 14 ms | 234 ms | https://stringmanolo.github.io/KyaniteChat/presets.js |
| net.headers | 13 ms | 107 ms | https://stringmanolo.github.io/KyaniteChat/invite.js |
| net.headers | 10 ms | 107 ms | https://stringmanolo.github.io/KyaniteChat/app.js |
| net.headers | 10 ms | 462 ms | https://stringmanolo.github.io/KyaniteChat/wallpaper.jpg |
| net.headers | 9 ms | 104 ms | https://stringmanolo.github.io/KyaniteChat/desktop.css |
| net.headers | 9 ms | 250 ms | https://stringmanolo.github.io/KyaniteChat/modules/onion-transport.js |
| net.headers | 9 ms | 153 ms | https://stringmanolo.github.io/KyaniteChat/modules/session.js |
| net.headers | 9 ms | 186 ms | https://stringmanolo.github.io/KyaniteChat/strings.js |
| net.headers | 9 ms | 300 ms | https://stringmanolo.github.io/KyaniteChat/modules/trystero-mqtt.js |
| frame | 9 ms | 488 ms |  |
| net.headers | 9 ms | 270 ms | https://stringmanolo.github.io/KyaniteChat/admin.js |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __wasmCall | 421 | 13,740 ms |
| __query | 20160 | 119 ms |
| __matches | 1839 | 102 ms |
| __getAttr | 36864 | 66 ms |
| __getText | 9440 | 17 ms |
| __root | 7679 | 14 ms |
| __rect | 8 | 3 ms |
| __computed | 1 | 2 ms |
| __parent | 1939 | 2 ms |
| __setText | 348 | 2 ms |
| __children | 903 | 1 ms |
| __setHtml | 23 | 1 ms |
| __tag | 859 | 1 ms |
| __crypto | 15 | 1 ms |
| __wasmSpan | 422 | 1 ms |
| __setAttr | 210 | 1 ms |
| __kind | 738 | 1 ms |
| __wasmCompile | 3 | 1 ms |
| __insert | 150 | 0 ms |
| __create | 149 | 0 ms |

missing APIs the scripts mention: none

</details>

<details><summary>w3schools-video: 5,802 ms</summary>

73 requests, 7,133 KiB decoded, up to 39 at once; network busy 3,102 ms, summed 5,105 ms; protocols {'HTTP/2.0': 73}.

| step | total | times |
|---|---|---|
| js.turn | 6,098 ms | 1433 |
| net.headers | 4,465 ms | 73 |
| frame | 2,917 ms | 928 |
| js.script | 1,527 ms | 23 |
| net.body | 640 ms | 73 |
| layout | 98 ms | 1863 |
| style | 95 ms | 1863 |
| construct | 23 ms | 1863 |
| text | 19 ms | 176 |
| parse | 12 ms | 1 |
| media.decode.video | 5 ms | 2 |
| media.decode.audio | 0 ms | 14 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 1,554 ms | 4,514 ms | timer |
| js.turn | 1,287 ms | 3,216 ms | response |
| js.turn | 972 ms | 434 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 972 ms | 434 ms | https://www.w3schools.com/html/html5_video.asp#inline-5 |
| net.headers | 704 ms | 4,518 ms | https://sonar.viously.com/7099485899009/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| net.headers | 650 ms | 665 ms | https://sync.sparteo.com/crossfire.js |
| net.headers | 642 ms | 3,845 ms | https://cdn.viously.com/js/sdk/boot.js |
| js.turn | 632 ms | 6,074 ms | timer |
| js.turn | 398 ms | 1,729 ms | __loaded |
| net.body | 385 ms | 5,223 ms | https://sonar.viously.com/7099485899009/js?w=https%3A%2F%2Fwww.w3schools.com%2Fhtml%2Fhtml5_video.asp&c=https% |
| js.turn | 229 ms | 202 ms | https://www.w3schools.com/html/html5_video.asp |
| js.script | 229 ms | 202 ms | https://static.fastcmp.com/fast-cmp-stub.js |
| net.headers | 158 ms | 5,630 ms | https://cdn.viously.com/js/sdk/meta.js |
| js.script | 129 ms | 1,588 ms | https://www.w3schools.com/lib/w3schools_footer.v1.0.2.js |
| js.turn | 129 ms | 1,588 ms | https://www.w3schools.com/html/html5_video.asp |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __runScript | 16 | 3,431 ms |
| __matches | 3133 | 993 ms |
| __query | 3585 | 521 ms |
| __root | 184148 | 160 ms |
| __child | 151581 | 142 ms |
| __parent | 155945 | 130 ms |
| __sibling | 128552 | 126 ms |
| __tag | 70626 | 72 ms |
| __namespace | 63030 | 69 ms |
| __children | 5607 | 60 ms |
| __getAttr | 21648 | 31 ms |
| __rect | 376 | 28 ms |
| __utf8Decode | 6 | 19 ms |
| __url | 2585 | 12 ms |
| __setHtml | 227 | 9 ms |
| __setAttr | 2899 | 9 ms |
| __attrNames | 4248 | 8 ms |
| __kind | 8652 | 7 ms |
| __create | 1973 | 4 ms |
| __insert | 220 | 3 ms |

missing APIs the scripts mention: document.createElement('div').showPopover

</details>

<details><summary>youtube: 10,308 ms</summary>

197 requests, 27,625 KiB decoded, up to 116 at once; network busy 1,907 ms, summed 26,145 ms; protocols {'HTTP/2.0': 197}.

| step | total | times |
|---|---|---|
| net.headers | 23,812 ms | 197 |
| js.turn | 11,062 ms | 898 |
| net.body | 2,333 ms | 197 |
| js.script | 2,220 ms | 47 |
| frame | 1,508 ms | 190 |
| style | 183 ms | 938 |
| layout | 153 ms | 939 |
| construct | 42 ms | 939 |
| text | 23 ms | 300 |
| parse | 5 ms | 1 |

| slowest | took | started at | what |
|---|---|---|---|
| js.turn | 2,216 ms | 4,494 ms | timer |
| js.script | 1,304 ms | 1,699 ms | https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.7y4BxdKEazE.2021.O/am=AAAAA |
| js.turn | 1,300 ms | 1,703 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 1,093 ms | 6,813 ms | timer |
| js.turn | 756 ms | 3,715 ms | timer |
| net.body | 523 ms | 312 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| js.turn | 516 ms | 10,592 ms | response |
| js.script | 398 ms | 986 ms | https://www.youtube.com/s/player/e03ac44d/player_es6_tcl.vflset/en_US/base.js |
| js.turn | 394 ms | 8,181 ms | response |
| js.turn | 391 ms | 994 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| net.headers | 311 ms | 0 ms | https://youtube.com/watch?v=Q340lUPsjqk |
| js.script | 296 ms | 1,385 ms | https://www.youtube.com/watch?v=Q340lUPsjqk#inline-22 |
| js.turn | 295 ms | 1,385 ms | https://www.youtube.com/watch?v=Q340lUPsjqk |
| net.headers | 295 ms | 838 ms | https://accounts.google.com/ServiceLogin?service=youtube&uilel=3&passive=true&continue=https%3A%2F%2Fwww.youtu |
| js.turn | 286 ms | 10,101 ms | timer |

| DOM call (separate, slower run) | times | took |
|---|---|---|
| __matches | 17203 | 1,953 ms |
| __query | 6446 | 1,429 ms |
| __runScript | 9 | 1,278 ms |
| __parent | 667338 | 572 ms |
| __root | 697492 | 565 ms |
| __rect | 1585 | 118 ms |
| __tag | 72110 | 83 ms |
| __getAttr | 50405 | 74 ms |
| __namespace | 40148 | 48 ms |
| __setAttr | 9012 | 46 ms |
| __sibling | 33448 | 34 ms |
| __insert | 6713 | 29 ms |
| __connected | 22361 | 23 ms |
| __child | 17754 | 21 ms |
| __setHtml | 296 | 18 ms |
| __computed | 528 | 14 ms |
| __kind | 12129 | 12 ms |
| __create | 3372 | 11 ms |
| __cookieSet | 8 | 10 ms |
| __removeAttr | 3276 | 7 ms |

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
| w3schools-video | 2 | 2 | 252 | 163 |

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
gzip compress          55.9 ms      68 MB/s  result 427112 bytes
gzip decompress         7.1 ms     531 MB/s  result 3776065 bytes
brotli compress        67.3 ms      56 MB/s  result 277731 bytes
brotli decompress       3.3 ms    1149 MB/s  result 3776065 bytes
```

## Compression speed (codecs-linux)

The same decoder libraries the browser uses, on 4 MiB of HTML-like text. Requests are not compressed by any browser tested.

```
gzip compress          86.2 ms      44 MB/s  result 427112 bytes
gzip decompress         5.2 ms     729 MB/s  result 3776065 bytes
brotli compress        74.0 ms      51 MB/s  result 277731 bytes
brotli decompress       3.9 ms     967 MB/s  result 3776065 bytes
```

