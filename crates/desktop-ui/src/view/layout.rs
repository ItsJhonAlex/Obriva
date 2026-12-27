use iced::widget::{
    button, checkbox, column, container, mouse_area, pin, rich_text, row, scrollable, space, span,
    stack, text, text_input,
};
use iced::{mouse, Background, Border, Color, Element, Fill, Length, Point};
use taskflow_core::{
    Entorno, EntornoId, KanbanColumn, Proyecto, ProyectoId, Tarea, TareaId, TaskBoard,
};

use crate::menu::{
    capped_entorno_menu_height, entorno_menu_list_height, entorno_menu_origin, ContextMenu,
    ENTORNO_ITEM_HEIGHT, ENTORNO_ITEM_MENU_WIDTH, ENTORNO_MENU_WIDTH, KANBAN_ITEM_MENU_WIDTH,
    MENU_WIDTH, SUBMENU_WIDTH,
};
use crate::sidebar::{Sidebar, SidebarPosition, DIVIDER_THICKNESS};
use crate::Message;

const SELECTED_BG: Color = Color::from_rgb(0.22, 0.32, 0.48);
const DANGER: Color = Color::from_rgb(0.93, 0.45, 0.45);

#[derive(Clone, Copy)]
pub struct EntornoPanel<'a> {
    pub entornos: &'a [Entorno],
    pub selected: Option<EntornoId>,
    pub draft_name: &'a str,
    pub error: Option<&'a str>,
    pub menu_open: bool,
    pub creating: bool,
    pub editing: Option<EntornoId>,
    pub edit_draft: &'a str,
    pub edit_error: Option<&'a str>,
    pub rename_input_id: &'static str,
    pub name_input_id: &'static str,
    pub confirm_delete: Option<(&'a str, usize)>,
}

#[derive(Clone, Copy)]
pub struct ProjectPanel<'a> {
    pub proyectos: &'a [Proyecto],
    pub selected_entorno: Option<EntornoId>,
    pub selected: Option<ProyectoId>,
    pub draft_name: &'a str,
    pub error: Option<&'a str>,
    pub creating: bool,
    pub name_input_id: &'static str,
    pub editing: Option<ProyectoId>,
    pub edit_draft: &'a str,
    pub edit_error: Option<&'a str>,
    pub rename_input_id: &'static str,
}

#[derive(Clone, Copy)]
pub struct OverlayMenus {
    pub entorno_item: Option<(f32, f32)>,
    pub proyecto_item: Option<(f32, f32)>,
    pub tarea_item: Option<(f32, f32)>,
    pub tarea_kanban_column: Option<KanbanColumn>,
}

#[derive(Clone, Copy)]
pub struct TaskPanel<'a> {
    pub tareas: &'a [Tarea],
    pub selected_proyecto: Option<ProyectoId>,
    pub board: TaskBoard,
    pub draft_title: &'a str,
    pub error: Option<&'a str>,
    pub creating: bool,
    pub creating_column: Option<KanbanColumn>,
    pub title_input_id: &'static str,
    pub editing: Option<TareaId>,
    pub edit_draft: &'a str,
    pub edit_error: Option<&'a str>,
    pub rename_input_id: &'static str,
    pub dragging: Option<TareaId>,
    pub hover_column: Option<KanbanColumn>,
    pub cursor: Point,
}

impl<'a> TaskPanel<'a> {
    fn of_selected_proyecto(self) -> Vec<&'a Tarea> {
        let Some(proyecto_id) = self.selected_proyecto else {
            return Vec::new();
        };

        self.tareas
            .iter()
            .filter(|tarea| {
                tarea.proyecto_id() == proyecto_id && tarea.board() == self.board
            })
            .collect()
    }
}

impl<'a> ProjectPanel<'a> {
    fn of_selected_entorno(self) -> Vec<&'a Proyecto> {
        let Some(entorno_id) = self.selected_entorno else {
            return Vec::new();
        };

        self.proyectos
            .iter()
            .filter(|proyecto| proyecto.entorno_id() == entorno_id)
            .collect()
    }

    fn selected_proyecto(self) -> Option<&'a Proyecto> {
        self.selected
            .and_then(|id| self.proyectos.iter().find(|proyecto| proyecto.id() == id))
    }
}

impl<'a> EntornoPanel<'a> {
    fn current_name(self) -> &'a str {
        self.selected
            .and_then(|id| self.entornos.iter().find(|entorno| entorno.id() == id))
            .map(Entorno::name)
            .unwrap_or("Sin entorno")
    }
}

const SIDEBAR_BG: Color = Color::from_rgb(0.12, 0.13, 0.16);
const CONTENT_BG: Color = Color::from_rgb(0.16, 0.17, 0.20);
const DIVIDER_BG: Color = Color::from_rgb(0.28, 0.30, 0.36);
const DIVIDER_ACTIVE: Color = Color::from_rgb(0.45, 0.62, 0.95);
const MENU_BG: Color = Color::from_rgb(0.14, 0.15, 0.18);
const MENU_HOVER: Color = Color::from_rgb(0.22, 0.24, 0.30);
const MENU_BORDER: Color = Color::from_rgb(0.32, 0.34, 0.40);
const TEXT: Color = Color::from_rgb(0.92, 0.93, 0.95);
const MUTED: Color = Color::from_rgb(0.68, 0.70, 0.76);

