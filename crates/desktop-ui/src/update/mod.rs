mod agenda;
mod entorno;
mod overlays;
mod proyecto;
mod sidebar;
mod tarea;

use iced::Task;

use crate::app::TaskflowApp;
use crate::message::Message;

impl TaskflowApp {
    pub(crate) fn handle_message(&mut self, message: Message) -> Task<Message> {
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
            | Message::CreateEntorno
            | Message::SelectEntorno(_)
            | Message::ToggleEntornoMenu
            | Message::StartCreateEntorno
            | Message::CloseEntornoMenu
            | Message::OpenEntornoItemMenu(_)
            | Message::StartEditEntorno
            | Message::EntornoRenameChanged(_)
            | Message::SaveEntornoRename
            | Message::DeleteEntorno
            | Message::ConfirmDeleteEntorno
            | Message::CancelDeleteEntorno => self.handle_entorno_message(message),
            Message::StartCreateProyecto
            | Message::ProyectoNameChanged(_)
            | Message::CreateProyecto
            | Message::SelectProyecto(_)
            | Message::OpenProyectoItemMenu(_)
            | Message::CloseProyectoItemMenu
            | Message::StartEditProyecto
            | Message::ProyectoRenameChanged(_)
            | Message::SaveProyectoRename
            | Message::DeleteProyecto => self.handle_proyecto_message(message),
            Message::SelectTaskBoard(_)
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
            | Message::DeleteTarea
            | Message::StartKanbanDrag(_)
            | Message::HoverKanbanColumn(_)
            | Message::LeaveKanbanColumn(_)
            | Message::FocusSearch
            | Message::SearchQueryChanged(_)
            | Message::SetFilterPriority(_)
            | Message::SetFilterDue(_)
            | Message::SetFilterTag(_)
            | Message::ClearTaskFilters
            | Message::OpenTaskEditor(_)
            | Message::CloseTaskEditor
            | Message::TaskEditorTitleChanged(_)
            | Message::TaskEditorPriorityChanged(_)
            | Message::TaskEditorDueDateChanged(_)
            | Message::TaskEditorSetDueToday
            | Message::TaskEditorSetDueTomorrow
            | Message::TaskEditorClearDue
            | Message::TaskEditorNotesAction(_)
            | Message::TaskEditorTagInputChanged(_)
            | Message::TaskEditorAddTag
            | Message::TaskEditorRemoveTag(_)
            | Message::SaveTaskEditor => self.handle_tarea_message(message),
            Message::CloseOverlays => self.handle_overlay_message(message),
            Message::OpenAgenda
            | Message::SetAgendaScope(_)
            | Message::ToggleAgendaCompleted
            | Message::ToggleAgendaGroup(_)
            | Message::AgendaQuickTitleChanged(_)
            | Message::SetAgendaQuickProject(_)
            | Message::AgendaQuickAdd
            | Message::ToggleAgendaTask(_)
            | Message::RescheduleAgendaTask(_, _)
            | Message::OpenAgendaProject(_) => self.handle_agenda_message(message),
            Message::LookTick => self.reload_look_if_changed(),
            Message::WindowReady => crate::app::apply_material(&self.look),
        }
    }
}
