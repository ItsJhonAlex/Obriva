use iced::widget::{button, column, container, hover, mouse_area, row, space, stack, tooltip};
use iced::{Color, Element, Fill, Length, Padding};
use taskflow_core::{AccentColor, Proyecto};
use taskflow_ui::sidebar::{Sidebar, SidebarPosition};

use super::components::{
    bar, caption, dot, hairline, icon_button, label, ring, scroll, section_title, strong,
    today_mark,
};
use super::dialogs::create_proyecto_form;
use super::panels::{EntornoPanel, ProjectPanel};
use crate::message::Message;
use crate::theme::*;

const AVATAR: f32 = 22.0;

/// Which sidebar navigation entries are highlighted.
#[derive(Clone, Copy)]
struct NavSelection {
    /// Agenda, Calendar or Settings is showing (project rows are not highlighted).
    view_open: bool,
    agenda: bool,
    calendar: bool,
    settings: bool,
    /// Open overdue tasks, tasks due today and appointments today.
    attention: usize,
}

pub(super) fn sidebar_panel<'a>(
    sidebar: &'a Sidebar,
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
    tareas: super::panels::TaskPanel<'a>,
) -> Element<'a, Message> {
    let settings = tareas.settings_open;
    let calendar_open = tareas.calendar.state.is_open();
    let agenda_open = tareas.agenda.state.is_open();
    let nav = NavSelection {
        view_open: settings || calendar_open || agenda_open,
        agenda: !settings && !calendar_open && agenda_open,
        calendar: !settings && calendar_open,
        settings,
        attention: tareas
            .agenda
            .workspace
            .agenda_counts(tareas.agenda.today)
            .attention(),
    };

    let content = if sidebar.expanded {
        expanded_sidebar(sidebar, entornos, proyectos, nav)
    } else {
        collapsed_sidebar(sidebar, entornos, nav)
    };
    let size = Length::Fixed(sidebar.visible_size());
    let (width, height) = if sidebar.position.is_vertical_bar() {
        (size, Fill)
    } else {
        (Fill, size)
    };

    mouse_area(
        container(content)
            .width(width)
            .height(height)
            .padding(if sidebar.expanded { 12 } else { 8 })
            .style(|_| fill_style(sidebar_bg(), 0.0)),
    )
    .on_right_press(Message::OpenSidebarMenu)
    .into()
}

fn expanded_sidebar<'a>(
    sidebar: &'a Sidebar,
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
    nav: NavSelection,
) -> Element<'a, Message> {
    let s = strings();
    let views = column![
        wordmark(),
        nav_entry(
            NavEntry {
                icon: NavIcon::Today,
                name: s.agenda_nav(),
                shortcut: "Ctrl+Shift+T",
                selected: nav.agenda,
                message: Message::OpenAgenda,
            },
            nav.attention,
        ),
        nav_entry(
            NavEntry {
                icon: NavIcon::Glyph("▦"),
                name: s.calendar_nav(),
                shortcut: "Ctrl+Shift+C",
                selected: nav.calendar,
                message: Message::OpenCalendar,
            },
            0,
        ),
    ]
    .spacing(2);
    let settings = nav_entry(settings_entry(nav.settings), 0);
    let projects = project_section(proyectos, nav.view_open);

    if sidebar.position.is_vertical_bar() {
        column![
            views,
            projects,
            settings,
            hairline(false),
            entorno_switcher(entornos)
        ]
        .spacing(10)
        .into()
    } else {
        row![
            views.width(Length::Fixed(scaled(220.0))),
            hairline(true),
            projects,
            hairline(true),
            column![
                settings,
                space().height(Fill),
                hairline(false),
                entorno_switcher(entornos)
            ]
            .spacing(8)
            .width(Length::Fixed(scaled(230.0))),
        ]
        .spacing(14)
        .into()
    }
}

fn collapsed_sidebar<'a>(
    sidebar: &Sidebar,
    entornos: EntornoPanel<'a>,
    nav: NavSelection,
) -> Element<'a, Message> {
    let s = strings();
    let position = match sidebar.position {
        SidebarPosition::Left => tooltip::Position::Right,
        SidebarPosition::Right => tooltip::Position::Left,
        SidebarPosition::Top => tooltip::Position::Bottom,
        SidebarPosition::Bottom => tooltip::Position::Top,
    };
    let (badge, color) = current_avatar(entornos);

    let brand = container(ring(1.0, None, 20.0)).padding([6, 0]);
    let agenda = collapsed_entry(
        NavEntry {
            icon: NavIcon::Today,
            name: s.agenda_nav(),
            shortcut: "",
            selected: nav.agenda,
            message: Message::OpenAgenda,
        },
        nav.attention,
        position,
    );
    let calendar = collapsed_entry(
        NavEntry {
            icon: NavIcon::Glyph("▦"),
            name: s.calendar_nav(),
            shortcut: "",
            selected: nav.calendar,
            message: Message::OpenCalendar,
        },
        0,
        position,
    );
    let settings = collapsed_entry(settings_entry(nav.settings), 0, position);
    let avatar = with_tooltip(
        entorno_avatar(badge, color),
        entornos.current_name(),
        position,
    );

    if sidebar.position.is_vertical_bar() {
        column![
            brand,
            agenda,
            calendar,
            space().height(Fill),
            settings,
            container(avatar).padding([6, 0])
        ]
        .spacing(4)
        .width(Fill)
        .align_x(iced::Center)
        .into()
    } else {
        row![
            brand,
            agenda,
            calendar,
            space().width(Fill),
            settings,
            container(avatar).padding([0, 6])
        ]
        .spacing(4)
        .height(Fill)
        .align_y(iced::Center)
        .into()
    }
}

