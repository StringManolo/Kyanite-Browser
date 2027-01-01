- Make KyaniteChat work × (need to pass all tests, some failing)
- Make youtube work √ (need to test all user UI, videos already play, but slow perfomance atm)
- Make github work √
- Make duckduckgo work √
- Make google work 

- Add dev tools
- Add right click over links etc, (open in new tab, new window, copy, etc)

- Compile to x86_64

- Make Android version of the browser (Add a new default UI for Android. Add desktop mode that swaps to the 1:1 PC UI)
- Make Windows version of the browser
- Make terminal version of the browser
- Make webview version of the browser

- Language support for Chinesse and Russ

- Add default webpage for all browsers

- Add autoupdates (opt-out) to fast patch security updates.
- Add a Warning about security of the browser



### Bugs

##### Visual
https://example.com Web is shown with a very weird overlay on top √ (fixed)
https://duckduckgo.com screen is flickering like crazy (epilepsia type visuals) √ (fixed)

##### Security
- Sandbox
- CSP no covering workers and inpage styles
- Add hardcoded list of HSTS (probably better from releases)

##### Functionality
- Hard focus on improving video performance. For KyaniteAndroid we might have to run the browser outside of proot and tunnel with sockets. (This is to allow apps like youtube to work fine in old cheap smartphones. We might also need for enforce gpu usage somehow. Could also add a full live video decoding that allows to reproduce the videos y lower quality  higher compression, lower memory, skipping frames, and in its own process)  

- Improve cache a lot. Abuse cache way more than common browsers for lighting fast loading

- Multiple treads for performance.

##### Other

- Test most popular webpages (add automation tests per site, so when a site breaks we catch it right away)
