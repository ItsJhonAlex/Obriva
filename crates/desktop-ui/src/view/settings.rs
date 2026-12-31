use std::borrow::Cow;
use std::path::Path;

use iced::widget::text::Wrapping;
use iced::widget::{button, column, container, row, space};
use iced::{Color, Element, Fill, Length, Padding, border};
use taskflow_core::{Priority, TaskBoard};
use taskflow_ui::layout::Viewport;
use taskflow_ui::settings::{Category, Layout, NAV_GAP, NAV_WIDTH, key_combinations};

use super::changelog::support_view;
use super::components::{
    Choice, Icon, Meta, bar, caption, destructive, dot, field, hairline, icon, icon_button, label,
    meta_line, outline, outline_action, page_title, pick, primary, quiet, quiet_action, scroll,
    section_title, segmented, strong,
};
use crate::message::Message;
use crate::settings::{
    AppSettings, BackupEntry, BackupKind, DAILY_BACKUPS_KEPT, LanguageSetting, StartupView,
    ThemeSettingPref, WorkspaceStats, backup_origin,
};
use crate::theme::*;

/// Hours offered for the daily reminder of due tasks.
const TASK_REMINDER_HOURS: [u8; 9] = [7, 8, 9, 10, 12, 15, 18, 20, 21];
const CARD_PADDING: [u16; 2] = [14, 16];

#[derive(Clone, Copy)]
pub struct SettingsPanel<'a> {
    pub settings: &'a AppSettings,
    pub category: Category,
    pub today: &'a str,
    pub link_failed: bool,
    pub viewport: Viewport,
    pub look_active: bool,
    pub stats: WorkspaceStats,
    pub unreadable_citas: usize,
    pub db_path: &'a str,
    pub notice: Option<&'a SettingsNotice>,
    pub backups: &'a [BackupEntry],
    pub restore_confirm: Option<&'a Path>,
    pub import_path: &'a str,
    pub can_undo: bool,
    pub can_redo: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsNotice {
    BackupSaved(String),
    BackupFailed,
    OpenFolderFailed,
    SettingsSaveFailed,
    ImportRestored {
        file: String,
        safety_backup: String,
    },
    ImportFailed(crate::settings::BackupImportError),
    ImportPathEmpty,
    McpConfigCopied,
    McpConfigFailed,
    /// Turning access off could not be saved.
    McpStillAllowed,
}

pub(super) fn settings_view<'a>(panel: SettingsPanel<'a>) -> Element<'a, Message> {
    let layout = Layout::of(panel.viewport);
    let groups = match panel.category {
        Category::General => general_page(panel, layout),
        Category::Tasks => tasks_page(panel, layout),
        Category::Assistants => assistants_page(panel, layout),
        Category::Data => data_page(panel, layout),
        Category::About => about_page(panel),
    };
    let page =
        scroll(container(column(groups).spacing(24).width(Fill)).padding(Padding::ZERO.bottom(8)))
            .id(crate::app::SETTINGS_PAGE_ID)
            .height(Fill);

    // The notice stays outside the scroll area: the action that caused it may
    // be far below. It shares a slot with the title, because moving the scroll
    // area to another slot would send it back to the top.
    let mut header = column![page_title(strings().settings_title())]
        .spacing(16)
        .width(Fill);
    let body: Element<'a, Message> = if layout.side_nav {
        let entries = Category::ALL.map(|category| nav_entry(category, panel.category));
        row![
            column(entries).spacing(2).width(scaled(NAV_WIDTH)),
            column![section_title(category_name(panel.category)), page]
                .spacing(16)
                .width(Fill)
                .height(Fill),
        ]
        .spacing(scaled(NAV_GAP))
        .height(Fill)
        .into()
    } else {
        let tabs = Category::ALL.map(|category| tab(category, panel.category));
        header = header.push(
            column![
                row(tabs).spacing(4).wrap().vertical_spacing(4),
                hairline(false)
            ]
            .width(Fill),
        );
        page.into()
    };

    container(
        column![header.push(panel.notice.map(notice_banner)), body]
            .spacing(20)
            .width(Fill)
            .height(Fill),
    )
    .max_width(scaled(layout.max_width))
    .into()
}