pub fn main_layout<'a>(
    sidebar: &'a Sidebar,
    menu: Option<&'a ContextMenu>,
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
    tareas: TaskPanel<'a>,
    menus: OverlayMenus,
    persist_error: Option<&'a str>,
) -> Element<'a, Message> {
    let sidebar_panel = sidebar_panel(sidebar, entornos, proyectos);
    let content = content_panel(entornos, proyectos, tareas, persist_error);

    let body: Element<'_, Message> = if sidebar.position.is_vertical_bar() {
        let divider = vertical_divider(sidebar);
        match sidebar.position {
            SidebarPosition::Left => row![sidebar_panel, divider, content]
                .width(Fill)
                .height(Fill)
                .into(),
            SidebarPosition::Right => row![content, divider, sidebar_panel]
                .width(Fill)
                .height(Fill)
                .into(),
            SidebarPosition::Top | SidebarPosition::Bottom => unreachable!(),
        }
    } else {
        let divider = horizontal_divider(sidebar);
        match sidebar.position {
            SidebarPosition::Top => column![sidebar_panel, divider, content]
                .width(Fill)
                .height(Fill)
                .into(),
            SidebarPosition::Bottom => column![content, divider, sidebar_panel]
                .width(Fill)
                .height(Fill)
                .into(),
            SidebarPosition::Left | SidebarPosition::Right => unreachable!(),
        }
    };

    let shell = container(body)
        .width(Fill)
        .height(Fill)
        .style(|_| container::Style {
            background: Some(CONTENT_BG.into()),
            text_color: Some(TEXT),
            ..container::Style::default()
        });

    if let Some((name, proyecto_count)) = entornos.confirm_delete {
        stack![
            shell,
            confirm_delete_backdrop(),
            confirm_delete_dialog(name, proyecto_count)
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else if let Some(menu) = menu {
        let mut layers = stack![shell, menu_backdrop()];
        layers = layers.push(menu_panel(sidebar, menu));
        if menu.lado_open {
            layers = layers.push(lado_submenu(sidebar, menu));
        }
        layers.width(Fill).height(Fill).into()
    } else if entornos.menu_open {
        let mut layers = stack![
            shell,
            entorno_menu_backdrop(),
            entorno_menu(sidebar, entornos)
        ];
        if let Some((x, y)) = menus.entorno_item {
            layers = layers.push(entorno_item_menu(x, y));
        }
        layers.width(Fill).height(Fill).into()
    } else if let Some((x, y)) = menus.proyecto_item {
        stack![
            shell,
            proyecto_item_menu_backdrop(),
            proyecto_context_menu(x, y)
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else if let Some((x, y)) = menus.tarea_item {
        stack![
            shell,
            tarea_item_menu_backdrop(),
            tarea_context_menu(x, y, menus.tarea_kanban_column)
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else if let Some(id) = tareas.dragging {
        stack![shell, kanban_drag_ghost(tareas, id)]
            .width(Fill)
            .height(Fill)
            .into()
    } else {
        shell.into()
    }
}

fn kanban_drag_ghost<'a>(tareas: TaskPanel<'a>, id: TareaId) -> Element<'a, Message> {
    let title = tareas
        .tareas
        .iter()
        .find(|tarea| tarea.id() == id)
        .map(Tarea::title)
        .unwrap_or("");

    pin(container(text(title).size(13).color(TEXT))
        .padding([8, 10])
        .style(|_| container::Style {
            background: Some(SELECTED_BG.into()),
            border: Border {
                color: MENU_BORDER,
                width: 1.0,
                radius: 6.0.into(),
            },
            ..container::Style::default()
        }))
    .x(tareas.cursor.x + 12.0)
    .y(tareas.cursor.y + 12.0)
    .into()
}

fn sidebar_panel<'a>(
    sidebar: &'a Sidebar,
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
) -> Element<'a, Message> {
    let size = sidebar.visible_size();
    let (width, height) = if sidebar.position.is_vertical_bar() {
        (Length::Fixed(size), Fill)
    } else {
        (Fill, Length::Fixed(size))
    };

    let content: Element<'_, Message> = if sidebar.expanded {
        expanded_sidebar(sidebar, entornos, proyectos)
    } else {
        collapsed_sidebar(sidebar, entornos)
    };

    let panel = container(content)
        .width(width)
        .height(height)
        .padding(if sidebar.expanded { 12 } else { 0 })
        .style(|_| container::Style {
            background: Some(SIDEBAR_BG.into()),
            text_color: Some(TEXT),
            ..container::Style::default()
        });

    mouse_area(panel)
        .on_right_press(Message::OpenSidebarMenu)
        .into()
}

