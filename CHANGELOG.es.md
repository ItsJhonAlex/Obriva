# Historial de cambios

Lo que cambió en cada versión de Obriva. La aplicación muestra estas notas después de una actualización. Las notas en inglés están en [CHANGELOG.md](CHANGELOG.md).

## Unreleased

### Funciones nuevas

- **Detalle de tarea.** Haz clic en una tarea para leerla completa. El lápiz y `Enter` siguen abriendo el editor.

## 0.2.0

### Funciones nuevas

- **Hoy / Agenda.** Mira las tareas vencidas y las que vienen, y reprográmalas con un clic (`Ctrl+Shift+T`).
- **Calendario.** Una vista mensual de tus tareas y citas, donde puedes agregar una tarea a cualquier día (`Ctrl+Shift+C`).
- **Citas.** Dales una hora, un lugar y notas. Pueden repetirse, y tú eliges si un cambio es para una fecha o para toda la serie.
- **Tareas más completas.** Agrega prioridad, vencimiento, notas, etiquetas, subtareas y repetición, y filtra por prioridad, vencimiento o etiqueta.
- **Recordatorios.** Notificaciones de Windows antes de cada cita y una vez al día para las tareas que vencen. Al cerrar la ventana, Obriva se queda junto al reloj.
- **Búsqueda y captura rápida.** `Ctrl+K` encuentra cualquier cosa y ejecuta comandos. `Ctrl+N` crea una tarea desde cualquier vista.
- **Deshacer y rehacer.** `Ctrl+Z` y `Ctrl+Y` funcionan con los cambios en tus entornos, proyectos, tareas y citas.
- **Configuración.** Organizada por categorías, donde eliges el idioma, el tema, la vista al iniciar y los valores predeterminados, y creas o restauras copias de seguridad (`Ctrl+,`).
- **Asistentes (MCP).** Si quieres, deja que un asistente como Cursor o Claude lea y cambie tus datos. Se activa en Configuración.

### Mejoras

- **Nuevo diseño.** Una interfaz más limpia, con animaciones sutiles, que se adapta al tamaño de la ventana y sigue la apariencia de rustyfiles.
- **Organización.** Archiva proyectos y tareas completadas, reordena tareas y duplícalas o muévelas a otro proyecto.
- **Kanban.** Suelta las tarjetas justo donde quieras, desplaza el tablero mientras arrastras y pon un límite opcional de tarjetas en cada columna.
- **Teclado y selectores.** Muévete entre tareas con las flechas, ábrelas con `Enter` y complétalas con `Espacio`. Elige fechas y horas en un calendario o en una lista.
- **Datos más seguros.** Obriva guarda una copia de seguridad cada día y antes de actualizar su base de datos, se abre una sola vez y pregunta antes de borrar un proyecto o descartar cambios sin guardar.
- **Novedades.** Esta ventana aparece después de cada actualización. Puedes desactivarla y volver a abrirla desde Configuración.

### Correcciones

- **Recordatorios.** Un aviso que ya se mostró no vuelve a salir al reiniciar Obriva.
- **Citas.** Borrar una cita que no se repite la elimina, y mover una serie conserva su última fecha.
