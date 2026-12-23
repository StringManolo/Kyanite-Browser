# Kyanite Browser (prototipo)

| Carpeta | Qué es |
|---|---|
| `crates/core` | Núcleo sin interfaz: direcciones, descarga y documento (Blitz) |
| `crates/desktop` | Ventana X11 pintada solo con CPU |
| `crates/js` | QuickJS (`rquickjs`), aún sin conectar al documento |

    cargo run --release -p kyanite-browser -- example.com

## Uso

Barra de direcciones, pestañas, atrás, adelante y recargar.
Atajos: Ctrl+T, Ctrl+W, Ctrl+R o F5, Alt+izquierda, Alt+derecha.

## Dependencias en ejecución (Kyanite / Debian)

    kpkg add libxkbcommon-x11-0 libxkbcommon0 libx11-6 libx11-xcb1 libxcb1 libxcb-xkb1 libxext6 libxfixes3 libxi6 libxcursor1 libfontconfig1 fonts-dejavu-core

## Pendiente

JavaScript en las páginas, descargas, marcadores, Android y terminal.