fn expanded_sidebar<'a>(
    sidebar: &'a Sidebar,
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
) -> Element<'a, Message> {
    let switcher = entorno_switcher(entornos, true);
    let body = column![
        text("TaskFlow").size(18).color(TEXT),
        project_section(proyectos),
    ]
    .spacing(10)
    .width(Fill)
    .height(Fill);

    if sidebar.position.is_vertical_bar() {
        column![body, footer_divider(true), switcher]
            .spacing(8)
            .width(Fill)
            .height(Fill)
            .into()
    } else {
        row![body, footer_divider(false), switcher]
            .spacing(12)
            .align_y(iced::Center)
            .width(Fill)
            .height(Fill)
            .into()
    }
}

fn collapsed_sidebar<'a>(sidebar: &Sidebar, entornos: EntornoPanel<'a>) -> Element<'a, Message> {
    let name = entornos.current_name();
    let initial = name.chars().next().unwrap_or('?').to_uppercase().to_string();
    let avatar = entorno_avatar(initial);

    if sidebar.position.is_vertical_bar() {
        container(avatar)
            .width(Fill)
            .height(Fill)
            .align_x(iced::Center)
            .padding([8, 0])
            .into()
    } else {
        container(avatar)
            .width(Fill)
            .height(Fill)
            .align_y(iced::Center)
            .padding([0, 8])
            .into()
    }
}

fn footer_divider(vertical: bool) -> Element<'static, Message> {
    container(space())
        .width(if vertical { Fill } else { Length::Fixed(1.0) })
        .height(if vertical { Length::Fixed(1.0) } else { Fill })
        .style(|_| container::Style {
            background: Some(DIVIDER_BG.into()),
            ..container::Style::default()
        })
        .into()
}

fn entorno_switcher<'a>(entornos: EntornoPanel<'a>, expanded: bool) -> Element<'a, Message> {
    let name = entornos.current_name();
    let initial = name.chars().next().unwrap_or('?').to_uppercase().to_string();

    let content: Element<'_, Message> = if expanded {
        row![
            entorno_avatar(initial),
            text(name).size(13).color(TEXT),
            space().width(Fill),
            text(if entornos.menu_open { "▾" } else { "▴" })
                .size(12)
                .color(MUTED),
        ]
        .spacing(8)
        .align_y(iced::Center)
        .into()
    } else {
        entorno_avatar(initial)
    };

    button(content)
        .width(if expanded { Fill } else { Length::Shrink })
        .padding(if expanded { [8, 8] } else { [4, 2] })
        .on_press(Message::ToggleEntornoMenu)
        .style(|_, status| menu_button_style(Color::TRANSPARENT, status))
        .into()
}

fn entorno_avatar(initial: String) -> Element<'static, Message> {
    container(text(initial).size(12).color(TEXT))
        .width(Length::Fixed(22.0))
        .height(Length::Fixed(22.0))
        .center_x(Length::Fixed(22.0))
        .center_y(Length::Fixed(22.0))
        .style(|_| container::Style {
            background: Some(SELECTED_BG.into()),
            text_color: Some(TEXT),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 6.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn entorno_menu_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(space().width(Fill).height(Fill))
        .on_press(Message::CloseEntornoMenu)
        .on_right_press(Message::CloseEntornoMenu)
        .into()
}

fn entorno_menu<'a>(sidebar: &'a Sidebar, entornos: EntornoPanel<'a>) -> Element<'a, Message> {
    let height = capped_entorno_menu_height(
        entornos.entornos.len(),
        entornos.creating,
        entornos.error.is_some(),
        entornos.editing.is_some(),
        entornos.edit_error.is_some(),
        sidebar,
    );
    let list_height = entorno_menu_list_height(
        entornos.entornos.len(),
        entornos.creating,
        entornos.error.is_some(),
        entornos.editing.is_some(),
        entornos.edit_error.is_some(),
        sidebar,
    );
    let (x, y) = entorno_menu_origin(sidebar, height);

    let list: Element<'_, Message> = if entornos.entornos.is_empty() {
        text("Aún no hay entornos.")
            .size(12)
            .color(MUTED)
            .into()
    } else {
        let mut items = column([]).spacing(2).width(Fill);
        for entorno in entornos.entornos {
            items = items.push(entorno_menu_item(entorno, entornos));
            if entornos.editing == Some(entorno.id())
                && let Some(error) = entornos.edit_error
            {
                items = items.push(text(error).size(12).color(DANGER));
            }
        }
        let natural = entornos.entornos.len() as f32 * ENTORNO_ITEM_HEIGHT;
        if natural > list_height {
            scrollable(items)
                .height(Length::Fixed(list_height))
                .width(Fill)
                .into()
        } else {
            items.into()
        }
    };

    let mut content = column![
        text("Entornos").size(12).color(MUTED),
        list,
        button(
            row![
                text("+").size(14).color(TEXT),
                text("Nuevo entorno").size(13).color(TEXT),
            ]
            .spacing(8)
            .align_y(iced::Center),
        )
        .width(Fill)
        .padding([7, 10])
        .on_press(Message::StartCreateEntorno)
        .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
    ]
    .spacing(8)
    .width(Fill);

    if entornos.creating {
        content = content.push(create_entorno_form(entornos));
    }

    pin(menu_surface(content, ENTORNO_MENU_WIDTH)).x(x).y(y).into()
}

