mod agenda;
mod background;
mod calendar;
mod capture;
mod changelog;
mod cita;
mod entorno;
mod history;
mod kanban_scroll;
mod navigation;
mod overlays;
mod palette;
mod pickers;
mod proyecto;
mod remote;
mod settings;
mod sidebar;
mod tarea;

use iced::Task;

pub(crate) use changelog::ChangelogState;
pub(crate) use kanban_scroll::KanbanScroll;
pub(crate) use palette::PaletteRow;
pub(crate) use remote::RemoteState;

use crate::app::TaskflowApp;
use crate::message::Message;

impl TaskflowApp {
    pub(crate) fn handle_message(&mut self, message: Message) -> Task<Message> {
        if let Some(task) = self.changelog_key(&message) {
            return task;
        }
        if self.would_discard_changes(&message) {
            self.confirming_discard = Some(message);
            return Task::none();
        }
        match message {
            Message::ToggleSidebar
            | Message::SetSidebarPosition(_)
            | Message::StartSidebarResize
            | Message::CursorMoved { .. }
            | Message::PointerReleased
            | Message::WindowResized { .. }
            | Message::OpenSidebarMenu
            | Message::OpenLadoSubmenu
            | Message::CloseSidebarMenu => self.handle_sidebar_message(message),
            Message::EntornoNameChanged(_)
            | Message::EntornoColorChanged(_)
            | Message::EntornoIconChanged(_)
            | Message::CreateEntorno
            | Message::SelectEntorno(_)
            | Message::ToggleEntornoMenu
            | Message::StartCreateEntorno
            | Message::CloseEntornoMenu
            | Message::OpenEntornoItemMenu(_)
            | Message::StartEditEntorno
            | Message::EntornoRenameChanged(_)
            | Message::EntornoEditColorChanged(_)
            | Message::EntornoEditIconChanged(_)
            | Message::SaveEntornoRename
            | Message::CancelEditEntorno
            | Message::DeleteEntorno
            | Message::ConfirmDeleteEntorno
            | Message::CancelDeleteEntorno => self.handle_entorno_message(message),
            Message::StartCreateProyecto
            | Message::ProyectoNameChanged(_)
            | Message::ProyectoColorChanged(_)
            | Message::ProyectoIconChanged(_)
            | Message::CreateProyecto
            | Message::SelectProyecto(_)
            | Message::OpenProyectoItemMenu(_)
            | Message::CloseProyectoItemMenu
            | Message::StartEditProyecto
            | Message::StartEditActiveProyecto
            | Message::ProyectoRenameChanged(_)
            | Message::ProyectoEditColorChanged(_)
            | Message::ProyectoEditIconChanged(_)
            | Message::SaveProyectoRename
            | Message::CancelEditProyecto
            | Message::DeleteProyecto
            | Message::ConfirmDeleteProyecto
            | Message::CancelDeleteProyecto
            | Message::SetProyectoArchived(_, _)
            | Message::SetActiveProyectoArchived(_)
            | Message::ToggleArchivedProjects => self.handle_proyecto_message(message),
            Message::OpenPalette
            | Message::PaletteQueryChanged(_)
            | Message::PaletteRun(_)
            | Message::OpenSearchResult(_)
            | Message::OpenMoveTarea(_)
            | Message::MoveTareaToProyecto(_, _) => self.handle_palette_message(message),
            Message::OpenCapture
            | Message::CloseCapture
            | Message::CaptureTitleChanged(_)
            | Message::CaptureProyectoChanged(_)
            | Message::CaptureDateChanged(_)
            | Message::SaveCapture => self.handle_capture_message(message),
            Message::Navigate(_) | Message::ActivateItem | Message::ToggleItem => {
                self.handle_navigation_message(message)
            }
            Message::ToggleDatePicker(_)
            | Message::TurnPickerMonth(_)
            | Message::PickDate(_)
            | Message::ToggleTimePicker(_)
            | Message::PickHour(_)
            | Message::PickMinute(_) => self.handle_picker_message(message),
            Message::CloseRequested(_)
            | Message::Tray(_)
            | Message::QuitApp
            | Message::ReminderTick => self.handle_background_message(message),
            Message::KanbanViewport(column, area) => {
                self.kanban_scroll.set_area(column, area);
                Task::none()
            }
            Message::DuplicateTarea(_)
            | Message::ArchiveCompleted
            | Message::ToggleArchivedTareas
            | Message::SetTareaArchived(_, _)
            | Message::DeleteArchivedTarea(_)
            | Message::SetKanbanColumnLimit(_, _)
            | Message::SelectTaskBoard(_)
            | Message::StartCreateTarea
            | Message::StartCreateKanbanTarea(_)
            | Message::TareaTitleChanged(_)
            | Message::CreateTarea
            | Message::ToggleTarea(_)
            | Message::OpenTareaItemMenu(_)
            | Message::CloseTareaItemMenu
            | Message::StartEditTarea
            | Message::TareaRenameChanged(_)
            | Message::SaveTareaRename
            | Message::MoveKanbanTarea(_)
            | Message::MoveKanbanTareaDirect(_, _)
            | Message::MoveTareaOrder(_, _)
            | Message::MoveMenuTareaOrder(_)
            | Message::DeleteTarea
            | Message::StartAddKanbanColumn
            | Message::CancelAddKanbanColumn
            | Message::NewKanbanColumnNameChanged(_)
            | Message::ToggleNewKanbanColumnDone
            | Message::CreateKanbanColumn
            | Message::OpenKanbanColumnMenu(_)
            | Message::CloseKanbanColumnMenu
            | Message::StartRenameKanbanColumn
            | Message::KanbanColumnRenameChanged(_)
            | Message::SaveKanbanColumnRename
            | Message::CancelRenameKanbanColumn
            | Message::ToggleKanbanColumnDone(_)
            | Message::MoveKanbanColumn(_, _)
            | Message::DeleteKanbanColumn(_)
            | Message::StartKanbanDrag(_)
            | Message::PressKanbanCard(_)
            | Message::HoverKanbanColumn(_)
            | Message::HoverKanbanSlot { .. }
            | Message::LeaveKanbanColumn(_)
            | Message::FocusSearch
            | Message::SearchQueryChanged(_)
            | Message::SetFilterPriority(_)
            | Message::SetFilterDue(_)
            | Message::SetFilterTag(_)
            | Message::ClearTaskFilters
            | Message::OpenTaskEditor(_)
            | Message::CloseTaskEditor
            | Message::OpenTaskDetail(_)
            | Message::CloseTaskDetail
            | Message::TaskDetailToggleSubtask(_)
            | Message::TaskEditorTitleChanged(_)
            | Message::TaskEditorPriorityChanged(_)
            | Message::TaskEditorDueDateChanged(_)
            | Message::TaskEditorRecurrenceChanged(_)
            | Message::TaskEditorSetDueToday
            | Message::TaskEditorSetDueTomorrow
            | Message::TaskEditorClearDue
            | Message::TaskEditorNotesAction(_)
            | Message::TaskEditorTagInputChanged(_)
            | Message::TaskEditorAddTag
            | Message::TaskEditorRemoveTag(_)
            | Message::TaskEditorSubtaskInputChanged(_)
            | Message::TaskEditorAddSubtask
            | Message::TaskEditorToggleSubtask(_)
            | Message::TaskEditorMoveSubtask(_, _)
            | Message::TaskEditorDeleteSubtask(_)
            | Message::SaveTaskEditor => self.handle_tarea_message(message),
            Message::CloseOverlays
            | Message::ConfirmDiscardChanges
            | Message::CancelDiscardChanges => self.handle_overlay_message(message),
            Message::OpenAgenda
            | Message::SetAgendaScope(_)
            | Message::ToggleAgendaCompleted
            | Message::ToggleAgendaGroup(_)
            | Message::AgendaQuickTitleChanged(_)
            | Message::SetAgendaQuickProject(_)
            | Message::AgendaQuickAdd
            | Message::ToggleAgendaTask(_)
            | Message::RescheduleAgendaTask(_, _)
            | Message::OpenAgendaProject(_, _) => self.handle_agenda_message(message),
            Message::OpenCalendar
            | Message::CalendarPrevMonth
            | Message::CalendarNextMonth
            | Message::CalendarGoToday
            | Message::SelectCalendarDate(_)
            | Message::ToggleCalendarCompleted
            | Message::CalendarQuickTitleChanged(_)
            | Message::SetCalendarQuickProject(_)
            | Message::CalendarQuickAdd
            | Message::ToggleCalendarTask(_)
            | Message::OpenCalendarProject(_, _) => self.handle_calendar_message(message),
            Message::OpenNewCita(_)
            | Message::OpenEditCita(_, _)
            | Message::CitaEditorRecurrenceChanged(_)
            | Message::CitaEditorUntilChanged(_)
            | Message::CitaEditorReminderChanged(_)
            | Message::SaveCitaOccurrence
            | Message::SaveCitaSeries
            | Message::CancelSaveCita
            | Message::ConfirmDeleteCitaOccurrence
            | Message::CloseCitaEditor
            | Message::CitaEditorTitleChanged(_)
            | Message::CitaEditorDateChanged(_)
            | Message::CitaEditorSetDateToday
            | Message::CitaEditorSetDateTomorrow
            | Message::CitaEditorStartTimeChanged(_)
            | Message::CitaEditorEndTimeChanged(_)
            | Message::CitaEditorLocationChanged(_)
            | Message::CitaEditorEntornoChanged(_)
            | Message::CitaEditorProyectoChanged(_)
            | Message::CitaEditorColorChanged(_)
            | Message::CitaEditorNotesAction(_)
            | Message::SaveCitaEditor
            | Message::DeleteCitaEditor
            | Message::DeleteCitaDirect(_, _)
            | Message::ConfirmDeleteCita
            | Message::CancelDeleteCita => self.handle_cita_message(message),
            Message::OpenSettings
            | Message::SelectSettingsCategory(_)
            | Message::SetShowChangelog(_)
            | Message::SetLanguageSetting(_)
            | Message::SetThemeSetting(_)
            | Message::SetStartupView(_)
            | Message::SetDefaultBoard(_)
            | Message::SetDefaultPriority(_)
            | Message::SetAgendaShowCompletedDefault(_)
            | Message::SetTaskReminderHour(_)
            | Message::SetMcpAccess(_)
            | Message::CopyMcpConfig
            | Message::OpenDataFolder
            | Message::CreateJsonBackup
            | Message::DismissSettingsNotice
            | Message::RefreshBackups
            | Message::RequestRestoreBackup(_)
            | Message::ConfirmRestoreBackup
            | Message::CancelRestoreBackup
            | Message::ImportPathChanged(_)
            | Message::ImportBackupFromPath
            | Message::BackupsListed(_)
            | Message::SettingsSaved(_)
            | Message::BackupCreated(_)
            | Message::DailyBackupFinished(_)
            | Message::BackupImported { .. }
            | Message::DataFolderOpened(_) => self.handle_settings_message(message),
            Message::Undo
            | Message::Redo
            | Message::UndoShortcut
            | Message::RedoShortcut
            | Message::HistoryFocusChecked { .. } => self.handle_history_message(message),
            Message::OpenChangelog
            | Message::CloseChangelog
            | Message::SilenceChangelog
            | Message::OpenProjectLink(_)
            | Message::ProjectLinkOpened(_) => self.handle_changelog_message(message),
            Message::Remote(_) | Message::RemoteBackedUp { .. } => {
                self.handle_remote_message(message)
            }
            Message::LookTick => {
                self.motion
                    .set_reduced(crate::material::system_reduces_motion());
                self.reload_look_if_changed()
            }
            Message::LookChecked(check) => self.apply_look_check(check),
            Message::WindowReady => {
                self.motion
                    .set_reduced(crate::material::system_reduces_motion());
                Task::batch([
                    crate::app::apply_material(&self.look),
                    self.start_daily_backup(),
                    self.remember_version_if_due(),
                ])
            }
            Message::Frame(now) => {
                self.motion.tick(now);
                self.scroll_while_dragging(now)
            }
        }
    }
}
