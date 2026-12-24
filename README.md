# Kyanite Browser (prototype)

| Folder | What it is |
|---|---|
| `crates/core` | Headless core: addresses, network, downloads and tabs |
| `crates/desktop` | X11 window, rendered on the CPU only (Blitz) |
| `crates/js` | QuickJS (`rquickjs`) bound to the Blitz DOM |
| `packaging` | Icon and desktop entry |

    cargo run --release -p kyanite-browser -- example.com

## Usage

Address bar, tabs, back, forward, reload and scrollbars.
Shortcuts: Ctrl+T, Ctrl+W, Ctrl+R or F5, Alt+Left, Alt+Right.

## Runtime dependencies (Kyanite / Debian)

    kpkg add libxkbcommon-x11-0 libxkbcommon0 libx11-6 libx11-xcb1 libxcb1 libxcb-xkb1 libxext6 libxfixes3 libxi6 libxcursor1 libfontconfig1 fonts-dejavu-core ca-certificates

For Chinese, Japanese, Korean, flags and emoji (the CJK package is large):

    kpkg add fonts-noto-cjk fonts-noto-color-emoji

## Menu entry and icon

The window icon is built into the binary. To add the browser to the application menu:

    mkdir -p ~/.local/share/applications ~/.local/share/icons/hicolor/256x256/apps
    cp packaging/kyanite-browser.desktop ~/.local/share/applications/
    cp packaging/kyanite-browser.png ~/.local/share/icons/hicolor/256x256/apps/

The desktop entry expects `kyanite-browser` to be in your `PATH`.

## Downloads

Anything that is not a page is saved to `~/Downloads` (or `XDG_DOWNLOAD_DIR`) without overwriting.

## JavaScript

Classic scripts and ES modules (`import`, `import()`), scripts added at run time, a DOM
large enough for React 18, events with capture and bubbling, timers, `URL`, `fetch` and
`XMLHttpRequest` (other origins only when they allow it, without cookies), and history.
Cookies set by scripts last as long as the page and storage is kept in memory only.

Missing: iframes, canvas, custom elements, workers, WebSocket, mutation observers,
CORS preflight and persistent storage. Sites such as YouTube or GitHub's dynamic parts
will not work. Script errors are written to the log with the code around the failing spot.

## If it closes or a page looks blank

The log is in `~/.kyanite-browser.log`. A small parent process writes it, so it
also says how the browser ended (signal or exit code) and, after an abort, where. To narrow the problem down, try one at a time:

    KYANITE_NO_JS=1 kyanite-browser github.com
    KYANITE_NO_RESOURCES=1 kyanite-browser github.com
    STYLO_THREADS=1 kyanite-browser github.com

Native backtrace: `kpkg add gdb`, then
`gdb -batch -ex run -ex bt --args kyanite-browser github.com`

## Pending

Bookmarks, Android and terminal.