fn entorno_menu_item<'a>(entorno: &'a Entorno, panel: EntornoPanel<'a>) -> Element<'a, Message> {
    let selected = panel.selected == Some(entorno.id());
    let initial = entorno
        .name()
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();

    if panel.editing == Some(entorno.id()) {
        return mouse_area(
            container(
                row![
                    entorno_avatar(initial),
                    text_input("Nombre del entorno", panel.edit_draft)
                        .id(panel.rename_input_id)
                        .on_input(Message::EntornoRenameChanged)
                        .on_submit(Message::SaveEntornoRename)
                        .padding(6)
                        .width(Fill),
                ]
                .spacing(8)
                .align_y(iced::Center),
            )
            .width(Fill)
            .padding([4, 6])
            .style(move |_| container::Style {
                background: Some(if selected { SELECTED_BG } else { MENU_HOVER }.into()),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            }),
        )
        .on_right_press(Message::OpenEntornoItemMenu(entorno.id()))
        .into();
    }

    mouse_area(
        button(
            row![
                entorno_avatar(initial),
                text(entorno.name()).size(13).color(TEXT),
                space().width(Fill),
                text(if selected { "✓" } else { "" }).size(13).color(TEXT),
            ]
            .spacing(8)
            .align_y(iced::Center),
        )
        .width(Fill)
        .padding([6, 8])
        .on_press(Message::SelectEntorno(entorno.id()))
        .style(move |_, status| {
            menu_button_style(if selected { SELECTED_BG } else { Color::TRANSPARENT }, status)
        }),
    )
    .on_right_press(Message::OpenEntornoItemMenu(entorno.id()))
    .into()
}

fn entorno_item_menu(x: f32, y: f32) -> Element<'static, Message> {
    item_context_menu(x, y, Message::StartEditEntorno, Message::DeleteEntorno)
}

fn proyecto_context_menu(x: f32, y: f32) -> Element<'static, Message> {
    item_context_menu(x, y, Message::StartEditProyecto, Message::DeleteProyecto)
}

fn tarea_context_menu(
    x: f32,
    y: f32,
    kanban_column: Option<KanbanColumn>,
) -> Element<'static, Message> {
    let Some(current) = kanban_column else {
        return item_context_menu(x, y, Message::StartEditTarea, Message::DeleteTarea);
    };

    let mut actions = column![menu_action("Editar", "", Message::StartEditTarea)].spacing(2);
    for column in KanbanColumn::ALL {
        if column != current {
            actions = actions.push(menu_action(
                match column {
                    KanbanColumn::Todo => "Mover a Pendiente",
                    KanbanColumn::Doing => "Mover a En curso",
                    KanbanColumn::Done => "Mover a Hecho",
                },
                "",
                Message::MoveKanbanTarea(column),
            ));
        }
    }
    actions = actions.push(
        button(row![text("Eliminar").size(13).color(DANGER)].align_y(iced::Center))
            .width(Fill)
            .padding([7, 10])
            .on_press(Message::DeleteTarea)
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
    );

    pin(menu_surface(actions, KANBAN_ITEM_MENU_WIDTH))
        .x(x)
        .y(y)
        .into()
}

fn tarea_item_menu_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(space().width(Fill).height(Fill))
        .on_press(Message::CloseTareaItemMenu)
        .on_right_press(Message::CloseTareaItemMenu)
        .into()
}

fn item_context_menu(
    x: f32,
    y: f32,
    edit: Message,
    delete: Message,
) -> Element<'static, Message> {
    let panel = menu_surface(
        column![
            menu_action("Editar", "", edit),
            button(
                row![text("Eliminar").size(13).color(DANGER)]
                    .align_y(iced::Center),
            )
            .width(Fill)
            .padding([7, 10])
            .on_press(delete)
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        ]
        .spacing(2),
        ENTORNO_ITEM_MENU_WIDTH,
    );

    pin(panel).x(x).y(y).into()
}

fn proyecto_item_menu_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(space().width(Fill).height(Fill))
        .on_press(Message::CloseProyectoItemMenu)
        .on_right_press(Message::CloseProyectoItemMenu)
        .into()
}

fn confirm_delete_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(space().width(Fill).height(Fill))
        .on_press(Message::CancelDeleteEntorno)
        .on_right_press(Message::CancelDeleteEntorno)
        .into()
}

