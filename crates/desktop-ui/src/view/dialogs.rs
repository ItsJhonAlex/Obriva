use iced::widget::{
    Column, Row, button, column, container, mouse_area, opaque, row, space, stack, text_editor,
};
use iced::{Border, Color, Element, Fill, Length, Padding};
use taskflow_core::{AccentColor, PRESET_ICONS, Priority, Subtarea, Tarea};
use taskflow_ui::picker::{DateField, Picker, TimeField};

use super::agenda::quick_add_projects;
use super::components::{
    Choice, RING, caption, destructive, dot, error_text, field, icon_button, label, labeled,
    outline, pick, primary, quiet, ring, ring_toggle, scroll, section_title, segmented, task_title,
};
use super::panels::{EntornoPanel, ProjectPanel, TaskPanel};
use super::pickers::{date_button, date_panel, recurrence_control, time_button, time_panel};
use crate::app::{CAPTURE_TITLE_ID, Capture, CitaEditor, TaskEditor};
use crate::message::Message;
use crate::motion::Motion;
use crate::theme::*;

const DIALOG_MARGIN: f32 = 24.0;
const DIALOG_PADDING: f32 = 24.0;
/// Notices offered for an appointment, in minutes before it starts.
const REMINDER_MINUTES: [u16; 7] = [0, 5, 10, 15, 30, 60, 1440];

/// What every dialog needs to know about the window around it.
#[derive(Clone, Copy)]
pub(super) struct DialogFrame<'a> {
    pub motion: &'a Motion,
    pub window_height: f32,
}

impl DialogFrame<'_> {
    /// Tallest scrollable body that still leaves the title and the buttons
    /// on screen.
    pub(super) fn body_max_height(self) -> f32 {
        let chrome = 2.0 * (DIALOG_MARGIN + DIALOG_PADDING) + scaled(110.0);
        (self.window_height - chrome).max(120.0)
    }

    /// Scrim plus a centred surface that rises a few pixels while it appears.
    pub(super) fn present<'a>(
        self,
        width: f32,
        on_dismiss: Message,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let visibility = self.motion.dialog_visibility();
        // The content is centred, so twice the offset moves it by the offset.
        let rise = self.motion.dialog_offset() * 2.0;

        let scrim = opaque(
            mouse_area(
                container(space())
                    .width(Fill)
                    .height(Fill)
                    .style(move |_| fill_style(scrim(visibility), 0.0)),
            )
            .on_press(on_dismiss.clone())
            .on_right_press(on_dismiss),
        );
        let surface = opaque(
            container(content)
                .width(Fill)
                .max_width(scaled(width))
                .padding(DIALOG_PADDING)
                .style(|_| dialog_style()),
        );
        stack![
            scrim,
            container(surface)
                .center(Fill)
                .padding(Padding::new(DIALOG_MARGIN).top(DIALOG_MARGIN + rise))
        ]
        .into()
    }
}

/// Buttons at the end of a dialog, aligned to the right.
fn footer<'a>(
    leading: Option<Element<'a, Message>>,
    on_cancel: Message,
    confirm: impl Into<Element<'a, Message>>,
) -> Row<'a, Message> {
    let mut actions = row![].spacing(8).align_y(iced::Center).width(Fill);
    if let Some(leading) = leading {
        actions = actions.push(leading);
    }
    actions
        .push(space().width(Fill))
        .push(quiet(strings().cancel(), text_color(), on_cancel))
        .push(confirm.into())
}

/// Confirmation of something that deletes data.
pub(super) fn confirm_dialog<'a>(
    frame: DialogFrame<'a>,
    title: &'static str,
    detail: String,
    on_confirm: Message,
    on_cancel: Message,
) -> Element<'a, Message> {
    frame.present(
        400.0,
        on_cancel.clone(),
        column![
            section_title(title),
            label(detail, BODY, muted()),
            footer(None, on_cancel, destructive(strings().delete(), on_confirm)),
        ]
        .spacing(16),
    )
}