/// The closed ring next to the name.
fn wordmark<'a>() -> Element<'a, Message> {
    container(
        row![ring(1.0, None, 18.0), section_title(strings().app_name())]
            .spacing(10)
            .align_y(iced::Center),
    )
    .padding(Padding::from([4, 10]).bottom(10))
    .into()
}

#[derive(Clone, Copy)]
enum NavIcon {
    /// The brand ring with its centre marked.
    Today,
    Glyph(&'static str),
}

impl NavIcon {
    fn view<'a>(self, size: f32, color: Color) -> Element<'a, Message> {
        match self {
            Self::Today => today_mark(color, size),
            Self::Glyph(glyph) => label(glyph, size, color).font(font_symbols()).into(),
        }
    }
}

struct NavEntry {
    icon: NavIcon,
    name: &'static str,
    shortcut: &'static str,
    selected: bool,
    message: Message,
}

fn settings_entry(selected: bool) -> NavEntry {
    NavEntry {
        icon: NavIcon::Glyph("⚙"),
        name: strings().settings_nav(),
        shortcut: "Ctrl+,",
        selected,
        message: Message::OpenSettings,
    }
}

/// Accent bar of the selected row. It always takes the same space so that
/// selecting a row does not move its text.
fn selection_bar<'a>(selected: bool) -> Element<'a, Message> {
    let color = if selected {
        accent_mark()
    } else {
        Color::TRANSPARENT
    };
    bar(color, scaled(16.0))
}

fn row_name<'a>(name: &'a str, selected: bool) -> iced::widget::Text<'a> {
    if selected {
        strong(name, CONTROL, text_color())
    } else {
        label(name, CONTROL, text_color())
    }
}

fn resting(selected: bool) -> Color {
    if selected {
        selected_bg()
    } else {
        Color::TRANSPARENT
    }
}

fn nav_entry(entry: NavEntry, count: usize) -> Element<'static, Message> {
    let NavEntry {
        icon,
        name,
        shortcut,
        selected,
        message,
    } = entry;
    let mark = if selected { accent_ink() } else { muted() };
    let mut content = row![
        selection_bar(selected),
        container(icon.view(CONTROL, mark)).center_x(scaled(18.0)),
        row_name(name, selected).width(Fill),
    ]
    .spacing(8)
    .align_y(iced::Center);
    if count > 0 {
        content = content.push(count_badge(count));
    }
    let base = button(content)
        .width(Fill)
        .padding([7, 6])
        .on_press(message)
        .style(move |_, status| ghost_button(resting(selected), RADIUS_CONTROL, status));

    // The badge matters more than the shortcut, so they never overlap.
    if count > 0 || shortcut.is_empty() {
        return base.into();
    }
    hover(
        base,
        container(label(shortcut, MICRO, subtle()))
            .padding([0, 10])
            .align_right(Fill)
            .center_y(Fill),
    )
}

fn count_badge<'a>(count: usize) -> Element<'a, Message> {
    container(strong(count.to_string(), MICRO, text_color()))
        .padding([1, 7])
        .style(|_| fill_style(selected_bg(), RADIUS_CONTROL))
        .into()
}

fn collapsed_entry(
    entry: NavEntry,
    count: usize,
    position: tooltip::Position,
) -> Element<'static, Message> {
    let NavEntry {
        icon,
        name,
        selected,
        message,
        ..
    } = entry;
    let mark = if selected { accent_ink() } else { muted() };
    let base = button(container(icon.view(BODY + 2.0, mark)).center(38.0))
        .padding(0)
        .on_press(message)
        .style(move |_, status| ghost_button(resting(selected), RADIUS_CONTROL, status));
    let content: Element<'static, Message> = if count > 0 {
        stack![
            base,
            container(strong(count.to_string(), MICRO, text_color()))
                .align_right(38.0)
                .padding([1, 4])
        ]
        .into()
    } else {
        base.into()
    };
    with_tooltip(content, name, position)
}

fn with_tooltip<'a>(
    content: impl Into<Element<'a, Message>>,
    name: impl Into<std::borrow::Cow<'a, str>>,
    position: tooltip::Position,
) -> Element<'a, Message> {
    tooltip(
        content,
        container(label(name, META, text_color()))
            .padding([5, 9])
            .style(|_| floating_style(RADIUS_CONTROL)),
        position,
    )
    .gap(6)
    .into()
}

