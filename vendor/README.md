`parley` is parley 0.14.0 (Apache-2.0 OR MIT) with one change in `src/shape/mod.rs`:
for emoji clusters the emoji font is tried before the fonts of the page.

`blitz-dom` is blitz-dom 0.3.0-beta.8 (Apache-2.0 OR MIT) with these changes:
- `src/node/node.rs`: what `overflow` cuts off cannot be clicked.
- `src/events/keyboard.rs`: Enter in any field sends a form that has a submit
  button; Shift+Insert pastes.

`str0m-rust-crypto` is str0m-rust-crypto 0.7.0 (Apache-2.0 OR MIT) with one change:
the `rcgen` feature of `dimpl` is off, because it brings in aws-lc, which aborts
under proot on ARM. `crates/core/src/rtc.rs` makes the certificates with ring.

`rquickjs-sys` is rquickjs-sys 0.15.0 (MIT, with QuickJS-ng 0.18.0) with one
change in `quickjs/quickjs.c` (`js_inner_module_evaluation`, `js_evaluate_module`): importing a module
that had already run after a top-level `await` somewhere below it hung for ever.
Only the files that a Linux build reads are kept.

`taffy` is taffy 0.17.0 (MIT) with one change in `src/compute/flexbox.rs`: when a
row flex container is sized by its content, an item that clips its overflow
counts what it holds, not its `flex-basis`.