/// Shown instead of an editor that is about to lose what was typed in it.
pub(super) fn discard_dialog<'a>(frame: DialogFrame<'a>) -> Element<'a, Message> {
    let s = strings();
    let actions = row![
        space().width(Fill),
        quiet(
            s.keep_editing(),
            text_color(),
            Message::CancelDiscardChanges
        ),
        destructive(s.discard(), Message::ConfirmDiscardChanges),
    ]
    .spacing(8)
    .align_y(iced::Center)
    .width(Fill);
    frame.present(
        400.0,
        Message::CancelDiscardChanges,
        column![
            section_title(s.discard_changes()),
            label(s.discard_changes_detail(), BODY, muted()),
            actions,
        ]
        .spacing(16),
    )
}

/// Question about an appointment that repeats: one date or all of them.
fn series_dialog<'a>(
    frame: DialogFrame<'a>,
    title: &'static str,
    detail: String,
    whole_series: Element<'a, Message>,
    only_this_one: Element<'a, Message>,
    on_cancel: Message,
) -> Element<'a, Message> {
    frame.present(
        440.0,
        on_cancel.clone(),
        column![
            section_title(title),
            label(detail, BODY, muted()),
            footer(
                None,
                on_cancel,
                row![whole_series, only_this_one].spacing(8)
            ),
        ]
        .spacing(16),
    )
}

pub(super) fn save_series_dialog<'a>(frame: DialogFrame<'a>) -> Element<'a, Message> {
    let s = strings();
    series_dialog(
        frame,
        s.save_series_title(),
        s.save_series_detail().to_owned(),
        outline(s.whole_series(), Message::SaveCitaSeries).into(),
        primary(s.only_this_one(), Message::SaveCitaOccurrence).into(),
        Message::CancelSaveCita,
    )
}

pub(super) fn delete_series_dialog<'a>(
    frame: DialogFrame<'a>,
    name: &str,
    date: &str,
) -> Element<'a, Message> {
    let s = strings();
    series_dialog(
        frame,
        s.delete_appointment(),
        s.delete_series_detail(name, date),
        quiet(s.whole_series(), danger(), Message::ConfirmDeleteCita).into(),
        destructive(s.only_this_one(), Message::ConfirmDeleteCitaOccurrence).into(),
        Message::CancelDeleteCita,
    )
}

/// Quick capture: title, project and date.
pub(super) fn capture_dialog<'a>(
    frame: DialogFrame<'a>,
    capture: &'a Capture,
    tareas: TaskPanel<'a>,
) -> Element<'a, Message> {
    let s = strings();
    let projects: Vec<_> = quick_add_projects(tareas.workspace())
        .into_iter()
        .map(|(id, name)| Choice::new(id, name))
        .collect();
    if projects.is_empty() {
        return frame.present(
            440.0,
            Message::CloseCapture,
            column![
                section_title(s.new_task()),
                label(s.agenda_no_projects(), BODY, muted()),
                row![
                    space().width(Fill),
                    quiet(s.cancel(), text_color(), Message::CloseCapture)
                ],
            ]
            .spacing(16),
        );
    }

    let date = date_field(
        &capture.due_date,
        Message::CaptureDateChanged,
        Message::SaveCapture,
    );
    let fields = column![
        field(s.tarea_title(), &capture.title)
            .id(CAPTURE_TITLE_ID)
            .size(scaled(BODY))
            .on_input(Message::CaptureTitleChanged)
            .on_submit(Message::SaveCapture),
        labeled(
            s.project_label(),
            pick(
                projects,
                capture.proyecto,
                s.agenda_add_to(),
                false,
                Message::CaptureProyectoChanged,
            ),
        ),
        labeled(
            s.due_date_label(),
            with_date_panel(
                row![date, date_button(DateField::Capture, tareas.picker)],
                DateField::Capture,
                &capture.due_date,
                tareas.picker,
                tareas.today,
            ),
        ),
    ]
    .spacing(16);
    let form = column![
        section_title(s.new_task()),
        container(scroll(fields)).max_height(frame.body_max_height()),
    ];
    let form = with_error(form.spacing(16), capture.error.as_deref()).push(footer(
        None,
        Message::CloseCapture,
        primary(s.create_tarea(), Message::SaveCapture),
    ));
    frame.present(440.0, Message::CloseCapture, form)
}