fn current_avatar(entornos: EntornoPanel<'_>) -> (String, AccentColor) {
    entornos
        .selected_entorno()
        .map(|entorno| {
            (
                entorno_badge_label(entorno.name(), entorno.icon()),
                entorno.color(),
            )
        })
        .unwrap_or_else(|| {
            (
                entorno_badge_label(&entornos.current_name(), None),
                AccentColor::Default,
            )
        })
}

fn entorno_switcher<'a>(entornos: EntornoPanel<'a>) -> Element<'a, Message> {
    let (badge, color) = current_avatar(entornos);
    let arrow = if entornos.menu_open { "▾" } else { "▴" };
    button(
        row![
            entorno_avatar(badge, color),
            strong(entornos.current_name(), CONTROL, text_color()).width(Fill),
            label(arrow, META, muted()),
        ]
        .spacing(10)
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding(8)
    .on_press(Message::ToggleEntornoMenu)
    .style(|_, status| ghost_button(Color::TRANSPARENT, RADIUS_CONTROL, status))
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

/// Solid tile in the colour of the space.
pub(super) fn entorno_avatar<'a>(badge: String, color: AccentColor) -> Element<'a, Message> {
    let (background, ink) = if color.is_default() {
        (selected_bg(), text_color())
    } else {
        let swatch = accent_swatch(color);
        (swatch, crate::look::readable_on(swatch))
    };
    container(strong(badge, META, ink).line_height(1.0))
        .center(Length::Fixed(AVATAR))
        .style(move |_| fill_style(background, 6.0))
        .into()
}

fn project_section<'a>(proyectos: ProjectPanel<'a>, view_open: bool) -> Element<'a, Message> {
    let s = strings();
    let note = |content: &'static str| container(caption(content)).padding([4, 10]);
    let items = proyectos.of_selected_entorno();
    let (archived, active): (Vec<&Proyecto>, Vec<&Proyecto>) = items
        .into_iter()
        .partition(|proyecto| proyecto.is_archived());

    let mut section = column![project_header(proyectos)].spacing(2).width(Fill);
    if proyectos.selected_entorno.is_none() {
        section = section.push(note(s.select_or_create_entorno()));
    } else if active.is_empty() {
        section = section.push(note(s.proyectos_will_appear()));
    }
    for proyecto in active {
        section = section.push(project_item(proyecto, proyectos, view_open));
    }

    if !archived.is_empty() {
        let selected_archived = !view_open
            && archived
                .iter()
                .any(|proyecto| proyectos.selected == Some(proyecto.id()));
        let expanded = proyectos.archived_expanded || selected_archived;
        section = section.push(space().height(6)).push(
            button(
                row![
                    label(if expanded { "▾" } else { "▸" }, META, muted()),
                    caption(s.archived_section(archived.len())),
                ]
                .spacing(8)
                .align_y(iced::Center),
            )
            .width(Fill)
            .padding([5, 10])
            .on_press(Message::ToggleArchivedProjects)
            .style(|_, status| ghost_button(Color::TRANSPARENT, RADIUS_CONTROL, status)),
        );
        if expanded {
            for proyecto in archived {
                section = section.push(project_item(proyecto, proyectos, view_open));
            }
        }
    }

    if proyectos.selected_entorno.is_some() && proyectos.creating {
        section = section.push(container(create_proyecto_form(proyectos)).padding([8, 0]));
    }

    scroll(section).height(Fill).into()
}

fn project_header<'a>(proyectos: ProjectPanel<'a>) -> Element<'a, Message> {
    let mut header = row![caption(strings().proyectos()).width(Fill)].align_y(iced::Center);
    if proyectos.selected_entorno.is_some() {
        header = header.push(icon_button("+", text_color(), Message::StartCreateProyecto));
    }
    container(header)
        .height(Length::Fixed(scaled(28.0)))
        .center_y(Length::Fixed(scaled(28.0)))
        .padding(Padding::ZERO.left(10))
        .into()
}

fn project_item<'a>(
    proyecto: &'a Proyecto,
    proyectos: ProjectPanel<'a>,
    view_open: bool,
) -> Element<'a, Message> {
    let selected = !view_open && proyectos.selected == Some(proyecto.id());
    let color = proyecto.color();
    let mark: Element<'a, Message> = match proyecto.icon() {
        Some(icon) => {
            let ink = if color.is_default() {
                muted()
            } else {
                accent_swatch(color)
            };
            label(icon, CONTROL, ink).into()
        }
        None if color.is_default() => dot(faded(subtle(), 0.6), 8.0),
        None => dot(accent_swatch(color), 8.0),
    };

    mouse_area(
        button(
            row![
                selection_bar(selected),
                container(mark).center_x(scaled(18.0)),
                row_name(proyecto.name(), selected).width(Fill),
            ]
            .spacing(8)
            .align_y(iced::Center),
        )
        .width(Fill)
        .padding([7, 6])
        .on_press(Message::SelectProyecto(proyecto.id()))
        .style(move |_, status| ghost_button(resting(selected), RADIUS_CONTROL, status)),
    )
    .on_right_press(Message::OpenProyectoItemMenu(proyecto.id()))
    .into()
}
