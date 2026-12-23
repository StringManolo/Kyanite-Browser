# Kyanite Browser (prototipo)

| Carpeta | Qué es |
|---|---|
| `crates/core` | Núcleo sin interfaz: direcciones, descarga y documento (Blitz) |
| `crates/desktop` | Ventana X11 pintada solo con CPU |
| `crates/js` | QuickJS (`rquickjs`) unido al DOM de Blitz |

    cargo run --release -p kyanite-browser -- example.com

## Uso

Barra de direcciones, pestañas, atrás, adelante y recargar.
Atajos: Ctrl+T, Ctrl+W, Ctrl+R o F5, Alt+izquierda, Alt+derecha.

## Dependencias en ejecución (Kyanite / Debian)

    kpkg add libxkbcommon-x11-0 libxkbcommon0 libx11-6 libx11-xcb1 libxcb1 libxcb-xkb1 libxext6 libxfixes3 libxi6 libxcursor1 libfontconfig1 fonts-dejavu-core ca-certificates

## Descargas

Lo que no es una página se guarda en `~/Downloads` (o `XDG_DOWNLOAD_DIR`) sin sobrescribir.

## JavaScript

Scripts clásicos, DOM básico, eventos, temporizadores y `fetch` del mismo origen.
Faltan módulos, `XMLHttpRequest`, scripts añadidos en caliente, CORS, medidas de
elementos y almacenamiento persistente. Muchas webs complejas darán errores.

## Si se cierra

El log queda en `~/.kyanite-browser.log`. Para acotar el fallo, probar de una en una:

    KYANITE_NO_JS=1 kyanite-browser github.com
    KYANITE_NO_RESOURCES=1 kyanite-browser github.com
    STYLO_THREADS=1 kyanite-browser github.com

Traza nativa: `kpkg add gdb`, y después
`gdb -batch -ex run -ex bt --args kyanite-browser github.com`

## Pendiente

Marcadores, Android y terminal.