/// Dots inside rings: the selected colour closes its ring.
fn color_swatch_picker<'a>(
    selected: AccentColor,
    on_select: fn(AccentColor) -> Message,
) -> Element<'a, Message> {
    let swatches = AccentColor::ALL.into_iter().map(|color| {
        let is_selected = color == selected;
        let swatch = accent_swatch(color);
        button(dot(swatch, 14.0))
            .padding(4)
            .on_press(on_select(color))
            .style(move |_, status| {
                let mut style = ghost_button(Color::TRANSPARENT, 11.0, status);
                style.border = Border {
                    color: if is_selected {
                        swatch
                    } else {
                        Color::TRANSPARENT
                    },
                    width: 1.5,
                    radius: 11.0.into(),
                };
                style
            })
            .into()
    });
    row(swatches).spacing(3).wrap().vertical_spacing(3).into()
}

fn icon_picker<'a>(
    selected: Option<&'a str>,
    on_select: fn(Option<String>) -> Message,
) -> Element<'a, Message> {
    let options = std::iter::once(None).chain(PRESET_ICONS.iter().copied().map(Some));
    let icons = options.map(|icon| {
        let is_selected = selected == icon;
        let glyph = label(icon.unwrap_or("∅"), CONTROL, text_color()).line_height(1.0);
        button(container(glyph).center(28.0))
            .padding(0)
            .on_press(on_select(icon.map(str::to_owned)))
            .style(move |_, status| option_button(is_selected, status))
            .into()
    });
    row(icons).spacing(4).wrap().vertical_spacing(4).into()
}

pub(super) fn create_entorno_form<'a>(entornos: EntornoPanel<'a>) -> Element<'a, Message> {
    let form = column![
        field(strings().entorno_name(), entornos.draft_name)
            .id(entornos.name_input_id)
            .on_input(Message::EntornoNameChanged)
            .on_submit(Message::CreateEntorno),
        color_swatch_picker(entornos.draft_color, Message::EntornoColorChanged),
        icon_picker(entornos.draft_icon, Message::EntornoIconChanged),
        primary(strings().create_entorno(), Message::CreateEntorno).width(Fill),
    ];
    with_error(form.spacing(8), entornos.error).into()
}

pub(super) fn create_proyecto_form<'a>(proyectos: ProjectPanel<'a>) -> Element<'a, Message> {
    let form = column![
        field(strings().proyecto_name(), proyectos.draft_name)
            .id(proyectos.name_input_id)
            .on_input(Message::ProyectoNameChanged)
            .on_submit(Message::CreateProyecto),
        color_swatch_picker(proyectos.draft_color, Message::ProyectoColorChanged),
        icon_picker(proyectos.draft_icon, Message::ProyectoIconChanged),
        primary(strings().create_proyecto(), Message::CreateProyecto).width(Fill),
    ];
    with_error(form.spacing(8), proyectos.error).into()
}

pub(super) fn create_tarea_form<'a>(tareas: TaskPanel<'a>) -> Element<'a, Message> {
    let form = column![
        field(strings().tarea_title(), tareas.draft_title)
            .id(tareas.title_input_id)
            .on_input(Message::TareaTitleChanged)
            .on_submit(Message::CreateTarea),
        row![
            space().width(Fill),
            quiet(strings().cancel(), muted(), Message::CloseOverlays),
            primary(strings().create_tarea(), Message::CreateTarea),
        ]
        .spacing(6),
    ];
    with_error(form.spacing(8), tareas.error).into()
}

fn with_error<'a>(form: Column<'a, Message>, error: Option<&'a str>) -> Column<'a, Message> {
    match error {
        Some(error) => form.push(error_text(error)),
        None => form,
    }
}

/// Name, colour and icon of a space or a project.
pub(super) struct AppearanceEditor<'a> {
    pub title: &'static str,
    pub placeholder: &'static str,
    pub input_id: &'static str,
    pub name: &'a str,
    pub color: AccentColor,
    pub icon: Option<&'a str>,
    pub error: Option<&'a str>,
    pub on_name: fn(String) -> Message,
    pub on_color: fn(AccentColor) -> Message,
    pub on_icon: fn(Option<String>) -> Message,
    pub on_save: Message,
    pub on_cancel: Message,
}

