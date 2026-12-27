use iced::widget::{
    button, column, container, mouse_area, row, scrollable, space, text,
};
use iced::{Border, Color, Element, Fill, Length};
use taskflow_core::{AccentColor, Proyecto};
use taskflow_ui::sidebar::Sidebar;

use super::dialogs::create_proyecto_form;
use super::panels::{EntornoPanel, ProjectPanel};
use crate::message::Message;
use crate::theme::*;

/// Which sidebar navigation entries are highlighted.
#[derive(Clone, Copy)]
pub(super) struct NavSelection {
    /// Agenda, Calendar or Settings is showing (project rows are not highlighted).
    agenda_open: bool,
    agenda_selected: bool,
    calendar_selected: bool,
    settings_open: bool,
}

pub(super) fn sidebar_panel<'a>(
    sidebar: &'a Sidebar,
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
    tareas: super::panels::TaskPanel<'a>,
) -> Element<'a, Message> {
    let settings_open = tareas.settings_open;
    let calendar_open = tareas.calendar.state.is_open();
    let calendar_selected = !settings_open && calendar_open;
    let agenda_selected = !settings_open && !calendar_open && tareas.agenda.state.is_open();
    let agenda_open = settings_open || calendar_open || tareas.agenda.state.is_open();
    let nav = NavSelection {
        agenda_open,
        agenda_selected,
        calendar_selected,
        settings_open,
    };
    let agenda_badge = tareas
        .agenda
        .workspace
        .agenda_counts(tareas.agenda.today)
        .attention();
    let size = sidebar.visible_size();
    let (width, height) = if sidebar.position.is_vertical_bar() {
        (Length::Fixed(size), Fill)
    } else {
        (Fill, Length::Fixed(size))
    };

    let content: Element<'_, Message> = if sidebar.expanded {
        expanded_sidebar(
            sidebar,
            entornos,
            proyectos,
            nav,
            agenda_badge,
        )
    } else {
        collapsed_sidebar(
            sidebar,
            entornos,
            nav,
            agenda_badge,
        )
    };

    let panel = container(content)
        .width(width)
        .height(height)
        .padding(if sidebar.expanded { 12 } else { 0 })
        .style(|_| container::Style {
            background: Some(sidebar_bg().into()),
            text_color: Some(text_color()),
            ..container::Style::default()
        });

    mouse_area(panel)
        .on_right_press(Message::OpenSidebarMenu)
        .into()
}

pub(super) fn expanded_sidebar<'a>(
    sidebar: &'a Sidebar,
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
    nav: NavSelection,
    agenda_badge: usize,
) -> Element<'a, Message> {
    let NavSelection {
        agenda_open,
        agenda_selected,
        calendar_selected,
        settings_open,
    } = nav;
    let switcher = entorno_switcher(entornos, true);
    let settings = settings_entry(settings_open, true);
    let body = column![
        text(strings().app_name())
            .size(scaled(18.0))
            .color(text_color()),
        agenda_entry(agenda_selected, agenda_badge, true),
        calendar_entry(calendar_selected, true),
        project_section(proyectos, agenda_open),
    ]
    .spacing(10)
    .width(Fill)
    .height(Fill);

    if sidebar.position.is_vertical_bar() {
        column![body, settings, footer_divider(true), switcher]
            .spacing(8)
            .width(Fill)
            .height(Fill)
            .into()
    } else {
        row![body, settings, footer_divider(false), switcher]
            .spacing(12)
            .align_y(iced::Center)
            .width(Fill)
            .height(Fill)
            .into()
    }
}

