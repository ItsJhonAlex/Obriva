# Obriva

Guía corta para agentes y personas que trabajan en este repositorio.

## Crates

| Crate | Responsabilidad |
| --- | --- |
| `crates/taskflow-core` | Modelo de dominio puro: `entorno`, `proyecto`, `tarea`, `workspace`. Sin SQLite ni UI. |
| `crates/taskflow-store` | Persistencia SQLite, migraciones de esquema y `UiPrefs`. Usa `%APPDATA%\Obriva\obriva.db` y copia `%APPDATA%\TaskFlow\taskflow.db` si hace falta. |
| `crates/taskflow-ui` | Estado y geometría de UI independientes del framework: sidebar, colocación de menús, drag de Kanban y atajos. Sin `iced`. |
| `crates/desktop-ui` | Shell `iced 0.14` del binario `obriva`. Orquesta mensajes, vistas, persistencia, CLI y `look.json`. |
| `crates/mcp-server` | Punto de entrada MCP. Por ahora solo enlaza `taskflow-core` y `taskflow-store`. |

## Reglas

- El dominio vive en `taskflow-core`. No metas reglas de negocio en `desktop-ui`.
- El estado de UI puro vive en `taskflow-ui`. `desktop-ui` solo traduce eventos de `iced` y pinta.
- SQLite y migraciones viven en `taskflow-store`. No abras la base de datos desde `taskflow-core`.
- En el camino de `update()` de la UI, no hagas I/O bloqueante innecesario. Persiste solo cuando cambian el workspace o las `UiPrefs`.
- Conserva los atajos, el checklist, el drag-and-drop de Kanban y el esquema SQLite.
- El copy de la UI sigue `look.json` (`en` / `es`). El título de la ventana es **Obriva**.

## Build

```bash
cargo test --workspace
cargo check --workspace
cargo clippy --workspace --all-targets
cargo run -p desktop-ui
cargo build --profile fast -p desktop-ui
cargo build --release -p desktop-ui
```

Perfiles:

- `dev`: `debug = "line-tables-only"`; dependencias con `opt-level = 2`.
- `fast`: hereda `release`, sin LTO, más codegen units e incremental.
- `release`: `opt-level = 3`, thin LTO, `panic = "abort"`, strip.

## Persistencia

La base por defecto es `%APPDATA%\Obriva\obriva.db`. Si `APPDATA` no existe, se usa `./Obriva/obriva.db`. Si esa base no existe y está `%APPDATA%\TaskFlow\taskflow.db`, se copia al directorio de Obriva. Las bases antiguas sin columnas `board` / `kanban_column` se migran al abrir.