pub(super) fn appearance_editor_dialog<'a>(
    frame: DialogFrame<'a>,
    editor: AppearanceEditor<'a>,
) -> Element<'a, Message> {
    let s = strings();
    let body = column![
        section_title(editor.title),
        field(editor.placeholder, editor.name)
            .id(editor.input_id)
            .on_input(editor.on_name)
            .on_submit(editor.on_save.clone()),
        labeled(
            s.color_label(),
            color_swatch_picker(editor.color, editor.on_color)
        ),
        labeled(s.icon_label(), icon_picker(editor.icon, editor.on_icon)),
    ];
    let body = with_error(body.spacing(16), editor.error).push(footer(
        None,
        editor.on_cancel.clone(),
        primary(s.save(), editor.on_save),
    ));
    frame.present(400.0, editor.on_cancel, body)
}

/// Multi-line notes with the same look as single-line fields.
fn notes_editor<'a>(
    content: &'a text_editor::Content,
    on_action: fn(text_editor::Action) -> Message,
) -> Element<'a, Message> {
    text_editor(content)
        .placeholder(strings().notes_placeholder())
        .on_action(on_action)
        .font(font())
        .size(scaled(CONTROL))
        .height(Length::Fixed(scaled(96.0)))
        .padding(10)
        .style(editor_style)
        .into()
}

/// Adds the pending text of a field, same as pressing Enter in it.
fn add_button<'a>(message: Message) -> Element<'a, Message> {
    outline("+", message).into()
}

fn date_field<'a>(
    value: &str,
    on_input: fn(String) -> Message,
    on_submit: Message,
) -> iced::widget::TextInput<'a, Message> {
    field(strings().due_date_placeholder(), value)
        .on_input(on_input)
        .on_submit(on_submit)
}

/// Controls of a date with its month below while it is open.
fn with_date_panel<'a>(
    controls: Row<'a, Message>,
    date: DateField,
    value: &str,
    picker: Option<Picker>,
    today: &str,
) -> Element<'a, Message> {
    column![controls.spacing(6).align_y(iced::Center)]
        .push(date_panel(date, value, picker, today))
        .spacing(8)
        .into()
}

fn subtask_row<'a>(sub: &'a Subtarea, index: usize, total: usize) -> Element<'a, Message> {
    let id = sub.id();
    let fill = if sub.done() { 1.0 } else { 0.0 };
    let mut content = row![
        ring_toggle(fill, None, Message::TaskEditorToggleSubtask(id)),
        container(task_title(sub.title(), sub.done(), CONTROL)).width(Fill),
    ]
    .spacing(4)
    .align_y(iced::Center);
    if index > 0 {
        content = content.push(icon_button(
            "↑",
            muted(),
            Message::TaskEditorMoveSubtask(id, -1),
        ));
    }
    if index + 1 < total {
        content = content.push(icon_button(
            "↓",
            muted(),
            Message::TaskEditorMoveSubtask(id, 1),
        ));
    }
    content
        .push(icon_button(
            "×",
            danger(),
            Message::TaskEditorDeleteSubtask(id),
        ))
        .into()
}

fn subtasks_section<'a>(editor: &'a TaskEditor, subtareas: &'a [Subtarea]) -> Element<'a, Message> {
    let s = strings();
    let total = subtareas.len();
    let done = subtareas.iter().filter(|sub| sub.done()).count();
    let name = if total > 0 {
        format!("{} · {done}/{total}", s.subtasks_label())
    } else {
        s.subtasks_label().to_owned()
    };

    let mut section = column![caption(name)].spacing(4).width(Fill);
    for (index, sub) in subtareas.iter().enumerate() {
        section = section.push(subtask_row(sub, index, total));
    }
    section
        .push(
            row![
                field(s.subtask_placeholder(), &editor.subtask_input)
                    .id(crate::app::TASK_EDITOR_SUBTASK_ID)
                    .on_input(Message::TaskEditorSubtaskInputChanged)
                    .on_submit(Message::TaskEditorAddSubtask),
                add_button(Message::TaskEditorAddSubtask),
            ]
            .spacing(6)
            .align_y(iced::Center),
        )
        .into()
}