// --- Navigation ----------------------------------------------------------

fn category_name(category: Category) -> &'static str {
    let s = strings();
    match category {
        Category::General => s.settings_general(),
        Category::Tasks => s.settings_tasks(),
        Category::Assistants => s.settings_assistants(),
        Category::Data => s.settings_data(),
        Category::About => s.settings_about(),
    }
}

fn category_icon(category: Category) -> Icon {
    match category {
        Category::General => Icon::Settings,
        Category::Tasks => Icon::Tasks,
        Category::Assistants => Icon::Assistant,
        Category::Data => Icon::Data,
        Category::About => Icon::Info,
    }
}

fn nav_entry<'a>(category: Category, current: Category) -> Element<'a, Message> {
    let selected = category == current;
    let (mark, ink, resting) = if selected {
        (accent_mark(), accent_ink(), selected_bg())
    } else {
        (Color::TRANSPARENT, muted(), Color::TRANSPARENT)
    };
    let name = if selected {
        strong(category_name(category), CONTROL, text_color())
    } else {
        label(category_name(category), CONTROL, text_color())
    };
    button(
        row![
            bar(mark, scaled(16.0)),
            container(icon(category_icon(category), BODY).color(ink)).center_x(scaled(18.0)),
            name.width(Fill),
        ]
        .spacing(8)
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([8, 6])
    .on_press(Message::SelectSettingsCategory(category))
    .style(move |_, status| ghost_button(resting, RADIUS_CONTROL, status))
    .into()
}

fn tab<'a>(category: Category, current: Category) -> Element<'a, Message> {
    let selected = category == current;
    let (ink, mark) = if selected {
        (text_color(), accent_mark())
    } else {
        (muted(), Color::TRANSPARENT)
    };
    let name = if selected {
        strong(category_name(category), CONTROL, ink)
    } else {
        label(category_name(category), CONTROL, ink)
    };
    let entry = button(
        row![
            icon(category_icon(category), CONTROL).color(if selected { accent_ink() } else { ink }),
            name
        ]
        .spacing(8)
        .align_y(iced::Center),
    )
    .padding([8, 10])
    .on_press(Message::SelectSettingsCategory(category))
    .style(|_, status| ghost_button(Color::TRANSPARENT, RADIUS_CONTROL, status));
    // A column that shrinks to its widest child also sizes the line under it.
    column![
        entry,
        container(space())
            .width(Fill)
            .height(2)
            .style(move |_| fill_style(mark, 1.0)),
    ]
    .width(Length::Shrink)
    .into()
}

// --- Building blocks -----------------------------------------------------

/// Titled card with one setting per row.
fn group<'a>(title: &'static str, rows: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    column![strong(title, CONTROL, muted()), card(rows)]
        .spacing(8)
        .width(Fill)
        .into()
}

fn card<'a>(rows: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    let mut content = column![].width(Fill);
    for (index, content_row) in rows.into_iter().enumerate() {
        if index > 0 {
            content = content.push(hairline(false));
        }
        content = content.push(container(content_row).width(Fill).padding(CARD_PADDING));
    }
    container(content)
        .width(Fill)
        .padding(1)
        .style(|_| group_style())
        .into()
}

fn described<'a>(name: &'static str, hint: impl Into<Cow<'a, str>>) -> Element<'a, Message> {
    column![
        strong(name, BODY, text_color()),
        label(hint, META, muted()).wrapping(Wrapping::WordOrGlyph),
    ]
    .spacing(3)
    .width(Fill)
    .into()
}