fn confirm_delete_dialog(name: &str, proyecto_count: usize) -> Element<'_, Message> {
    let detail = match proyecto_count {
        0 => format!("Se eliminará el entorno {name}."),
        1 => format!("Se eliminará el entorno {name} y su proyecto."),
        count => format!("Se eliminará el entorno {name} y sus {count} proyectos."),
    };

    container(
        container(
            column![
                text("Eliminar entorno").size(16).color(TEXT),
                text(detail).size(13).color(MUTED),
                row![
                    button(text("Cancelar").size(13).color(TEXT))
                        .padding([7, 12])
                        .on_press(Message::CancelDeleteEntorno)
                        .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
                    button(text("Eliminar").size(13).color(DANGER))
                        .padding([7, 12])
                        .on_press(Message::ConfirmDeleteEntorno)
                        .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
                ]
                .spacing(8),
            ]
            .spacing(12)
            .width(Fill),
        )
        .width(Length::Fixed(320.0))
        .padding(16)
        .style(|_| container::Style {
            background: Some(MENU_BG.into()),
            text_color: Some(TEXT),
            border: Border {
                color: MENU_BORDER,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..container::Style::default()
        }),
    )
    .width(Fill)
    .height(Fill)
    .center_x(Fill)
    .center_y(Fill)
    .into()
}

fn create_entorno_form<'a>(entornos: EntornoPanel<'a>) -> Element<'a, Message> {
    let mut form = column![
        text_input("Nombre del entorno", entornos.draft_name)
            .id(entornos.name_input_id)
            .on_input(Message::EntornoNameChanged)
            .on_submit(Message::CreateEntorno)
            .padding(8)
            .width(Fill),
        button(text("Crear entorno").size(13))
            .on_press(Message::CreateEntorno)
            .padding([8, 10])
            .width(Fill),
    ]
    .spacing(8)
    .width(Fill);

    if let Some(error) = entornos.error {
        form = form.push(text(error).size(12).color(DANGER));
    }

    form.into()
}

fn vertical_divider(sidebar: &Sidebar) -> Element<'_, Message> {
    divider(sidebar, true)
}

fn horizontal_divider(sidebar: &Sidebar) -> Element<'_, Message> {
    divider(sidebar, false)
}

fn divider(sidebar: &Sidebar, vertical: bool) -> Element<'_, Message> {
    if !sidebar.expanded {
        return space()
            .width(if vertical {
                Length::Fixed(1.0)
            } else {
                Fill
            })
            .height(if vertical {
                Fill
            } else {
                Length::Fixed(1.0)
            })
            .into();
    }

    let color = if sidebar.dragging {
        DIVIDER_ACTIVE
    } else {
        DIVIDER_BG
    };

    let handle = container(space())
        .width(if vertical {
            Length::Fixed(DIVIDER_THICKNESS)
        } else {
            Fill
        })
        .height(if vertical {
            Fill
        } else {
            Length::Fixed(DIVIDER_THICKNESS)
        })
        .style(move |_| container::Style {
            background: Some(color.into()),
            border: Border {
                color,
                width: 0.0,
                radius: 0.0.into(),
            },
            ..container::Style::default()
        });

    let interaction = if vertical {
        mouse::Interaction::ResizingHorizontally
    } else {
        mouse::Interaction::ResizingVertically
    };

    mouse_area(handle)
        .on_press(Message::StartSidebarResize)
        .interaction(interaction)
        .into()
}