pub(super) fn task_detail_dialog<'a>(
    frame: DialogFrame<'a>,
    tarea: &'a Tarea,
    tareas: TaskPanel<'a>,
) -> Element<'a, Message> {
    let s = strings();
    let workspace = tareas.workspace();
    let completed = workspace.is_tarea_completed(tarea);
    let archived = tarea.is_archived();
    let status = if archived {
        s.task_status_archived()
    } else if completed {
        s.task_status_done()
    } else {
        s.task_status_open()
    };

    let mut fields = column![
        task_title(tarea.title(), completed, BODY),
        labeled(s.status_label(), label(status, CONTROL, text_color())),
    ]
    .spacing(16)
    .width(Fill);

    if let Some(proyecto) = workspace.proyecto(tarea.proyecto_id()) {
        fields = fields.push(labeled(
            s.project_label(),
            label(proyecto.name(), CONTROL, text_color()),
        ));
    }
    if let Some(column) = tarea.column_id().and_then(|id| workspace.kanban_column(id)) {
        fields = fields.push(labeled(
            s.column_label(),
            label(s.display_column_name(column.name()), CONTROL, text_color()),
        ));
    }
    if tarea.priority() != Priority::None {
        fields = fields.push(labeled(
            s.priority_label(),
            label(s.priority(tarea.priority()), CONTROL, text_color()),
        ));
    }
    if let Some(date) = tarea.due_date() {
        fields = fields.push(labeled(
            s.due_date_label(),
            label(s.short_date(date, tareas.today), CONTROL, text_color()),
        ));
    }
    if tarea.recurrence().is_recurring() {
        fields = fields.push(labeled(
            s.recurrence_label(),
            label(
                s.recurrence(tarea.recurrence()).into_owned(),
                CONTROL,
                text_color(),
            ),
        ));
    }
    if !tarea.tags().is_empty() {
        let tags = tarea
            .tags()
            .iter()
            .map(|tag| format!("#{tag}"))
            .collect::<Vec<_>>()
            .join("  ");
        fields = fields.push(labeled(s.tags_label(), label(tags, CONTROL, text_color())));
    }
    if !tarea.subtareas().is_empty() {
        let mut section = column![caption(s.subtasks_label())].spacing(4).width(Fill);
        for sub in tarea.subtareas() {
            let fill = if sub.done() { 1.0 } else { 0.0 };
            let mark: Element<'a, Message> = if archived {
                ring(fill, None, RING)
            } else {
                ring_toggle(fill, None, Message::TaskDetailToggleSubtask(sub.id()))
            };
            section = section.push(
                row![
                    mark,
                    container(task_title(sub.title(), sub.done(), CONTROL)).width(Fill),
                ]
                .spacing(4)
                .align_y(iced::Center),
            );
        }
        fields = fields.push(section);
    }
    if !tarea.notes().is_empty() {
        fields = fields.push(labeled(
            s.notes_label(),
            label(tarea.notes(), CONTROL, text_color()).width(Fill),
        ));
    }

    let mut actions = row![quiet(s.close(), text_color(), Message::CloseTaskDetail)]
        .spacing(8)
        .align_y(iced::Center)
        .width(Fill)
        .push(space().width(Fill));
    if !archived {
        let toggle = if completed {
            s.reopen_task()
        } else {
            s.complete_task()
        };
        actions = actions.push(outline(toggle, Message::ToggleTarea(tarea.id())));
    }
    actions = actions.push(primary(s.edit(), Message::OpenTaskEditor(tarea.id())));

    let body = column![
        section_title(s.task_detail_title()),
        container(scroll(fields)).max_height(frame.body_max_height()),
        actions,
    ]
    .spacing(16);
    frame.present(540.0, Message::CloseTaskDetail, body)
}

