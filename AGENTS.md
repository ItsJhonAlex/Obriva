# Obriva

Guía corta para agentes y personas que trabajan en este repositorio.

## Crates

| Crate | Responsabilidad |
| --- | --- |
| `crates/taskflow-core` | Modelo de dominio puro: `entorno`, `proyecto`, `tarea`, `cita`, Agenda/Calendar, recurrencia y `workspace`. Sin SQLite ni UI. |
| `crates/taskflow-ops` | Operaciones que un asistente puede pedir sobre un `Workspace`: parámetros, validación, resúmenes y confirmación de borrados. Sin SQLite, UI ni I/O. |
| `crates/taskflow-store` | Persistencia SQLite, migraciones de esquema (versión actual **10**), `UiPrefs` y copias JSON. Usa `%APPDATA%\Obriva\obriva.db` y copia `%APPDATA%\TaskFlow\taskflow.db` si hace falta. |
| `crates/taskflow-ui` | Estado y geometría de UI independientes del framework: sidebar, colocación de menús, drag de Kanban, Agenda/Calendar, historial de undo, atajos, paleta, navegación con teclado y selectores de fecha y hora, qué elementos está usando la persona (`in_use`) y qué notas de versión mostrar (`changelog`). Sin `iced`. |
| `crates/desktop-ui` | Shell `iced 0.14` del binario `obriva`. Orquesta mensajes, vistas, persistencia, `settings.json`, backups JSON, CLI, `look.json`, el icono de la bandeja, las notificaciones y las peticiones del MCP con la app abierta. |
| `crates/mcp-server` | Biblioteca del servidor MCP que arranca con `obriva --mcp`: herramientas, named pipe hacia la app abierta, acceso a la base con la app cerrada y cierre al desinstalar. |

## Reglas

- El dominio vive en `taskflow-core`. No metas reglas de negocio en `desktop-ui`.
- El estado de UI puro vive en `taskflow-ui`. `desktop-ui` solo traduce eventos de `iced` y pinta.
- SQLite y migraciones viven en `taskflow-store`. No abras la base de datos desde `taskflow-core`.
- En el camino de `update()` de la UI, no hagas I/O bloqueante innecesario. Persiste el workspace y las `UiPrefs` solo cuando cambian. Settings, backups y el chequeo de `look.json` se resuelven fuera del hilo de `update()` con `Task`.
- Los tests de `desktop-ui` desactivan persistencia (`persist_enabled = false`, `db_path = None`) para no escribir `%APPDATA%\Obriva`. Los de `mcp-server` usan una carpeta temporal.
- Conserva los atajos, el checklist, el drag-and-drop de Kanban, Agenda, Calendar, citas y el esquema SQLite (agrega migraciones; no rompas bases existentes).
- El copy de la UI sigue `look.json` (`en` / `es`). El título de la ventana es **Obriva**.
- Los cambios visibles para el usuario se anotan en `CHANGELOG.md` y `CHANGELOG.es.md`, con las mismas versiones y la misma cantidad de notas. La app los incluye al compilar y los muestra tras actualizar. La última versión vista se guarda como `last_seen_version` en `settings.json`, y `show_changelog` decide si se abren solas.

## Build

```bash
cargo test --workspace
cargo check --workspace
cargo clippy --workspace --all-targets
cargo run -p desktop-ui
cargo run -p desktop-ui -- --mcp
cargo build --profile fast -p desktop-ui
cargo build --release -p desktop-ui
```

Perfiles:

- `dev`: `debug = "line-tables-only"`; dependencias con `opt-level = 2`.
- `fast`: hereda `release`, sin LTO, más codegen units e incremental.
- `release`: `opt-level = 3`, thin LTO, `panic = "abort"`, strip.

## Persistencia

La base por defecto es `%APPDATA%\Obriva\obriva.db`. Junto a ella viven `settings.json` y la carpeta `backups/`. Si `APPDATA` no existe, se usa `./Obriva/obriva.db`. Si esa base no existe y está `%APPDATA%\TaskFlow\taskflow.db`, se copia al directorio de Obriva. Las bases antiguas se migran al abrir hasta el esquema 10. Si la carga falla, la app no debe reescribir el archivo original.

Protecciones que hay que conservar:

- `obriva.lock` permite una sola instancia. Cada guardado reescribe toda la base, así que otro proceso que escriba debe tomar antes `acquire_instance_lock`. El MCP lo toma en cada llamada con la app cerrada, también para leer, y lo suelta al terminar.
- `load` y `save` rechazan esquemas más nuevos que el actual sin modificar el archivo.
- Las migraciones corren en una sola transacción, después de copiar la base a `backups/obriva-pre-migration-v<versión>.db`.
- `save` conserva las citas que `load` no pudo leer.
- El backup diario (`obriva-auto-<fecha>.json`, últimos 7) no se crea si el workspace está vacío o si falló la carga. La rotación no toca otros archivos.
- Antes de cada borrado pedido por el MCP se guarda `obriva-pre-delete-<fecha>.json` (últimos 20). Si esa copia falla, no se borra. Su rotación tampoco toca otros archivos.

## MCP

El acceso viene apagado. Se activa en Configuración → Asistentes y se guarda como `mcp_access` en `settings.json`. La app y el servidor lo leen con `mcp_server::is_allowed_by`.

- Cada llamada pasa por `route::call`: revisa el acceso, prueba el named pipe de la app abierta y, si no está, usa la base. Si la conexión se corta después de enviar un cambio, no se reintenta.
- Los dos caminos usan `taskflow_ops::execute`. No apliques cambios del asistente por fuera de esa función, porque ahí vive la confirmación de `delete_space` y `delete_project`.
- Una herramienta nueva necesita su variante en `Operation` (`request.rs`), su implementación en `query.rs` o `change.rs`, su entrada en `crates/mcp-server/src/tools.rs` y revisar `reads`, `deletes` y `targets`.
- Con la app abierta atiende `crates/desktop-ui/src/update/remote.rs`. Si agregas un editor o un borrador, inclúyelo en `in_use()` para que el asistente no lo pise.
- El named pipe solo existe con el acceso activado, solo para el usuario actual y sin clientes remotos. Sube `VERSION` en `channel/wire.rs` si el otro lado podría malinterpretar un mensaje.
- `--mcp` se atiende en `main` antes del bloqueo y de la ventana. Por stdout solo sale el protocolo; los errores van a stderr. Sin puertos de red: `rmcp` se queda con `default-features = false`.
- El código de confirmación obliga al asistente a ver qué se perdería, pero no garantiza que pregunte a la persona. No lo trates como una medida de seguridad.