fn project_section<'a>(proyectos: ProjectPanel<'a>) -> Element<'a, Message> {
    let items = proyectos.of_selected_entorno();
    let list: Element<'_, Message> = if proyectos.selected_entorno.is_none() {
        text("Selecciona o crea un entorno para ver sus proyectos.")
            .size(13)
            .color(MUTED)
            .into()
    } else if items.is_empty() {
        text("Los proyectos de este entorno aparecerán aquí.")
            .size(13)
            .color(MUTED)
            .into()
    } else {
        let mut column = column([]).spacing(2).width(Fill);
        for proyecto in items {
            column = column.push(project_item(proyecto, proyectos));
            if proyectos.editing == Some(proyecto.id())
                && let Some(error) = proyectos.edit_error
            {
                column = column.push(text(error).size(12).color(DANGER));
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

fn project_header<'a>(proyectos: ProjectPanel<'a>) -> Element<'a, Message> {
    let mut header = row![
        text("Proyectos").size(12).color(MUTED),
        space().width(Fill),
    ]
    .spacing(8)
    .align_y(iced::Center)
    .width(Fill);

    if proyectos.selected_entorno.is_some() {
        header = header.push(
            button(text("+").size(16).color(TEXT))
                .padding([1, 7])
                .on_press(Message::StartCreateProyecto)
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        );
    }

    header.into()
}

fn project_item<'a>(proyecto: &'a Proyecto, proyectos: ProjectPanel<'a>) -> Element<'a, Message> {
    let is_selected = proyectos.selected == Some(proyecto.id());

    if proyectos.editing == Some(proyecto.id()) {
        return mouse_area(
            container(
                text_input("Nombre del proyecto", proyectos.edit_draft)
                    .id(proyectos.rename_input_id)
                    .on_input(Message::ProyectoRenameChanged)
                    .on_submit(Message::SaveProyectoRename)
                    .padding(6)
                    .width(Fill),
            )
            .width(Fill)
            .padding([4, 6])
            .style(move |_| container::Style {
                background: Some(if is_selected { SELECTED_BG } else { MENU_HOVER }.into()),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            }),
        )
        .on_right_press(Message::OpenProyectoItemMenu(proyecto.id()))
        .into();
    }

    mouse_area(
        button(text(proyecto.name()).size(13).color(TEXT))
            .width(Fill)
            .padding([6, 8])
            .on_press(Message::SelectProyecto(proyecto.id()))
            .style(move |_, status| {
                menu_button_style(
                    if is_selected {
                        SELECTED_BG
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

fn create_proyecto_form<'a>(proyectos: ProjectPanel<'a>) -> Element<'a, Message> {
    let mut form = column![
        text_input("Nombre del proyecto", proyectos.draft_name)
            .id(proyectos.name_input_id)
            .on_input(Message::ProyectoNameChanged)
            .on_submit(Message::CreateProyecto)
            .padding(8)
            .width(Fill),
        button(text("Crear proyecto").size(13))
            .on_press(Message::CreateProyecto)
            .padding([8, 10])
            .width(Fill),
    ]
    .spacing(8)
    .width(Fill);

    if let Some(error) = proyectos.error {
        form = form.push(text(error).size(12).color(DANGER));
    }

    form.into()
}

fn task_board<'a>(proyecto_name: &'a str, tareas: TaskPanel<'a>) -> Element<'a, Message> {
    match tareas.board {
        TaskBoard::Checklist => checklist_board(proyecto_name, tareas),
        TaskBoard::Kanban => kanban_board(proyecto_name, tareas),
    }
}

fn board_tabs(current: TaskBoard) -> Element<'static, Message> {
    row![
        board_tab("Checklist", TaskBoard::Checklist, current),
        board_tab("Kanban", TaskBoard::Kanban, current),
    ]
    .spacing(6)
    .into()
}

fn board_tab(label: &'static str, board: TaskBoard, current: TaskBoard) -> Element<'static, Message> {
    let selected = board == current;
    button(text(label).size(13).color(TEXT))
        .padding([6, 10])
        .on_press(Message::SelectTaskBoard(board))
        .style(move |_, status| {
            menu_button_style(if selected { SELECTED_BG } else { Color::TRANSPARENT }, status)
        })
        .into()
}

fn checklist_board<'a>(proyecto_name: &'a str, tareas: TaskPanel<'a>) -> Element<'a, Message> {
    let items = tareas.of_selected_proyecto();
    let list: Element<'_, Message> = if items.is_empty() {
        text("Este proyecto todavía no tiene tareas.")
            .size(14)
            .color(MUTED)
            .into()
    } else {
        let mut column = column([]).spacing(4).width(Fill);
        for tarea in items {
            column = column.push(task_item(tarea, tareas));
            if tareas.editing == Some(tarea.id())
                && let Some(error) = tareas.edit_error
            {
                column = column.push(text(error).size(12).color(DANGER));
            }
        }
        column.into()
    };

    let mut board = column![
        text(proyecto_name).size(22).color(TEXT),
        board_tabs(tareas.board),
        task_header(),
        scrollable(list).height(Fill).width(Fill),
    ]
    .spacing(12)
    .width(Fill)
    .height(Fill);

    if tareas.creating {
        board = board.push(create_tarea_form(tareas));
    }

    board.into()
}

fn kanban_board<'a>(proyecto_name: &'a str, tareas: TaskPanel<'a>) -> Element<'a, Message> {
    let items = tareas.of_selected_proyecto();
    let mut columns = row([]).spacing(10).width(Fill).height(Fill);
    for column in KanbanColumn::ALL {
        columns = columns.push(kanban_column(column, &items, tareas));
    }

    column![
        text(proyecto_name).size(22).color(TEXT),
        board_tabs(tareas.board),
        columns,
    ]
    .spacing(12)
    .width(Fill)
    .height(Fill)
    .into()
}

fn kanban_column<'a>(
    kanban_col: KanbanColumn,
    items: &[&'a Tarea],
    tareas: TaskPanel<'a>,
) -> Element<'a, Message> {
    let cards: Vec<&'a Tarea> = items
        .iter()
        .copied()
        .filter(|tarea| tarea.column() == Some(kanban_col))
        .collect();

    let list: Element<'_, Message> = if cards.is_empty() {
        text("Sin tareas").size(12).color(MUTED).into()
    } else {
        let mut list = column([]).spacing(6).width(Fill);
        for tarea in cards {
            list = list.push(kanban_card(tarea, tareas));
            if tareas.editing == Some(tarea.id())
                && let Some(error) = tareas.edit_error
            {
                list = list.push(text(error).size(12).color(DANGER));
            }
        }
        list.into()
    };

    let mut body = column![
        row![
            text(kanban_col.label()).size(12).color(MUTED),
            space().width(Fill),
            button(text("+").size(16).color(TEXT))
                .padding([1, 7])
                .on_press(Message::StartCreateKanbanTarea(kanban_col))
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        ]
        .spacing(8)
        .align_y(iced::Center)
        .width(Fill),
        scrollable(list).height(Fill).width(Fill),
    ]
    .spacing(8)
    .width(Fill)
    .height(Fill);

    if tareas.creating && tareas.creating_column == Some(kanban_col) {
        body = body.push(create_tarea_form(tareas));
    }

    let hovered = tareas.dragging.is_some() && tareas.hover_column == Some(kanban_col);
    mouse_area(
        container(body)
            .width(Fill)
            .height(Fill)
            .padding(10)
            .style(move |_| container::Style {
                background: Some(if hovered { MENU_HOVER } else { MENU_BG }.into()),
                border: Border {
                    color: if hovered { SELECTED_BG } else { MENU_BORDER },
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..container::Style::default()
            }),
    )
    .on_enter(Message::HoverKanbanColumn(kanban_col))
    .on_exit(Message::LeaveKanbanColumn(kanban_col))
    .into()
}

fn kanban_card<'a>(tarea: &'a Tarea, tareas: TaskPanel<'a>) -> Element<'a, Message> {
    if tareas.editing == Some(tarea.id()) {
        return task_item(tarea, tareas);
    }

    let dragging = tareas.dragging == Some(tarea.id());
    mouse_area(
        container(
            text(tarea.title())
                .size(13)
                .color(if dragging { MUTED } else { TEXT }),
        )
            .width(Fill)
            .padding([8, 10])
            .style(move |_| container::Style {
                background: Some(if dragging { MENU_HOVER } else { CONTENT_BG }.into()),
                border: Border {
                    color: MENU_BORDER,
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            }),
    )
    .on_press(Message::StartKanbanDrag(tarea.id()))
    .on_right_press(Message::OpenTareaItemMenu(tarea.id()))
    .interaction(if dragging {
        mouse::Interaction::Grabbing
    } else {
        mouse::Interaction::Grab
    })
    .into()
}

fn task_header<'a>() -> Element<'a, Message> {
    row![
        text("Tareas").size(12).color(MUTED),
        space().width(Fill),
        button(text("+").size(16).color(TEXT))
            .padding([1, 7])
            .on_press(Message::StartCreateTarea)
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
    ]
    .spacing(8)
    .align_y(iced::Center)
    .width(Fill)
    .into()
}

fn task_item<'a>(tarea: &'a Tarea, tareas: TaskPanel<'a>) -> Element<'a, Message> {
    if tareas.editing == Some(tarea.id()) {
        return mouse_area(
            container(
                text_input("Título de la tarea", tareas.edit_draft)
                    .id(tareas.rename_input_id)
                    .on_input(Message::TareaRenameChanged)
                    .on_submit(Message::SaveTareaRename)
                    .padding(6)
                    .width(Fill),
            )
            .width(Fill)
            .padding([4, 6])
            .style(|_| container::Style {
                background: Some(MENU_HOVER.into()),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            }),
        )
        .on_right_press(Message::OpenTareaItemMenu(tarea.id()))
        .into();
    }

    let title_color = if tarea.done() { MUTED } else { TEXT };
    mouse_area(
        container(
            row![
                checkbox(tarea.done()).on_toggle({
                    let id = tarea.id();
                    move |_| Message::ToggleTarea(id)
                }),
                rich_text![span::<(), iced::Font>(tarea.title())
                    .strikethrough(tarea.done())
                    .color(title_color)]
                .size(14),
            ]
            .spacing(10)
            .align_y(iced::Center),
        )
        .width(Fill)
        .padding([6, 8])
        .style(|_| container::Style {
            background: Some(Color::TRANSPARENT.into()),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 6.0.into(),
            },
            ..container::Style::default()
        }),
    )
    .on_right_press(Message::OpenTareaItemMenu(tarea.id()))
    .into()
}

fn create_tarea_form<'a>(tareas: TaskPanel<'a>) -> Element<'a, Message> {
    let mut form = column![
        text_input("Título de la tarea", tareas.draft_title)
            .id(tareas.title_input_id)
            .on_input(Message::TareaTitleChanged)
            .on_submit(Message::CreateTarea)
            .padding(8)
            .width(Fill),
        button(text("Crear tarea").size(13))
            .on_press(Message::CreateTarea)
            .padding([8, 10])
            .width(Fill),
    ]
    .spacing(8)
    .width(Fill);

    if let Some(error) = tareas.error {
        form = form.push(text(error).size(12).color(DANGER));
    }

    form.into()
}

fn content_panel<'a>(
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
    tareas: TaskPanel<'a>,
    persist_error: Option<&'a str>,
) -> Element<'a, Message> {
    let entorno = entornos
        .selected
        .and_then(|id| entornos.entornos.iter().find(|entorno| entorno.id() == id));
    let proyecto = proyectos.selected_proyecto();

    let body: Element<'_, Message> = match (entorno, proyecto) {
        (_, Some(proyecto)) => task_board(proyecto.name(), tareas),
        (Some(entorno), None) if proyectos.of_selected_entorno().is_empty() => column![
            text(entorno.name()).size(22).color(TEXT),
            text("Este entorno todavía no tiene proyectos.")
                .size(14)
                .color(MUTED),
        ]
        .spacing(8)
        .into(),
        (Some(entorno), None) => column![
            text(entorno.name()).size(22).color(TEXT),
            text("Selecciona un proyecto de este entorno.")
                .size(14)
                .color(MUTED),
        ]
        .spacing(8)
        .into(),
        (None, None) => column![
            text("Entornos").size(22).color(TEXT),
            text("Crea un entorno como Personal, Trabajo o Pareja para empezar.")
                .size(14)
                .color(MUTED),
        ]
        .spacing(8)
        .into(),
    };

    let content: Element<'_, Message> = if let Some(error) = persist_error {
        column![text(error).size(13).color(DANGER), body]
            .spacing(12)
            .into()
    } else {
        body
    };

    container(content)
        .width(Fill)
        .height(Fill)
        .padding(20)
        .style(|_| container::Style {
            background: Some(CONTENT_BG.into()),
            text_color: Some(TEXT),
            ..container::Style::default()
        })
        .into()
}