/// Name and description on the left and control on the right, or stacked
/// when narrow.
fn setting<'a>(
    layout: Layout,
    name: &'static str,
    hint: impl Into<Cow<'a, str>>,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let text = described(name, hint);
    if layout.rows {
        row![text, control.into()]
            .spacing(20)
            .align_y(iced::Center)
            .into()
    } else {
        column![text, control.into()].spacing(10).into()
    }
}

/// Control that needs the whole width, under its name.
fn stacked<'a>(
    name: &'static str,
    hint: impl Into<Cow<'a, str>>,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    column![described(name, hint), control.into()]
        .spacing(10)
        .into()
}

fn switch<'a>(on: bool, set: fn(bool) -> Message) -> Element<'a, Message> {
    let s = strings();
    segmented([
        (s.settings_off(), !on, set(false)),
        (s.settings_on(), on, set(true)),
    ])
}

// --- Pages ---------------------------------------------------------------

fn general_page<'a>(panel: SettingsPanel<'a>, layout: Layout) -> Vec<Element<'a, Message>> {
    let s = strings();
    let settings = panel.settings;
    let mut appearance = vec![
        setting(
            layout,
            s.settings_language(),
            s.settings_language_hint(),
            segmented(LanguageSetting::ALL.into_iter().map(|option| {
                (
                    s.settings_language_option(option),
                    settings.language == option,
                    Message::SetLanguageSetting(option),
                )
            })),
        ),
        setting(
            layout,
            s.settings_theme(),
            s.settings_theme_hint(),
            segmented(ThemeSettingPref::ALL.into_iter().map(|option| {
                (
                    s.settings_theme_option(option),
                    settings.theme == option,
                    Message::SetThemeSetting(option),
                )
            })),
        ),
    ];
    if panel.look_active {
        appearance.push(caption(s.settings_look_active_note()).into());
    }
    let startup = segmented(StartupView::ALL.into_iter().map(|option| {
        (
            s.settings_startup_option(option),
            settings.startup_view == option,
            Message::SetStartupView(option),
        )
    }));
    vec![
        group(s.settings_appearance(), appearance),
        group(
            s.settings_startup(),
            vec![stacked(
                s.settings_startup_view(),
                s.settings_startup_view_hint(),
                startup,
            )],
        ),
        group(
            s.changelog_title(),
            vec![
                setting(
                    layout,
                    s.settings_show_changelog(),
                    s.settings_show_changelog_hint(),
                    switch(settings.show_changelog, Message::SetShowChangelog),
                ),
                setting(
                    layout,
                    s.settings_changelog_history(),
                    s.settings_changelog_open_hint(),
                    outline(s.changelog_open(), Message::OpenChangelog),
                ),
            ],
        ),
    ]
}

fn tasks_page<'a>(panel: SettingsPanel<'a>, layout: Layout) -> Vec<Element<'a, Message>> {
    let s = strings();
    let settings = panel.settings;
    let priorities = Priority::ALL
        .into_iter()
        .map(|priority| Choice::new(priority, s.priority(priority)))
        .collect();
    vec![
        group(
            s.settings_defaults(),
            vec![
                setting(
                    layout,
                    s.settings_default_board(),
                    s.settings_default_board_hint(),
                    segmented([
                        (
                            s.checklist(),
                            settings.default_board == TaskBoard::Checklist,
                            Message::SetDefaultBoard(TaskBoard::Checklist),
                        ),
                        (
                            s.kanban(),
                            settings.default_board == TaskBoard::Kanban,
                            Message::SetDefaultBoard(TaskBoard::Kanban),
                        ),
                    ]),
                ),
                setting(
                    layout,
                    s.settings_default_priority(),
                    s.settings_default_priority_hint(),
                    pick(
                        priorities,
                        Some(settings.default_priority),
                        "",
                        false,
                        Message::SetDefaultPriority,
                    ),
                ),
            ],
        ),
        group(
            s.settings_agenda_group(),
            vec![
                setting(
                    layout,
                    s.settings_agenda_completed(),
                    s.settings_agenda_completed_hint(),
                    switch(
                        settings.agenda_show_completed,
                        Message::SetAgendaShowCompletedDefault,
                    ),
                ),
                setting(
                    layout,
                    s.settings_task_reminder(),
                    s.settings_task_reminder_hint(),
                    task_reminder_pick(settings.task_reminder_hour),
                ),
            ],
        ),
    ]
}

