use iced::widget::{column, container, hover, mouse_area, row, space, stack};
use iced::{Color, Element, Fill, Length, mouse};
use taskflow_ui::layout::content_padding;
use taskflow_ui::menu::ContextMenu;
use taskflow_ui::sidebar::{DIVIDER_THICKNESS, Sidebar, SidebarPosition};

use super::changelog::changelog_dialog;
use super::checklist;
use super::components::{empty_state, error_text, hairline, page_title};
use super::dialogs::{
    AppearanceEditor, DialogFrame, appearance_editor_dialog, capture_dialog, cita_editor_dialog,
    confirm_dialog, delete_series_dialog, discard_dialog, save_series_dialog, task_detail_dialog,
    task_editor_dialog,
};
use super::kanban::kanban_drag_ghost;
use super::menus::{
    backdrop, entorno_item_menu, entorno_menu, kanban_column_context_menu, lado_submenu,
    menu_panel, proyecto_context_menu, tarea_context_menu,
};
use super::palette::palette_dialog;
pub use super::panels::{EntornoPanel, OverlayMenus, ProjectPanel, TaskPanel};
use super::sidebar::sidebar_panel;
use crate::message::Message;
use crate::theme::*;

pub fn main_layout<'a>(
    sidebar: &'a Sidebar,
    menu: Option<&'a ContextMenu>,
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
    tareas: TaskPanel<'a>,
    menus: OverlayMenus<'a>,
    persist_error: Option<&'a str>,
) -> Element<'a, Message> {
    let panel = sidebar_panel(sidebar, entornos, proyectos, tareas);
    let divider = divider(sidebar);
    let content = content_panel(sidebar, entornos, proyectos, tareas, persist_error);

    let body: Element<'_, Message> = match sidebar.position {
        SidebarPosition::Left => row![panel, divider, content].into(),
        SidebarPosition::Right => row![content, divider, panel].into(),
        SidebarPosition::Top => column![panel, divider, content].into(),
        SidebarPosition::Bottom => column![content, divider, panel].into(),
    };
    let shell = container(body).width(Fill).height(Fill);

    // The shell always stays the first layer: scroll positions and focus
    // survive when a menu, a dialog or a dragged card appears on top.
    let mut layers = stack![shell].width(Fill).height(Fill);
    if let Some(overlay) = overlay(sidebar, menu, entornos, proyectos, tareas, menus) {
        layers = layers.push(overlay);
    }
    layers.into()
}

/// The single layer on top of the shell: a dialog, a menu or a dragged card.
fn overlay<'a>(
    sidebar: &'a Sidebar,
    menu: Option<&'a ContextMenu>,
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
    tareas: TaskPanel<'a>,
    menus: OverlayMenus<'a>,
) -> Option<Element<'a, Message>> {
    let s = strings();
    let frame = DialogFrame {
        motion: tareas.motion,
        window_height: sidebar.window_height,
    };

    if let Some(changelog) = menus.changelog {
        return Some(changelog_dialog(frame, changelog));
    }
    if tareas.confirm_discard {
        return Some(discard_dialog(frame));
    }
    if let Some((name, tarea_count)) = proyectos.confirm_delete {
        return Some(confirm_dialog(
            frame,
            s.delete_proyecto(),
            s.delete_proyecto_detail(name, tarea_count),
            Message::ConfirmDeleteProyecto,
            Message::CancelDeleteProyecto,
        ));
    }
    if let Some((name, proyecto_count)) = entornos.confirm_delete {
        return Some(confirm_dialog(
            frame,
            s.delete_entorno(),
            s.delete_entorno_detail(name, proyecto_count),
            Message::ConfirmDeleteEntorno,
            Message::CancelDeleteEntorno,
        ));
    }
    if let Some((cita, date)) = tareas.confirm_delete_cita {
        if cita.schedule().recurrence.is_recurring() {
            let date = s.short_date(date, tareas.today);
            return Some(delete_series_dialog(frame, cita.title(), &date));
        }
        return Some(confirm_dialog(
            frame,
            s.delete_appointment(),
            s.delete_appointment_detail(cita.title()),
            Message::ConfirmDeleteCita,
            Message::CancelDeleteCita,
        ));
    }
    if tareas.confirm_save_cita {
        return Some(save_series_dialog(frame));
    }
    if let Some(palette) = menus.palette {
        return Some(palette_dialog(frame, palette));
    }
    if let Some(capture) = tareas.capture {
        return Some(capture_dialog(frame, capture, tareas));
    }
    if entornos.editing.is_some() {
        return Some(appearance_editor_dialog(
            frame,
            AppearanceEditor {
                title: s.edit_entorno_title(),
                placeholder: s.entorno_name(),
                input_id: entornos.rename_input_id,
                name: entornos.edit_draft,
                color: entornos.edit_color,
                icon: entornos.edit_icon,
                error: entornos.edit_error,
                on_name: Message::EntornoRenameChanged,
                on_color: Message::EntornoEditColorChanged,
                on_icon: Message::EntornoEditIconChanged,
                on_save: Message::SaveEntornoRename,
                on_cancel: Message::CancelEditEntorno,
            },
        ));
    }
    if proyectos.editing.is_some() {
        return Some(appearance_editor_dialog(
            frame,
            AppearanceEditor {
                title: s.edit_proyecto_title(),
                placeholder: s.proyecto_name(),
                input_id: proyectos.rename_input_id,
                name: proyectos.edit_draft,
                color: proyectos.edit_color,
                icon: proyectos.edit_icon,
                error: proyectos.edit_error,
                on_name: Message::ProyectoRenameChanged,
                on_color: Message::ProyectoEditColorChanged,
                on_icon: Message::ProyectoEditIconChanged,
                on_save: Message::SaveProyectoRename,
                on_cancel: Message::CancelEditProyecto,
            },
        ));
    }
    if let Some(editor) = tareas.task_editor {
        let subtareas = tareas
            .tareas
            .iter()
            .find(|tarea| tarea.id() == editor.id)
            .map(taskflow_core::Tarea::subtareas)
            .unwrap_or(&[]);
        return Some(task_editor_dialog(frame, editor, subtareas, tareas));
    }
    if let Some(id) = tareas.task_detail
        && let Some(tarea) = tareas.tareas.iter().find(|tarea| tarea.id() == id)
    {
        return Some(task_detail_dialog(frame, tarea, tareas));
    }
    if let Some(editor) = tareas.cita_editor {
        return Some(cita_editor_dialog(
            frame,
            editor,
            entornos.entornos,
            proyectos.proyectos,
            tareas,
        ));
    }
    if let Some(menu) = menu {
        let mut layers = stack![
            backdrop(Message::CloseSidebarMenu),
            menu_panel(sidebar, menu)
        ];
        if menu.lado_open {
            layers = layers.push(lado_submenu(sidebar, menu));
        }
        return Some(layers.into());
    }
    if entornos.menu_open {
        let mut layers = stack![
            backdrop(Message::CloseEntornoMenu),
            entorno_menu(sidebar, entornos)
        ];
        if let Some((x, y)) = menus.entorno_item {
            layers = layers.push(entorno_item_menu(x, y));
        }
        return Some(layers.into());
    }
    if let Some((x, y)) = menus.proyecto_item {
        return Some(
            stack![
                backdrop(Message::CloseProyectoItemMenu),
                proyecto_context_menu(x, y, menus.proyecto_menu_id, menus.proyecto_archived)
            ]
            .into(),
        );
    }
    if let Some(menu) = menus.kanban_column_menu {
        return Some(
            stack![
                backdrop(Message::CloseKanbanColumnMenu),
                kanban_column_context_menu(sidebar, menu, tareas)
            ]
            .into(),
        );
    }
    if let Some(menu) = menus.tarea_item {
        return Some(
            stack![
                backdrop(Message::CloseTareaItemMenu),
                tarea_context_menu(sidebar, menu, tareas)
            ]
            .into(),
        );
    }
    tareas.dragging.map(|id| kanban_drag_ghost(tareas, id))
}