pub(super) fn collapsed_sidebar<'a>(
    sidebar: &Sidebar,
    entornos: EntornoPanel<'a>,
    nav: NavSelection,
    agenda_badge: usize,
) -> Element<'a, Message> {
    let NavSelection {
        agenda_selected,
        calendar_selected,
        settings_open,
        ..
    } = nav;
    let name = entornos.current_name();
    let (badge, color) = entornos
        .selected_entorno()
        .map(|e| (entorno_badge_label(e.name(), e.icon()), e.color()))
        .unwrap_or_else(|| (entorno_badge_label(&name, None), AccentColor::Default));
    let avatar = entorno_avatar(badge, color);
    let agenda = agenda_entry(agenda_selected, agenda_badge, false);
    let calendar = calendar_entry(calendar_selected, false);

    if sidebar.position.is_vertical_bar() {
        container(
            column![
                agenda,
                calendar,
                space().height(Fill),
                settings_entry(settings_open, false),
                avatar
            ]
            .spacing(6)
            .align_x(iced::Center),
        )
        .width(Fill)
        .height(Fill)
        .align_x(iced::Center)
        .padding([8, 0])
        .into()
    } else {
        container(
            row![
                agenda,
                calendar,
                space().width(Fill),
                settings_entry(settings_open, false),
                avatar
            ]
            .spacing(6)
            .align_y(iced::Center),
        )
        .width(Fill)
        .height(Fill)
        .align_y(iced::Center)
        .padding([0, 8])
        .into()
    }
}

/// "Today / Agenda" entry shown at the top of the sidebar, with a badge for
/// open overdue + due-today tasks.
pub(super) fn agenda_entry(
    agenda_open: bool,
    agenda_badge: usize,
    expanded: bool,
) -> Element<'static, Message> {
    let label: Element<'static, Message> = if expanded {
        let mut content = row![
            text("☀").size(scaled(13.0)).color(accent_color()),
            text(strings().agenda_nav())
                .size(scaled(13.0))
                .color(text_color()),
            space().width(Fill),
        ]
        .spacing(8)
        .align_y(iced::Center)
        .width(Fill);
        if agenda_badge > 0 {
            content = content.push(agenda_badge_chip(agenda_badge));
        }
        content.into()
    } else {
        let icon = text("☀").size(scaled(13.0)).color(accent_color());
        if agenda_badge > 0 {
            column![icon, agenda_badge_chip(agenda_badge)]
                .spacing(2)
                .align_x(iced::Center)
                .into()
        } else {
            icon.into()
        }
    };

    button(label)
        .width(if expanded { Fill } else { Length::Shrink })
        .padding(if expanded { [6, 8] } else { [4, 6] })
        .on_press(Message::OpenAgenda)
        .style(move |_, status| {
            menu_button_style(
                if agenda_open {
                    selected_bg()
                } else {
                    Color::TRANSPARENT
                },
                status,
            )
        })
        .into()
}

fn agenda_badge_chip(count: usize) -> Element<'static, Message> {
    let tint = danger();
    container(text(count.to_string()).size(scaled(10.5)).color(tint))
        .padding([1, 6])
        .style(move |_| container::Style {
            background: Some(tinted_bg(tint).into()),
            border: Border {
                color: tint,
                width: 1.0,
                radius: 9.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

/// "Calendar / Calendario" entry shown right below Today / Agenda.
pub(super) fn calendar_entry(calendar_open: bool, expanded: bool) -> Element<'static, Message> {
    let label: Element<'static, Message> = if expanded {
        row![
            text("▦").size(scaled(13.0)).color(accent_color()),
            text(strings().calendar_nav())
                .size(scaled(13.0))
                .color(text_color()),
            space().width(Fill),
            text("Ctrl+Shift+C").size(scaled(11.0)).color(muted()),
        ]
        .spacing(8)
        .align_y(iced::Center)
        .width(Fill)
        .into()
    } else {
        text("▦").size(scaled(13.0)).color(accent_color()).into()
    };

    button(label)
        .width(if expanded { Fill } else { Length::Shrink })
        .padding(if expanded { [6, 8] } else { [4, 6] })
        .on_press(Message::OpenCalendar)
        .style(move |_, status| {
            menu_button_style(
                if calendar_open {
                    selected_bg()
                } else {
                    Color::TRANSPARENT
                },
                status,
            )
        })
        .into()
}

/// "Settings / Configuración" entry at the bottom of the sidebar.
pub(super) fn settings_entry(settings_open: bool, expanded: bool) -> Element<'static, Message> {
    let label: Element<'static, Message> = if expanded {
        row![
            text("⚙").size(scaled(13.0)).color(muted()),
            text(strings().settings_nav())
                .size(scaled(13.0))
                .color(text_color()),
            space().width(Fill),
            text("Ctrl+,").size(scaled(11.0)).color(muted()),
        ]
        .spacing(8)
        .align_y(iced::Center)
        .width(Fill)
        .into()
    } else {
        text("⚙").size(scaled(14.0)).color(muted()).into()
    };

    button(label)
        .width(if expanded { Fill } else { Length::Shrink })
        .padding(if expanded { [6, 8] } else { [4, 6] })
        .on_press(Message::OpenSettings)
        .style(move |_, status| {
            menu_button_style(
                if settings_open {
                    selected_bg()
                } else {
                    Color::TRANSPARENT
                },
                status,
            )
        })
        .into()
}

