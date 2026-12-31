# Changelog

What changed in each version of Obriva. The app shows these notes after an update, and the release workflow publishes them on GitHub. Spanish notes live in [CHANGELOG.es.md](CHANGELOG.es.md).

## Unreleased

### New features

- **Task details.** Click a task to read it in full. The pencil and `Enter` still open the editor.

## 0.2.0

### New features

- **Today / Agenda.** See overdue tasks and what is coming up, and reschedule them in one click (`Ctrl+Shift+T`).
- **Calendar.** A monthly view of your tasks and appointments, where you can add a task to any day (`Ctrl+Shift+C`).
- **Appointments.** Give them a time, a place and notes. They can repeat, and you choose whether a change is for one date or the whole series.
- **Richer tasks.** Add a priority, due date, notes, tags, subtasks and repetition, and filter by priority, due date or tag.
- **Reminders.** Windows notifications before each appointment and once a day for due tasks. Closing the window leaves Obriva next to the clock.
- **Search and quick capture.** `Ctrl+K` finds anything and runs commands. `Ctrl+N` creates a task from any view.
- **Undo and redo.** `Ctrl+Z` and `Ctrl+Y` work on changes to your spaces, projects, tasks and appointments.
- **Settings.** Organized by category, where you choose the language, theme, startup view and defaults, and create or restore backups (`Ctrl+,`).
- **Assistants (MCP).** Optionally let an assistant such as Cursor or Claude read and change your workspace. Turn it on in Settings.

### Improvements

- **New look.** A cleaner interface with subtle animations that adapts to the size of the window and follows the look of rustyfiles.
- **Organize.** Archive projects and completed tasks, reorder tasks, and duplicate them or move them to another project.
- **Kanban.** Drop cards exactly where you want them, scroll the board while dragging, and set an optional card limit for each column.
- **Keyboard and pickers.** Move through tasks with the arrow keys, open them with `Enter` and complete them with `Space`. Pick dates and times from a calendar or a list.
- **Safer data.** Obriva saves a backup every day and before updating its database, runs only once at a time, and asks before deleting a project or discarding unsaved changes.
- **What's new.** This window appears after each update. You can turn it off, and open it again from Settings.

### Fixes

- **Reminders.** A reminder that was already shown is not shown again after you restart Obriva.
- **Appointments.** Deleting a one-time appointment removes it, and moving a series keeps its last date.