fn menu_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(space().width(Fill).height(Fill))
        .on_press(Message::CloseSidebarMenu)
        .on_right_press(Message::CloseSidebarMenu)
        .into()
}

fn menu_panel<'a>(sidebar: &'a Sidebar, menu: &'a ContextMenu) -> Element<'a, Message> {
    let toggle_label = if sidebar.expanded {
        "Contraer"
    } else {
        "Extender"
    };

    let panel = menu_surface(
        column![
            menu_action(toggle_label, "Ctrl+B", Message::ToggleSidebar),
            lado_entry(menu.lado_open),
        ]
        .spacing(2),
        MENU_WIDTH,
    );

    pin(panel).x(menu.x).y(menu.y).into()
}

fn lado_submenu<'a>(sidebar: &'a Sidebar, menu: &'a ContextMenu) -> Element<'a, Message> {
    let (x, y) = menu.submenu_origin(sidebar.window_width, sidebar.window_height);
    let items = SidebarPosition::ALL.map(|position| {
        let selected = position == sidebar.position;
        let label = if selected {
            format!("✓  {position}")
        } else {
            format!("    {position}")
        };

        menu_action_owned(label, position.shortcut_label(), Message::SetSidebarPosition(position))
    });

    let panel = menu_surface(column(items).spacing(2), SUBMENU_WIDTH);
    pin(panel).x(x).y(y).into()
}

