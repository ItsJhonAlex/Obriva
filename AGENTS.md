# Obriva

Guía corta para agentes y personas que trabajan en este repositorio.

## Crates

| Crate | Responsabilidad |
| --- | --- |
| `crates/taskflow-core` | Modelo de dominio puro: `entorno`, `proyecto`, `tarea`, `cita`, Agenda/Calendar, recurrencia y `workspace`. Sin SQLite ni UI. |
| `crates/taskflow-store` | Persistencia SQLite, migraciones de esquema (versión actual **9**) y `UiPrefs`. Usa `%APPDATA%\Obriva\obriva.db` y copia `%APPDATA%\TaskFlow\taskflow.db` si hace falta. |
| `crates/taskflow-ui` | Estado y geometría de UI independientes del framework: sidebar, colocación de menús, drag de Kanban, Agenda/Calendar, historial de undo, atajos, paleta, navegación con teclado y selectores de fecha y hora. Sin `iced`. |
| `crates/desktop-ui` | Shell `iced 0.14` del binario `obriva`. Orquesta mensajes, vistas, persistencia, `settings.json`, backups JSON, CLI, `look.json`, el icono de la bandeja y las notificaciones. |
| `crates/mcp-server` | Punto de entrada MCP. Por ahora solo enlaza `taskflow-core` y `taskflow-store`. |

## Reglas

- El dominio vive en `taskflow-core`. No metas reglas de negocio en `desktop-ui`.
- El estado de UI puro vive en `taskflow-ui`. `desktop-ui` solo traduce eventos de `iced` y pinta.
- SQLite y migraciones viven en `taskflow-store`. No abras la base de datos desde `taskflow-core`.
- En el camino de `update()` de la UI, no hagas I/O bloqueante innecesario. Persiste el workspace y las `UiPrefs` solo cuando cambian. Settings, backups y el chequeo de `look.json` se resuelven fuera del hilo de `update()` con `Task`.
- Los tests de `desktop-ui` desactivan persistencia (`persist_enabled = false`, `db_path = None`) para no escribir `%APPDATA%\Obriva`.
- Conserva los atajos, el checklist, el drag-and-drop de Kanban, Agenda, Calendar, citas y el esquema SQLite (agrega migraciones; no rompas bases existentes).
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

La base por defecto es `%APPDATA%\Obriva\obriva.db`. Junto a ella viven `settings.json` y la carpeta `backups/`. Si `APPDATA` no existe, se usa `./Obriva/obriva.db`. Si esa base no existe y está `%APPDATA%\TaskFlow\taskflow.db`, se copia al directorio de Obriva. Las bases antiguas se migran al abrir hasta el esquema 9. Si la carga falla, la app no debe reescribir el archivo original.

Protecciones que hay que conservar:

- `obriva.lock` permite una sola instancia. Cada guardado reescribe toda la base, así que otro proceso que escriba (por ejemplo, el MCP) debe tomar antes `acquire_instance_lock`.
- `load` y `save` rechazan esquemas más nuevos que el actual sin modificar el archivo.
- Las migraciones corren en una sola transacción, después de copiar la base a `backups/obriva-pre-migration-v<versión>.db`.
- `save` conserva las citas que `load` no pudo leer.
- El backup diario (`obriva-auto-<fecha>.json`, últimos 7) no se crea si el workspace está vacío o si falló la carga. La rotación no toca otros archivos.
