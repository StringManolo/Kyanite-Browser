# Kyanite Browser (prototipo)

| Carpeta | Qué es |
|---|---|
| `crates/core` | Núcleo sin interfaz: direcciones, descarga y documento (Blitz) |
| `crates/desktop` | Ventana X11 pintada solo con CPU |
| `crates/js` | QuickJS (`rquickjs`), aún sin conectar al documento |

    cargo run --release -p kyanite-browser -- example.com

Aún no hay barra de direcciones, pestañas, historial, Android ni terminal.