fn lado_entry(open: bool) -> Element<'static, Message> {
    let background = if open { MENU_HOVER } else { Color::TRANSPARENT };

    mouse_area(
        button(
            row![
                text("Lado").size(13).color(TEXT),
                space().width(Fill),
                text("▸").size(13).color(MUTED),
            ]
            .align_y(iced::Center),
        )
        .width(Fill)
        .padding([7, 10])
        .on_press(Message::OpenLadoSubmenu)
        .style(move |_, status| menu_button_style(background, status)),
    )
    .on_enter(Message::OpenLadoSubmenu)
    .into()
}

fn menu_action<'a>(label: &'a str, shortcut: &'a str, message: Message) -> Element<'a, Message> {
    button(
        row![
            text(label).size(13).color(TEXT),
            space().width(Fill),
            text(shortcut).size(12).color(MUTED),
        ]
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([7, 10])
    .on_press(message)
    .style(|_, status| menu_button_style(Color::TRANSPARENT, status))
    .into()
}

fn menu_action_owned(label: String, shortcut: &'static str, message: Message) -> Element<'static, Message> {
    button(
        row![
            text(label).size(13).color(TEXT),
            space().width(Fill),
            text(shortcut).size(12).color(MUTED),
        ]
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([7, 10])
    .on_press(message)
    .style(|_, status| menu_button_style(Color::TRANSPARENT, status))
    .into()
}

fn menu_surface<'a>(
    content: impl Into<Element<'a, Message>>,
    width: f32,
) -> Element<'a, Message> {
    iced::widget::opaque(
        container(content)
            .width(Length::Fixed(width))
            .padding(6)
            .style(|_| container::Style {
                background: Some(MENU_BG.into()),
                text_color: Some(TEXT),
                border: Border {
                    color: MENU_BORDER,
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..container::Style::default()
            }),
    )
}

fn menu_button_style(background: Color, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => MENU_HOVER,
        _ => background,
    };

    button::Style {
        background: Some(Background::Color(background)),
        text_color: TEXT,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 6.0.into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}
