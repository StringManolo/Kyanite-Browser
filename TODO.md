- Make KyaniteChat work
- Make youtibe work
- Make github work
- Make duckduckgo work
- Make google work

- Add dev tools
- Add right click over links etc, (open in new tab, new window, copy, etc)

- Compile to x86_64

- Make Android version of the browser
- Make terminal version of the browser

- Language support for Chinesse and Russ

- Add default webpage for all browsers

- Add autoupdates (opt-out) to fast patch security updates.
- Add a Warning about security of the browser



### Bugs

##### Visual
https://example.com Web is shown with a very weird overlay on top
https://duckduckgo.com screen is flickering like crazy (epilepsia type visuals)

##### Security

##### Functionality
- Crash logs (Panic) when resizing browser window and or scrolling viewing https://github.com/stringmanolo:
```text
kyanite-browser 0.6.1 aarch64
DISPLAY=:1 /dev/shm=true
creating the window
window created
loading https://github.com/stringmanolo
drawing the first frame
first frame drawn
parsing 192601 bytes from https://github.com/stringmanolo
resource https://github.githubassets.com/assets/light-8a97673f00e497fa.css
resource https://github.githubassets.com/assets/dark-501a487bcb1eb636.css
resource https://github.githubassets.com/assets/light_high_contrast-7a378cbb4cdfd17c.css
resource https://github.githubassets.com/assets/dark_high_contrast-a35cd2e5c78dec3e.css
resource https://github.githubassets.com/assets/primer-primitives-83ab4ca727f90dd3.css
resource https://github.githubassets.com/assets/34019.bd7879412e763660.module.css
resource https://github.githubassets.com/assets/primer-tailwind-compatible-09ca927096c4fa66.css
resource https://github.githubassets.com/assets/primer-react-brand-css.8a0eee65c81a9278.module.css
resource https://github.githubassets.com/assets/global-772ec94cbdca0037.css
resource https://github.githubassets.com/assets/github-ce3043acec3c407e.css
resource https://github.githubassets.com/assets/7207.110f44a664d3f8cb.module.css
document shown
resource https://github.githubassets.com/assets/tailwind-d68648b235857863.css
resource https://github.githubassets.com/assets/profile-09ec402469e3c2c7.css
resource https://github.githubassets.com/assets/platform-025c223913033b6d.webp
resource https://github.githubassets.com/assets/copilot-dark-16171b0d3080e70f.webp
resource https://github.githubassets.com/assets/platform-dark-5652b3fee35ced8b.webp
resource https://github.githubassets.com/assets/changelog-f3cfe2d3a6b4818b.webp
resource https://github.githubassets.com/assets/copilot-200a1ebea10c78ed.webp
resource https://github.githubassets.com/assets/insights-5301c89decd0c95b.css
resource https://github.githubassets.com/assets/changelog-dark-8aa733db00350e61.webp
resource https://github.com/StringManolo/StringManolo/raw/main/images/dark_messenger_screenshot.jpg
resource https://github.githubassets.com/assets/app-runtime.695b92c87f2eb9ce.module.css
resource https://github.githubassets.com/assets/universe-9af583553ea01049.webp
resource https://github.com/StringManolo/StringManolo/raw/main/images/invjsible_screenshot.jpg
resource https://github.githubassets.com/assets/primer-react-css.504a90865dc6e2e0.module.css
resource https://avatars.githubusercontent.com/u/56775178?s=64&v=4
resource https://github.com/StringManolo/StringManolo/raw/main/images/startpage_screenshot.jpg
resource https://github.githubassets.com/assets/react-core.909cf0d8da539007.module.css
resource https://avatars.githubusercontent.com/u/56775178?v=4
resource https://github.com/StringManolo/StringManolo/raw/main/images/kotlinapktemplate_screenshot.jpg
resource https://github.githubassets.com/assets/38963.3fa46f47cc7b4aee.module.css
resource https://github.githubassets.com/assets/pull-shark-bronze-a37accb528d1.png
resource https://github.com/StringManolo/StringManolo/raw/main/images/debianlivecd4android_screenshot.png
resource https://github.githubassets.com/assets/starstruck-silver-275c101223c0.png
resource https://github.com/StringManolo/StringManolo/raw/main/images/aiehnbot_screenshot.jpg
resource https://github.githubassets.com/assets/quickdraw-default-39c6aec8ff89.png
resource https://github.com/StringManolo/StringManolo/raw/main/images/sap_screenshot.jpg
resource https://github.githubassets.com/assets/yolo-default-be0bbff04951.png
resource https://github.com/StringManolo/StringManolo/raw/main/images/sss_screenshot.jpg
resource https://github.githubassets.com/assets/arctic-code-vault-contributor-default-df8d74122a06.png
resource https://github.com/StringManolo/StringManolo/raw/main/images/vulnera_screenshot.png
resource https://github.com/StringManolo/StringManolo/raw/main/images/selfcontrol_screenshot.jpg
resource https://avatars.githubusercontent.com/u/102009405?s=64&v=4
resource https://github.com/StringManolo/StringManolo/raw/main/images/tgbotsh_screenshot.png
resource https://github.com/StringManolo/StringManolo/raw/main/images/nbmxbsf_screenshot.jpg
resource https://camo.githubusercontent.com/b7f626b87c9c7cc286bbdcc337dc188ea523160f38e93bf915e6dddb3666253c/68747470733a2f2f696d672e736869656c64732e696f2f6769746875622f666f6c6c6f776572732f537472696e674d616e6f6c6f3f6c6162656c3d466f6c6c6f77657273267374796c653d736f6369616c
resource https://github.com/StringManolo/StringManolo/raw/main/images/ff_screenshot.jpg
resource https://github.com/StringManolo/StringManolo/raw/main/images/bugwriteups_screenshot.jpg
resource https://camo.githubusercontent.com/7330737ae669c0d349c66bf39c8220dc1b108a2cce826148499d9ec89ef44cfd/68747470733a2f2f696d672e736869656c64732e696f2f62616467652f53706f6e736f722d40537472696e674d616e6f6c6f2d6561346161613f7374796c653d666c61742d737175617265266c6f676f3d676974687562
resource https://camo.githubusercontent.com/594bf91ae683a3ed21ef605574265ed9413fc6984f345505dc6b55bcf821e2f2/68747470733a2f2f6b6f6d617265762e636f6d2f67687076632f3f757365726e616d653d537472696e674d616e6f6c6f26636f6c6f723d324133463336266c6162656c3d50726f66696c652b5669657773
resource https://avatars.githubusercontent.com/u/17832765?s=60&v=4
resource https://github.com/StringManolo/StringManolo/raw/main/images/header_github.png
resource https://github.com/StringManolo/StringManolo/raw/main/images/kyanite_screenshot.png
resource https://github.com/StringManolo/StringManolo/raw/main/images/kyaniteandroid_screenshot.png
resource https://avatars.githubusercontent.com/u/132848198?s=60&v=4
resource https://github.com/StringManolo/StringManolo/raw/main/images/CLIPI_transparent.png
resource https://github.com/StringManolo/StringManolo/raw/main/images/panther_screenshot_landscape.jpg
resource https://github.com/StringManolo/StringManolo/raw/main/images/soscw_screenshot.jpg
resource https://github.com/StringManolo/StringManolo/raw/main/images/th101.png
laying out 2 block table(s) as tables
module 1/3 (1070 bytes)
module 2/3 (461198 bytes)
import https://github.githubassets.com/assets/react-8fde0d8abb63d2b8.js
import https://github.githubassets.com/assets/wp-runtime-3476a009465cfb0d.js
import https://github.githubassets.com/assets/app-runtime-d84655e497fe6815.js
import https://github.githubassets.com/assets/react-core-276c90cc3fa2329f.js
import https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js
[js error] TypeError: cannot read property 'call' of undefined
    at <anonymous> (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:140:38858)
    at connectedCallback (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:218:2946)
    at apply (native)
    at safe (eval_script:33:69)
    at connect (eval_script:537:39)
    at define (eval_script:557:41)
    at define (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:218:2135)
    at 302416 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:218:5257)
    at call (native)
    at p (https://github.githubassets.com/assets/wp-runtime-3476a009465cfb0d.js:2:190)

[js error] TypeError: cannot read property 'call' of undefined
    at <anonymous> (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:140:38858)
    at connectedCallback (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:687)
    at apply (native)
    at safe (eval_script:33:69)
    at connect (eval_script:537:39)
    at define (eval_script:557:41)
    at 511455 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:4639)
    at call (native)
    at p (https://github.githubassets.com/assets/wp-runtime-3476a009465cfb0d.js:2:190)
    at 57935 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:36897)

[js error] TypeError: cannot read property 'call' of undefined
    at <anonymous> (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:140:38858)
    at connectedCallback (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:687)
    at apply (native)
    at safe (eval_script:33:69)
    at connect (eval_script:537:39)
    at define (eval_script:557:41)
    at 511455 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:4639)
    at call (native)
    at p (https://github.githubassets.com/assets/wp-runtime-3476a009465cfb0d.js:2:190)
    at 57935 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:36897)

[js error] TypeError: cannot read property 'call' of undefined
    at <anonymous> (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:140:38858)
    at connectedCallback (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:687)
    at apply (native)
    at safe (eval_script:33:69)
    at connect (eval_script:537:39)
    at define (eval_script:557:41)
    at 511455 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:4639)
    at call (native)
    at p (https://github.githubassets.com/assets/wp-runtime-3476a009465cfb0d.js:2:190)
    at 57935 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:36897)

[js error] TypeError: cannot read property 'call' of undefined
    at <anonymous> (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:140:38858)
    at connectedCallback (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:687)
    at apply (native)
    at safe (eval_script:33:69)
    at connect (eval_script:537:39)
    at define (eval_script:557:41)
    at 511455 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:4639)
    at call (native)
    at p (https://github.githubassets.com/assets/wp-runtime-3476a009465cfb0d.js:2:190)
    at 57935 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:36897)

[js error] TypeError: cannot read property 'call' of undefined
    at <anonymous> (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:140:38858)
    at connectedCallback (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:687)
    at apply (native)
    at safe (eval_script:33:69)
    at connect (eval_script:537:39)
    at define (eval_script:557:41)
    at 511455 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:4639)
    at call (native)
    at p (https://github.githubassets.com/assets/wp-runtime-3476a009465cfb0d.js:2:190)
    at 57935 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:36897)

[js error] TypeError: cannot read property 'call' of undefined
    at <anonymous> (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:140:38858)
    at connectedCallback (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:687)
    at apply (native)
    at safe (eval_script:33:69)
    at connect (eval_script:537:39)
    at define (eval_script:557:41)
    at 511455 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:4639)
    at call (native)
    at p (https://github.githubassets.com/assets/wp-runtime-3476a009465cfb0d.js:2:190)
    at 57935 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:36897)

[js error] TypeError: cannot read property 'call' of undefined
    at <anonymous> (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:140:38858)
    at connectedCallback (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:687)
    at apply (native)
    at safe (eval_script:33:69)
    at connect (eval_script:537:39)
    at define (eval_script:557:41)
    at 511455 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:4639)
    at call (native)
    at p (https://github.githubassets.com/assets/wp-runtime-3476a009465cfb0d.js:2:190)
    at 57935 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:139:36897)

[js error] https://github.githubassets.com/assets/core-fd2d5e6207800fa9.js: TypeError: not a function
    at 605092 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:242:31280)
    at call (native)
    at p (https://github.githubassets.com/assets/wp-runtime-3476a009465cfb0d.js:2:190)
    at 920514 (https://github.githubassets.com/assets/core-fd2d5e6207800fa9.js:31:74633)
    at call (native)
    at p (https://github.githubassets.com/assets/wp-runtime-3476a009465cfb0d.js:2:190)
    at r (https://github.githubassets.com/assets/core-fd2d5e6207800fa9.js:164:60625)
    at <anonymous> (https://github.githubassets.com/assets/core-fd2d5e6207800fa9.js:164:60861)

module 3/3 (20124 bytes)
[js error] https://github.githubassets.com/assets/profile-89ccbd2103b17b01.js: TypeError: not a function
    at 605092 (https://github.githubassets.com/assets/96683-4e0d0bbb3a2d927d.js:242:31280)
    at call (native)
    at p (https://github.githubassets.com/assets/wp-runtime-3476a009465cfb0d.js:2:190)
    at 920514 (https://github.githubassets.com/assets/core-fd2d5e6207800fa9.js:31:74633)
    at call (native)
    at p (https://github.githubassets.com/assets/wp-runtime-3476a009465cfb0d.js:2:190)
    at r (https://github.githubassets.com/assets/core-fd2d5e6207800fa9.js:164:60625)
    at <anonymous> (https://github.githubassets.com/assets/core-fd2d5e6207800fa9.js:164:60861)

resource https://github.githubassets.com/assets/light-8a97673f00e497fa.css
resource https://github.githubassets.com/assets/light_high_contrast-7a378cbb4cdfd17c.css
resource https://github.githubassets.com/assets/dark-501a487bcb1eb636.css
resource https://github.githubassets.com/assets/profile-09ec402469e3c2c7.css
resource https://github.githubassets.com/assets/insights-5301c89decd0c95b.css
resource https://github.githubassets.com/assets/app-runtime.695b92c87f2eb9ce.module.css
resource https://github.githubassets.com/assets/dark_high_contrast-a35cd2e5c78dec3e.css
resource https://github.githubassets.com/assets/primer-react-css.504a90865dc6e2e0.module.css
resource https://github.githubassets.com/assets/primer-react-brand-css.8a0eee65c81a9278.module.css
resource https://github.githubassets.com/assets/7207.110f44a664d3f8cb.module.css
resource https://github.githubassets.com/assets/react-core.909cf0d8da539007.module.css
resource https://github.githubassets.com/assets/38963.3fa46f47cc7b4aee.module.css
resource https://github.githubassets.com/assets/34019.bd7879412e763660.module.css
resource https://github.githubassets.com/assets/github-ce3043acec3c407e.css
resource https://github.githubassets.com/assets/tailwind-d68648b235857863.css
resource https://github.githubassets.com/assets/primer-primitives-83ab4ca727f90dd3.css
resource https://github.githubassets.com/assets/primer-tailwind-compatible-09ca927096c4fa66.css
resource https://github.githubassets.com/assets/global-772ec94cbdca0037.css
PANIC panicked at vendor/blitz-dom/src/node/node.rs:1874:27:
called `Option::unwrap()` on a `None` value
   0: <unknown>
   1: <unknown>
   2: <unknown>
   3: <unknown>
   4: <unknown>
   5: <unknown>
   6: <unknown>
   7: <unknown>
   8: <unknown>
   9: <unknown>
  10: <unknown>
  11: <unknown>
  12: <unknown>
  13: <unknown>
  14: <unknown>
  15: <unknown>
  16: <unknown>
  17: <unknown>
  18: <unknown>
  19: <unknown>
  20: <unknown>
  21: <unknown>
  22: <unknown>
  23: <unknown>
  24: <unknown>
  25: <unknown>
  26: <unknown>
  27: <unknown>
  28: <unknown>
  29: <unknown>
  30: <unknown>
  31: <unknown>
  32: <unknown>
  33: <unknown>
  34: <unknown>
  35: <unknown>
  36: <unknown>
  37: <unknown>
  38: <unknown>
  39: __libc_start_main
  40: <unknown>

kyanite-browser stopped: exit code 101
```


##### Other