pub(super) fn footer_divider(vertical: bool) -> Element<'static, Message> {
    container(space())
        .width(if vertical { Fill } else { Length::Fixed(1.0) })
        .height(if vertical { Length::Fixed(1.0) } else { Fill })
        .style(|_| container::Style {
            background: Some(divider_bg().into()),
            ..container::Style::default()
        })
        .into()
}

pub(super) fn entorno_switcher<'a>(
    entornos: EntornoPanel<'a>,
    expanded: bool,
) -> Element<'a, Message> {
    let name = entornos.current_name();
    let (badge, color) = entornos
        .selected_entorno()
        .map(|e| (entorno_badge_label(e.name(), e.icon()), e.color()))
        .unwrap_or_else(|| (entorno_badge_label(&name, None), AccentColor::Default));

    let content: Element<'_, Message> = if expanded {
        row![
            entorno_avatar(badge, color),
            text(name).size(scaled(13.0)).color(text_color()),
            space().width(Fill),
            text(if entornos.menu_open { "▾" } else { "▴" })
                .size(scaled(12.0))
                .color(muted()),
        ]
        .spacing(8)
        .align_y(iced::Center)
        .into()
    } else {
        entorno_avatar(badge, color)
    };

    button(content)
        .width(if expanded { Fill } else { Length::Shrink })
        .padding(if expanded { [8, 8] } else { [4, 2] })
        .on_press(Message::ToggleEntornoMenu)
        .style(|_, status| menu_button_style(Color::TRANSPARENT, status))
        .into()
}

pub(super) fn entorno_badge_label(name: &str, icon: Option<&str>) -> String {
    if let Some(icon) = icon {
        return icon.to_owned();
    }
    name.chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string()
}

