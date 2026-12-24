`parley` is parley 0.14.0 (Apache-2.0 OR MIT) with one change in `src/shape/mod.rs`:
for emoji clusters the emoji font is tried before the fonts of the page.

`blitz-dom` is blitz-dom 0.3.0-beta.8 (Apache-2.0 OR MIT) with two changes:
- `src/node/node.rs`: what `overflow` cuts off cannot be clicked.
- `src/events/keyboard.rs`: Enter in any field sends a form that has a submit
  button.