fn task_reminder_pick<'a>(current: Option<u8>) -> Element<'a, Message> {
    let mut hours = vec![None];
    hours.extend(TASK_REMINDER_HOURS.map(Some));
    // The settings file accepts any hour.
    if !hours.contains(&current) {
        hours.push(current);
        hours.sort();
    }
    let options = hours
        .into_iter()
        .map(|hour| {
            let name = match hour {
                Some(hour) => format!("{hour:02}:00"),
                None => strings().settings_off().to_owned(),
            };
            Choice::new(hour, name)
        })
        .collect();
    pick(
        options,
        Some(current),
        "",
        false,
        Message::SetTaskReminderHour,
    )
}

fn assistants_page<'a>(panel: SettingsPanel<'a>, layout: Layout) -> Vec<Element<'a, Message>> {
    let s = strings();
    let allowed = panel.settings.mcp_access;
    let copy_hint = if allowed {
        s.settings_mcp_copy_hint()
    } else {
        s.settings_mcp_connect_off()
    };
    vec![group(
        s.settings_mcp_group(),
        vec![
            setting(
                layout,
                s.settings_mcp_access(),
                s.settings_mcp_hint(),
                switch(allowed, Message::SetMcpAccess),
            ),
            setting(
                layout,
                s.settings_mcp_connect(),
                copy_hint,
                outline_action(
                    Icon::Copy,
                    s.settings_mcp_copy(),
                    allowed.then_some(Message::CopyMcpConfig),
                ),
            ),
        ],
    )]
}

fn data_page<'a>(panel: SettingsPanel<'a>, layout: Layout) -> Vec<Element<'a, Message>> {
    let s = strings();
    let stats = panel.stats;
    let counts = [
        (s.entornos(), stats.espacios),
        (s.proyectos(), stats.proyectos),
        (s.settings_open_tasks(), stats.open_tasks),
        (s.settings_completed_tasks(), stats.completed_tasks),
        (s.citas_section(), stats.citas),
    ];
    let figure = |(name, count): (&'static str, usize)| -> Element<'a, Message> {
        column![
            strong(count.to_string(), TITLE - 2.0, text_color()),
            caption(name)
        ]
        .spacing(2)
        .width(Fill)
        .into()
    };
    let per_row = if layout.rows { 5 } else { 3 };
    let figures = counts
        .chunks(per_row)
        .map(|chunk| row(chunk.iter().copied().map(figure)).spacing(12).into());
    let mut summary = vec![column(figures).spacing(14).into()];
    if panel.unreadable_citas > 0 {
        summary.push(caption(s.settings_unreadable_citas(panel.unreadable_citas)).into());
    }
    summary.push(setting(
        layout,
        s.settings_database(),
        panel.db_path,
        outline_action(
            Icon::Folder,
            s.settings_open_folder(),
            Message::OpenDataFolder,
        ),
    ));

    let mut backups = vec![setting(
        layout,
        s.settings_backups_found(),
        s.settings_auto_backup_hint(DAILY_BACKUPS_KEPT),
        row![
            quiet_action(
                Icon::Refresh,
                s.settings_refresh_backups(),
                muted(),
                Message::RefreshBackups
            ),
            primary(s.settings_create_backup(), Message::CreateJsonBackup),
        ]
        .spacing(8)
        .align_y(iced::Center),
    )];
    if panel.backups.is_empty() {
        backups.push(label(s.settings_no_backups(), CONTROL, muted()).into());
    }
    backups.extend(panel.backups.iter().map(|entry| {
        let confirming = panel.restore_confirm == Some(entry.path.as_path());
        backup_row(entry, panel.today, confirming)
    }));

    vec![
        card(summary),
        group(s.settings_backups(), backups),
        group(s.settings_import(), vec![import_from_path(panel)]),
        group(
            s.settings_history(),
            vec![setting(
                layout,
                s.settings_history_name(),
                s.settings_history_hint(),
                row![
                    outline_action(
                        Icon::Undo,
                        s.undo(),
                        panel.can_undo.then_some(Message::Undo)
                    ),
                    outline_action(
                        Icon::Redo,
                        s.redo(),
                        panel.can_redo.then_some(Message::Redo)
                    ),
                ]
                .spacing(8),
            )],
        ),
    ]
}

fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

/// Kind and date of a backup, or its file name if Obriva did not name it.
fn backup_name<'a>(entry: &'a BackupEntry, today: &str) -> Element<'a, Message> {
    let s = strings();
    let size = Meta::new(format_size(entry.size));
    let (title, meta) = match backup_origin(&entry.filename) {
        Some(origin) => {
            let kind = match origin.kind {
                BackupKind::Manual => s.settings_backup_manual(),
                BackupKind::Daily => s.settings_backup_daily(),
                BackupKind::BeforeImport => s.settings_backup_before_import(),
                BackupKind::BeforeDelete => s.settings_backup_before_delete(),
            };
            let date = if origin.date == today {
                s.today().to_owned()
            } else {
                s.short_date(&origin.date, today)
            };
            let when = match origin.time {
                Some(time) => format!("{date}, {time}"),
                None => date,
            };
            (kind, vec![Meta::new(when), size])
        }
        None => (entry.filename.as_str(), vec![size]),
    };
    column![
        label(title, BODY, text_color()).wrapping(Wrapping::WordOrGlyph),
        meta_line(meta),
    ]
    .spacing(3)
    .width(Fill)
    .into()
}

fn backup_row<'a>(entry: &'a BackupEntry, today: &str, confirming: bool) -> Element<'a, Message> {
    let s = strings();
    let name = backup_name(entry, today);
    if !confirming {
        return row![
            name,
            outline(
                s.settings_restore(),
                Message::RequestRestoreBackup(entry.path.clone())
            )
        ]
        .spacing(12)
        .align_y(iced::Center)
        .into();
    }
    column![
        name,
        container(
            row![
                label(s.settings_restore_question(), CONTROL, danger()).width(Fill),
                quiet(
                    s.settings_cancel_restore(),
                    text_color(),
                    Message::CancelRestoreBackup
                ),
                destructive(s.settings_confirm_restore(), Message::ConfirmRestoreBackup),
            ]
            .spacing(8)
            .align_y(iced::Center),
        )
        .padding(12)
        .style(|_| well_style(RADIUS_CONTROL)),
    ]
    .spacing(10)
    .into()
}

fn import_from_path<'a>(panel: SettingsPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let form = row![
        field(s.settings_import_path_placeholder(), panel.import_path)
            .id(crate::app::IMPORT_PATH_ID)
            .on_input(Message::ImportPathChanged)
            .on_submit(Message::ImportBackupFromPath),
        outline(s.settings_import_from_path(), Message::ImportBackupFromPath),
    ]
    .spacing(8)
    .align_y(iced::Center);
    stacked(
        s.settings_import_path_label(),
        s.settings_import_hint(),
        form,
    )
}

fn about_page<'a>(panel: SettingsPanel<'a>) -> Vec<Element<'a, Message>> {
    let s = strings();
    let app = row![
        column![
            section_title(s.app_name()),
            meta_line(vec![
                Meta::new(format!(
                    "{} {}",
                    s.settings_version(),
                    env!("CARGO_PKG_VERSION")
                )),
                Meta::new(format!("{} MIT", s.settings_license())),
            ]),
        ]
        .spacing(4)
        .width(Fill),
        outline(s.changelog_open(), Message::OpenChangelog),
    ]
    .spacing(14)
    .align_y(iced::Center);
    vec![
        card(vec![app.into()]),
        support_view(panel.link_failed),
        shortcuts_group(),
    ]
}