pub(super) fn task_editor_dialog<'a>(
    frame: DialogFrame<'a>,
    editor: &'a TaskEditor,
    subtareas: &'a [Subtarea],
    tareas: TaskPanel<'a>,
) -> Element<'a, Message> {
    let s = strings();
    let priorities = segmented(Priority::ALL.into_iter().map(|priority| {
        (
            s.priority(priority),
            editor.priority == priority,
            Message::TaskEditorPriorityChanged(priority),
        )
    }));
    let recurrences = recurrence_control(editor.recurrence, Message::TaskEditorRecurrenceChanged);
    let due = with_date_panel(
        row![
            date_field(
                &editor.due_date,
                Message::TaskEditorDueDateChanged,
                Message::SaveTaskEditor
            ),
            date_button(DateField::TaskDue, tareas.picker),
            outline(s.today(), Message::TaskEditorSetDueToday),
            outline(s.tomorrow(), Message::TaskEditorSetDueTomorrow),
            quiet(s.clear_filters(), muted(), Message::TaskEditorClearDue),
        ],
        DateField::TaskDue,
        &editor.due_date,
        tareas.picker,
        tareas.today,
    );

    let mut tags = column![
        row![
            field(s.tag_placeholder(), &editor.tag_input)
                .id(tareas.editor_tag_input_id)
                .on_input(Message::TaskEditorTagInputChanged)
                .on_submit(Message::TaskEditorAddTag),
            add_button(Message::TaskEditorAddTag),
        ]
        .spacing(6)
        .align_y(iced::Center),
    ]
    .spacing(6);
    if !editor.tags.is_empty() {
        let chips = editor.tags.iter().map(|tag| {
            button(label(format!("#{tag}  ×"), META, text_color()))
                .padding([4, 8])
                .on_press(Message::TaskEditorRemoveTag(tag.clone()))
                .style(|_, status| ghost_button(selected_bg(), RADIUS_CHIP, status))
                .into()
        });
        tags = tags.push(row(chips).spacing(6).wrap().vertical_spacing(6));
    }

    let fields = column![
        labeled(
            s.tarea_title(),
            field(s.tarea_title(), &editor.title)
                .id(tareas.editor_title_input_id)
                .size(scaled(BODY))
                .on_input(Message::TaskEditorTitleChanged)
                .on_submit(Message::SaveTaskEditor)
        ),
        labeled(s.priority_label(), priorities),
        labeled(s.due_date_label(), due),
        labeled(s.recurrence_label(), recurrences),
        labeled(s.tags_label(), tags),
        subtasks_section(editor, subtareas),
        labeled(
            s.notes_label(),
            notes_editor(&editor.notes, Message::TaskEditorNotesAction)
        ),
    ]
    .spacing(16);

    let form = column![
        section_title(s.edit_task()),
        container(scroll(fields)).max_height(frame.body_max_height()),
    ];
    let form = with_error(form.spacing(16), editor.error.as_deref()).push(footer(
        None,
        Message::CloseTaskEditor,
        primary(s.save(), Message::SaveTaskEditor),
    ));
    frame.present(540.0, Message::CloseTaskEditor, form)
}

/// Last day of an appointment that repeats.
fn repeat_until<'a>(editor: &'a CitaEditor, tareas: TaskPanel<'a>) -> Element<'a, Message> {
    let input = date_field(
        &editor.until,
        Message::CitaEditorUntilChanged,
        Message::SaveCitaEditor,
    );
    labeled(
        strings().repeat_until_label(),
        with_date_panel(
            row![input, date_button(DateField::CitaUntil, tareas.picker)],
            DateField::CitaUntil,
            &editor.until,
            tareas.picker,
            tareas.today,
        ),
    )
}

fn reminder_pick<'a>(current: Option<u16>) -> Element<'a, Message> {
    let mut options = vec![None];
    options.extend(REMINDER_MINUTES.map(Some));
    // A backup can bring a notice that is not in the list.
    if !options.contains(&current) {
        options.push(current);
        options.sort();
    }
    let options = options
        .into_iter()
        .map(|notice| Choice::new(notice, strings().reminder_option(notice)))
        .collect();
    pick(
        options,
        Some(current),
        "",
        false,
        Message::CitaEditorReminderChanged,
    )
}