/// One-pixel line with a wider invisible handle to resize the sidebar.
fn divider(sidebar: &Sidebar) -> Element<'_, Message> {
    let vertical = sidebar.position.is_vertical_bar();
    if !sidebar.expanded {
        return hairline(vertical);
    }

    let line = |color: Color, thickness: f32| {
        let line = container(space()).style(move |_| fill_style(color, 0.0));
        let gap = container(space())
            .width(Fill)
            .height(Fill)
            .style(|_| fill_style(content_bg(), 0.0));
        // The line touches the sidebar; the rest belongs to the content.
        let handle: Element<'_, Message> = match sidebar.position {
            SidebarPosition::Left => row![line.width(thickness).height(Fill), gap].into(),
            SidebarPosition::Right => row![gap, line.width(thickness).height(Fill)].into(),
            SidebarPosition::Top => column![line.width(Fill).height(thickness), gap].into(),
            SidebarPosition::Bottom => column![gap, line.width(Fill).height(thickness)].into(),
        };
        let (width, height) = if vertical {
            (Length::Fixed(DIVIDER_THICKNESS), Fill)
        } else {
            (Fill, Length::Fixed(DIVIDER_THICKNESS))
        };
        container(handle).width(width).height(height)
    };

    let handle: Element<'_, Message> = if sidebar.dragging {
        line(accent_mark(), 2.0).into()
    } else {
        hover(line(divider_bg(), 1.0), line(accent_mark(), 2.0))
    };

    mouse_area(handle)
        .on_press(Message::StartSidebarResize)
        .interaction(if vertical {
            mouse::Interaction::ResizingHorizontally
        } else {
            mouse::Interaction::ResizingVertically
        })
        .into()
}

fn content_panel<'a>(
    sidebar: &Sidebar,
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
    tareas: TaskPanel<'a>,
    persist_error: Option<&'a str>,
) -> Element<'a, Message> {
    let s = strings();
    let body: Element<'_, Message> =
        match (entornos.selected_entorno(), proyectos.selected_proyecto()) {
            _ if tareas.settings_open => super::settings::settings_view(tareas.settings),
            _ if tareas.calendar.state.is_open() => super::calendar::calendar_view(tareas.calendar),
            _ if tareas.agenda.state.is_open() => super::agenda::agenda_view(tareas.agenda),
            (_, Some(proyecto)) => checklist::task_board(proyecto, tareas),
            (Some(entorno), None) => {
                let hint = if proyectos.of_selected_entorno().is_empty() {
                    s.empty_entorno_proyectos()
                } else {
                    s.select_proyecto()
                };
                column![page_title(entorno.name()), empty_state(hint, None)]
                    .spacing(8)
                    .into()
            }
            (None, None) => column![
                page_title(s.entornos()),
                empty_state(s.no_entorno(), Some(s.start_hint()))
            ]
            .spacing(8)
            .into(),
        };

    let content: Element<'_, Message> = if let Some(error) = persist_error {
        column![error_text(error), body].spacing(12).into()
    } else {
        body
    };

    let (vertical, horizontal) = content_padding(sidebar.content_size().0);
    container(content)
        .width(Fill)
        .height(Fill)
        .padding([vertical, horizontal])
        .style(|_| fill_style(content_bg(), 0.0))
        .into()
}