fn shortcuts_group<'a>() -> Element<'a, Message> {
    let s = strings();
    let shortcuts: [(&'static str, &'static str); 14] = [
        ("Ctrl+K", s.shortcut_palette()),
        ("Ctrl+N", s.shortcut_capture()),
        ("Ctrl+F", s.shortcut_search()),
        ("← ↑ → ↓", s.shortcut_navigate()),
        (s.space_key(), s.shortcut_toggle()),
        ("Ctrl+Z", s.shortcut_undo()),
        ("Ctrl+Y / Ctrl+Shift+Z", s.shortcut_redo()),
        ("Ctrl+Shift+T", s.shortcut_agenda()),
        ("Ctrl+Shift+C", s.shortcut_calendar()),
        ("Ctrl+,", s.shortcut_settings()),
        ("Ctrl+B", s.shortcut_sidebar()),
        ("Ctrl+Alt+← ↑ → ↓", s.shortcut_sidebar_position()),
        ("Esc", s.shortcut_escape()),
        ("Enter", s.shortcut_enter()),
    ];
    let rows = shortcuts.into_iter().map(|(keys, description)| {
        let mut combinations = row![].spacing(6).align_y(iced::Center);
        for (index, keys) in key_combinations(keys).into_iter().enumerate() {
            if index > 0 {
                combinations = combinations.push(caption("/"));
            }
            combinations = combinations.push(row(keys.into_iter().map(key_cap)).spacing(3));
        }
        row![
            label(description, CONTROL, text_color()).width(Fill),
            combinations
        ]
        .spacing(12)
        .align_y(iced::Center)
        .into()
    });
    group(
        s.settings_shortcuts(),
        vec![column(rows).spacing(10).width(Fill).into()],
    )
}

fn key_cap<'a>(key: &'static str) -> Element<'a, Message> {
    container(strong(key, META, text_color()))
        .padding([2, 7])
        .style(|_| container::Style {
            background: Some(tinted_card(text_color(), 0.06).into()),
            border: border::rounded(RADIUS_CHIP)
                .color(border_color())
                .width(1.0),
            ..container::Style::default()
        })
        .into()
}

/// Result of the last action. The dot carries the colour, errors also the text.
fn notice_banner(notice: &SettingsNotice) -> Element<'_, Message> {
    let s = strings();
    let (message, failed) = match notice {
        SettingsNotice::BackupSaved(file) => (s.settings_backup_saved(file), false),
        SettingsNotice::BackupFailed => (s.settings_backup_failed().to_owned(), true),
        SettingsNotice::OpenFolderFailed => (s.settings_open_folder_failed().to_owned(), true),
        SettingsNotice::SettingsSaveFailed => (s.settings_save_failed().to_owned(), true),
        SettingsNotice::ImportRestored {
            file,
            safety_backup,
        } => (s.settings_import_restored(file, safety_backup), false),
        SettingsNotice::ImportFailed(error) => (s.settings_import_failed(error), true),
        SettingsNotice::ImportPathEmpty => (s.settings_import_path_empty().to_owned(), true),
        SettingsNotice::McpConfigCopied => (s.settings_mcp_copied().to_owned(), false),
        SettingsNotice::McpConfigFailed => (s.settings_mcp_copy_failed().to_owned(), true),
        SettingsNotice::McpStillAllowed => (s.settings_mcp_still_allowed().to_owned(), true),
    };
    let (mark, ink) = if failed {
        (danger(), danger())
    } else {
        (accent_mark(), text_color())
    };
    container(
        row![
            dot(mark, 8.0),
            label(message, CONTROL, ink).width(Fill),
            icon_button("×", muted(), Message::DismissSettingsNotice),
        ]
        .spacing(10)
        .align_y(iced::Center),
    )
    .padding([6, 12])
    .style(|_| well_style(RADIUS_CONTROL))
    .into()
}