pub(super) fn cita_editor_dialog<'a>(
    frame: DialogFrame<'a>,
    editor: &'a CitaEditor,
    entornos: &'a [taskflow_core::Entorno],
    proyectos: &'a [taskflow_core::Proyecto],
    ids: TaskPanel<'a>,
) -> Element<'a, Message> {
    let s = strings();
    let heading = if editor.editing_id.is_some() {
        s.edit_appointment_title()
    } else {
        s.new_appointment_title()
    };
    let picker = ids.picker;
    let date = with_date_panel(
        row![
            date_field(
                &editor.date,
                Message::CitaEditorDateChanged,
                Message::SaveCitaEditor
            )
            .id(ids.cita_date_input_id),
            date_button(DateField::CitaDate, picker),
            outline(s.today(), Message::CitaEditorSetDateToday),
            outline(s.tomorrow(), Message::CitaEditorSetDateTomorrow),
        ],
        DateField::CitaDate,
        &editor.date,
        picker,
        ids.today,
    );
    let start = row![
        field("09:00", &editor.start_time)
            .id(ids.cita_start_input_id)
            .on_input(Message::CitaEditorStartTimeChanged)
            .on_submit(Message::SaveCitaEditor),
        time_button(TimeField::CitaStart, picker),
    ];
    let end = row![
        field("10:00", &editor.end_time)
            .id(ids.cita_end_input_id)
            .on_input(Message::CitaEditorEndTimeChanged)
            .on_submit(Message::SaveCitaEditor),
        time_button(TimeField::CitaEnd, picker),
    ];
    let clock = match picker {
        Some(Picker::Time(TimeField::CitaStart)) => Some(time_panel(&editor.start_time)),
        Some(Picker::Time(TimeField::CitaEnd)) => Some(time_panel(&editor.end_time)),
        _ => None,
    };
    let times = column![
        row![
            labeled(
                s.appointment_start_label(),
                start.spacing(6).align_y(iced::Center)
            ),
            labeled(
                s.appointment_end_label(),
                end.spacing(6).align_y(iced::Center)
            ),
        ]
        .spacing(12)
    ]
    .push(clock)
    .spacing(8);

    let mut fields = column![
        field(s.appointment_title_placeholder(), &editor.title)
            .id(ids.cita_title_input_id)
            .size(scaled(BODY))
            .on_input(Message::CitaEditorTitleChanged)
            .on_submit(Message::SaveCitaEditor),
        labeled(s.appointment_date_label(), date),
        times,
        labeled(
            s.recurrence_label(),
            recurrence_control(editor.recurrence, Message::CitaEditorRecurrenceChanged)
        ),
    ]
    .push(
        editor
            .recurrence
            .is_recurring()
            .then(|| repeat_until(editor, ids)),
    )
    .push(labeled(s.reminder_label(), reminder_pick(editor.reminder)))
    .push(labeled(
        s.appointment_location_label(),
        field(s.appointment_location_placeholder(), &editor.location)
            .id(ids.cita_location_input_id)
            .on_input(Message::CitaEditorLocationChanged)
            .on_submit(Message::SaveCitaEditor),
    ))
    .spacing(16);

    if entornos.len() > 1 {
        let spaces = entornos
            .iter()
            .map(|entorno| Choice::new(entorno.id(), entorno.name()))
            .collect();
        fields = fields.push(labeled(
            s.appointment_space_label(),
            pick(
                spaces,
                Some(editor.entorno_id),
                "",
                false,
                Message::CitaEditorEntornoChanged,
            ),
        ));
    }

    let mut projects: Vec<Choice<Option<taskflow_core::ProyectoId>>> = proyectos
        .iter()
        .filter(|proyecto| proyecto.entorno_id() == editor.entorno_id && !proyecto.is_archived())
        .map(|proyecto| Choice::new(Some(proyecto.id()), proyecto.name()))
        .collect();
    if !projects.is_empty() {
        projects.insert(0, Choice::new(None, s.appointment_no_project()));
        fields = fields.push(labeled(
            s.appointment_project_label(),
            pick(
                projects,
                Some(editor.proyecto_id),
                "",
                false,
                Message::CitaEditorProyectoChanged,
            ),
        ));
    }

    let fields = fields
        .push(labeled(
            s.appointment_color_label(),
            color_swatch_picker(editor.color, Message::CitaEditorColorChanged),
        ))
        .push(labeled(
            s.notes_label(),
            notes_editor(&editor.notes, Message::CitaEditorNotesAction),
        ));

    let delete = editor
        .editing_id
        .is_some()
        .then(|| quiet(s.delete(), danger(), Message::DeleteCitaEditor).into());
    let form = column![
        section_title(heading),
        container(scroll(fields)).max_height(frame.body_max_height()),
    ];
    let form = with_error(form.spacing(16), editor.error.as_deref()).push(footer(
        delete,
        Message::CloseCitaEditor,
        primary(s.save(), Message::SaveCitaEditor),
    ));
    frame.present(520.0, Message::CloseCitaEditor, form)
}