pub(super) fn entorno_avatar(label: String, color: AccentColor) -> Element<'static, Message> {
    let bg = if color.is_default() {
        selected_bg()
    } else {
        tinted_bg(accent_swatch(color))
    };
    let fg = if color.is_default() {
        text_color()
    } else {
        accent_swatch(color)
    };
    container(text(label).size(scaled(12.0)).color(fg))
        .width(Length::Fixed(22.0))
        .height(Length::Fixed(22.0))
        .center_x(Length::Fixed(22.0))
        .center_y(Length::Fixed(22.0))
        .style(move |_| container::Style {
            background: Some(bg.into()),
            text_color: Some(fg),
            border: Border {
                color: if color.is_default() {
                    Color::TRANSPARENT
                } else {
                    fg
                },
                width: if color.is_default() { 0.0 } else { 1.0 },
                radius: 6.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

pub(super) fn project_section<'a>(
    proyectos: ProjectPanel<'a>,
    agenda_open: bool,
) -> Element<'a, Message> {
    let items = proyectos.of_selected_entorno();
    let list: Element<'_, Message> = if proyectos.selected_entorno.is_none() {
        text(strings().select_or_create_entorno())
            .size(scaled(13.0))
            .color(muted())
            .into()
    } else if items.is_empty() {
        text(strings().proyectos_will_appear())
            .size(scaled(13.0))
            .color(muted())
            .into()
    } else {
        let mut column = column([]).spacing(2).width(Fill);
        let archived: Vec<&'a Proyecto> = items
            .iter()
            .copied()
            .filter(|proyecto| proyecto.is_archived())
            .collect();
        for proyecto in items.iter().copied().filter(|proyecto| !proyecto.is_archived()) {
            column = column.push(project_item(proyecto, proyectos, agenda_open));
        }
        if items.iter().all(|proyecto| proyecto.is_archived()) {
            column = column.push(
                text(strings().proyectos_will_appear())
                    .size(scaled(13.0))
                    .color(muted()),
            );
        }
        if !archived.is_empty() {
            let selected_archived = !agenda_open
                && archived
                    .iter()
                    .any(|proyecto| proyectos.selected == Some(proyecto.id()));
            let expanded = proyectos.archived_expanded || selected_archived;
            column = column.push(space().height(Length::Fixed(6.0)));
            column = column.push(
                button(
                    row![
                        text(if expanded { "▾" } else { "▸" })
                            .size(scaled(11.0))
                            .color(muted()),
                        text(strings().archived_section(archived.len()))
                            .size(scaled(12.0))
                            .color(muted()),
                    ]
                    .spacing(6)
                    .align_y(iced::Center),
                )
                .width(Fill)
                .padding([4, 8])
                .on_press(Message::ToggleArchivedProjects)
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
            );
            if expanded {
                for proyecto in archived {
                    column = column.push(project_item(proyecto, proyectos, agenda_open));
                }
            }
        }
        column.into()
    };

    let mut section = column![project_header(proyectos), list]
        .spacing(8)
        .width(Fill);

    if proyectos.selected_entorno.is_some() && proyectos.creating {
        section = section.push(create_proyecto_form(proyectos));
    }

    scrollable(section).height(Fill).width(Fill).into()
}

pub(super) fn project_header<'a>(proyectos: ProjectPanel<'a>) -> Element<'a, Message> {
    let mut header = row![
        text(strings().proyectos())
            .size(scaled(12.0))
            .color(muted()),
        space().width(Fill),
    ]
    .spacing(8)
    .align_y(iced::Center)
    .width(Fill);

    if proyectos.selected_entorno.is_some() {
        header = header.push(
            button(text("+").size(scaled(16.0)).color(text_color()))
                .padding([1, 7])
                .on_press(Message::StartCreateProyecto)
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        );
    }

    header.into()
}

pub(super) fn project_item<'a>(
    proyecto: &'a Proyecto,
    proyectos: ProjectPanel<'a>,
    agenda_open: bool,
) -> Element<'a, Message> {
    let is_selected = !agenda_open && proyectos.selected == Some(proyecto.id());

    let mut label_row = row([]).spacing(6).align_y(iced::Center);
    if !proyecto.color().is_default() {
        label_row = label_row.push(color_dot(accent_swatch(proyecto.color()), 8.0));
    }
    if let Some(icon) = proyecto.icon() {
        let icon_color = if proyecto.color().is_default() {
            muted()
        } else {
            accent_swatch(proyecto.color())
        };
        label_row = label_row.push(text(icon).size(scaled(12.0)).color(icon_color));
    }
    label_row = label_row.push(text(proyecto.name()).size(scaled(13.0)).color(text_color()));

    mouse_area(
        button(label_row)
            .width(Fill)
            .padding([6, 8])
            .on_press(Message::SelectProyecto(proyecto.id()))
            .style(move |_, status| {
                menu_button_style(
                    if is_selected {
                        selected_bg()
                    } else {
                        Color::TRANSPARENT
                    },
                    status,
                )
            }),
    )
    .on_right_press(Message::OpenProyectoItemMenu(proyecto.id()))
    .into()
}
