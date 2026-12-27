# TaskFlow

Guía corta para agentes y personas que trabajan en este repositorio.

## Crates

| Crate | Responsabilidad |
| --- | --- |
| `crates/taskflow-core` | Modelo de dominio puro: `entorno`, `proyecto`, `tarea`, `workspace`. Sin SQLite ni UI. |
| `crates/taskflow-store` | Persistencia SQLite, migraciones de esquema y `UiPrefs`. Compatible con `%APPDATA%\TaskFlow\taskflow.db`. |
| `crates/taskflow-ui` | Estado y geometría de UI independientes del framework: sidebar, colocación de menús, drag de Kanban y atajos. Sin `iced`. |
| `crates/desktop-ui` | Shell `iced 0.14`. Orquesta mensajes, vistas y persistencia. |
| `crates/mcp-server` | Punto de entrada MCP. Por ahora solo enlaza `taskflow-core` y `taskflow-store`. |

## Reglas

- El dominio vive en `taskflow-core`. No metas reglas de negocio en `desktop-ui`.
- El estado de UI puro vive en `taskflow-ui`. `desktop-ui` solo traduce eventos de `iced` y pinta.
- SQLite y migraciones viven en `taskflow-store`. No abras la base de datos desde `taskflow-core`.
- En el camino de `update()` de la UI, no hagas I/O bloqueante innecesario. Persiste solo cuando cambian el workspace o las `UiPrefs`.
- Conserva el copy en español, el aspecto oscuro, los atajos, el checklist, el drag-and-drop de Kanban y el esquema SQLite.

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

La base por defecto es `%APPDATA%\TaskFlow\taskflow.db`. Si `APPDATA` no existe, se usa `./TaskFlow/taskflow.db`. Las bases antiguas sin columnas `board` / `kanban_column` se migran al abrir.
