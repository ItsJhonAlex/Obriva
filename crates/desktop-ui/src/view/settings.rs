use std::path::Path;

use iced::widget::text::Wrapping;
use iced::widget::{column, container, row};
use iced::{Element, Fill, Length};
use taskflow_core::{Priority, TaskBoard};
use taskflow_ui::layout::{SETTINGS_WIDTH, Viewport};

use super::components::{
    Choice, Meta, caption, destructive, dot, field, hairline, icon_button, label, labeled,
    meta_line, outline, page_title, pick, primary, quiet, scroll, section_title, segmented, strong,
};
use crate::message::Message;
use crate::settings::{
    AppSettings, BackupEntry, DAILY_BACKUPS_KEPT, LanguageSetting, StartupView, ThemeSettingPref,
    WorkspaceStats,
};
use crate::theme::*;

/// Below this width each control moves under its name.
const SETTING_ROW_WIDTH: f32 = 600.0;
/// Hours offered for the daily reminder of due tasks.
const TASK_REMINDER_HOURS: [u8; 9] = [7, 8, 9, 10, 12, 15, 18, 20, 21];

#[derive(Clone, Copy)]
pub struct SettingsPanel<'a> {
    pub settings: &'a AppSettings,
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
    ImportRestored { file: String, safety_backup: String },
    ImportFailed(crate::settings::BackupImportError),
    ImportPathEmpty,
    McpConfigCopied,
    McpConfigFailed,
    /// Turning access off could not be saved.
    McpStillAllowed,
}

pub(super) fn settings_view<'a>(panel: SettingsPanel<'a>) -> Element<'a, Message> {
    let sections = [
        general_section(panel),
        tasks_section(panel),
        assistants_section(panel),
        data_section(panel),
        history_section(panel),
        shortcuts_section(),
        about_section(),
    ];
    let mut content = column([]).spacing(24).width(Fill);
    for (index, section) in sections.into_iter().enumerate() {
        if index > 0 {
            content = content.push(hairline(false));
        }
        content = content.push(section);
    }

    // The notice stays outside the scroll area: the action that caused it may
    // be far below. It shares a slot with the title, because moving the scroll
    // area to another slot would send it back to the top.
    container(
        column![
            column![page_title(strings().settings_title())]
                .push(panel.notice.map(notice_banner))
                .spacing(16)
                .width(Fill),
            scroll(content).height(Fill),
        ]
        .spacing(16)
        .width(Fill)
        .height(Fill),
    )
    .max_width(scaled(SETTINGS_WIDTH))
    .into()
}

fn section<'a>(title: &'static str, rows: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    column![section_title(title), column(rows).spacing(14).width(Fill)]
        .spacing(14)
        .width(Fill)
        .into()
}

/// Name on the left and control on the right, or stacked when narrow.
fn setting<'a>(
    panel: SettingsPanel<'a>,
    name: &'static str,
    control: Element<'a, Message>,
) -> Element<'a, Message> {
    let name = label(name, BODY, text_color());
    if panel.viewport.fits(SETTING_ROW_WIDTH) {
        row![name.width(Fill), control]
            .spacing(16)
            .align_y(iced::Center)
            .into()
    } else {
        column![name, control].spacing(6).into()
    }
}

fn general_section<'a>(panel: SettingsPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let settings = panel.settings;
    let mut rows = vec![
        setting(
            panel,
            s.settings_language(),
            segmented(LanguageSetting::ALL.into_iter().map(|option| {
                (
                    s.settings_language_option(option),
                    settings.language == option,
                    Message::SetLanguageSetting(option),
                )
            })),
        ),
        setting(
            panel,
            s.settings_theme(),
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
        rows.push(caption(s.settings_look_active_note()).into());
    }
    rows.push(setting(
        panel,
        s.settings_startup_view(),
        segmented(StartupView::ALL.into_iter().map(|option| {
            (
                s.settings_startup_option(option),
                settings.startup_view == option,
                Message::SetStartupView(option),
            )
        })),
    ));
    section(s.settings_general(), rows)
}

fn tasks_section<'a>(panel: SettingsPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let settings = panel.settings;
    let priorities = Priority::ALL
        .into_iter()
        .map(|priority| Choice::new(priority, s.priority(priority)))
        .collect();
    section(
        s.settings_tasks(),
        vec![
            setting(
                panel,
                s.settings_default_board(),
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
                panel,
                s.settings_default_priority(),
                pick(
                    priorities,
                    Some(settings.default_priority),
                    "",
                    false,
                    Message::SetDefaultPriority,
                ),
            ),
            setting(
                panel,
                s.settings_agenda_completed(),
                segmented([
                    (
                        s.settings_off(),
                        !settings.agenda_show_completed,
                        Message::SetAgendaShowCompletedDefault(false),
                    ),
                    (
                        s.settings_on(),
                        settings.agenda_show_completed,
                        Message::SetAgendaShowCompletedDefault(true),
                    ),
                ]),
            ),
            setting(
                panel,
                s.settings_task_reminder(),
                task_reminder_pick(settings.task_reminder_hour),
            ),
        ],
    )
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

fn assistants_section<'a>(panel: SettingsPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let allowed = panel.settings.mcp_access;
    let mut rows = vec![
        setting(
            panel,
            s.settings_mcp_access(),
            segmented([
                (s.settings_off(), !allowed, Message::SetMcpAccess(false)),
                (s.settings_on(), allowed, Message::SetMcpAccess(true)),
            ]),
        ),
        caption(s.settings_mcp_hint()).into(),
    ];
    if allowed {
        rows.push(
            column![
                outline(s.settings_mcp_copy(), Message::CopyMcpConfig),
                caption(s.settings_mcp_copy_hint()),
            ]
            .spacing(6)
            .into(),
        );
    }
    section(s.settings_assistants(), rows)
}

fn data_section<'a>(panel: SettingsPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let stats = panel.stats;
    let counts = [
        (s.entornos(), stats.espacios),
        (s.proyectos(), stats.proyectos),
        (s.settings_open_tasks(), stats.open_tasks),
        (s.settings_completed_tasks(), stats.completed_tasks),
        (s.citas_section(), stats.citas),
    ];
    let counts = counts
        .into_iter()
        .map(|(name, count)| Meta::new(format!("{name} {count}")).colored(text_color()))
        .collect();
    // Paths have no spaces to wrap at.
    let path = label(panel.db_path, CONTROL, text_color()).wrapping(Wrapping::WordOrGlyph);

    let mut rows = vec![meta_line(counts)];
    if panel.unreadable_citas > 0 {
        rows.push(caption(s.settings_unreadable_citas(panel.unreadable_citas)).into());
    }
    rows.extend([
        labeled(s.settings_database(), path),
        row![
            primary(s.settings_create_backup(), Message::CreateJsonBackup),
            outline(s.settings_open_folder(), Message::OpenDataFolder),
        ]
        .spacing(8)
        .into(),
        caption(s.settings_auto_backup_hint(DAILY_BACKUPS_KEPT)).into(),
        backup_list(panel),
        import_from_path(panel),
    ]);
    section(s.settings_data(), rows)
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

fn backup_list<'a>(panel: SettingsPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let mut list = column![
        row![
            caption(s.settings_backups_found()).width(Fill),
            quiet(
                s.settings_refresh_backups(),
                muted(),
                Message::RefreshBackups
            ),
        ]
        .spacing(8)
        .align_y(iced::Center),
    ]
    .spacing(2)
    .width(Fill);
    if panel.backups.is_empty() {
        return list
            .push(label(s.settings_no_backups(), CONTROL, muted()))
            .into();
    }
    for entry in panel.backups {
        let confirming = panel.restore_confirm == Some(entry.path.as_path());
        list = list.push(backup_row(entry, confirming));
    }
    list.into()
}

fn backup_row<'a>(entry: &'a BackupEntry, confirming: bool) -> Element<'a, Message> {
    let s = strings();
    let name = column![
        label(entry.filename.as_str(), CONTROL, text_color()).wrapping(Wrapping::WordOrGlyph),
        caption(format_size(entry.size)),
    ]
    .spacing(2)
    .width(Fill);
    if !confirming {
        return container(
            row![
                name,
                outline(
                    s.settings_restore(),
                    Message::RequestRestoreBackup(entry.path.clone())
                )
            ]
            .spacing(8)
            .align_y(iced::Center),
        )
        .padding([6, 0])
        .into();
    }
    container(
        column![
            name,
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
        ]
        .spacing(8),
    )
    .padding(12)
    .style(|_| well_style(RADIUS_CONTROL))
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
    column![
        labeled(s.settings_import_path_label(), form),
        caption(s.settings_import_hint()),
    ]
    .spacing(6)
    .into()
}

fn history_section<'a>(panel: SettingsPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    section(
        s.settings_history(),
        vec![
            row![
                outline(s.undo(), panel.can_undo.then_some(Message::Undo)),
                outline(s.redo(), panel.can_redo.then_some(Message::Redo)),
            ]
            .spacing(8)
            .into(),
            caption(s.settings_history_hint()).into(),
        ],
    )
}

fn shortcuts_section<'a>() -> Element<'a, Message> {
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
        row![
            strong(keys, META, text_color()).width(Length::Fixed(scaled(170.0))),
            label(description, CONTROL, muted()).width(Fill),
        ]
        .spacing(12)
        .align_y(iced::Center)
        .into()
    });
    section(
        s.settings_shortcuts(),
        vec![column(rows).spacing(8).width(Fill).into()],
    )
}

fn about_section<'a>() -> Element<'a, Message> {
    let s = strings();
    let line = |name: &'static str, value: &'static str| {
        row![caption(name), label(value, CONTROL, text_color())]
            .spacing(8)
            .align_y(iced::Center)
    };
    section(
        s.settings_about(),
        vec![
            column![
                strong(s.app_name(), BODY, text_color()),
                line(s.settings_version(), env!("CARGO_PKG_VERSION")),
                line(s.settings_license(), "MIT"),
                line(s.settings_repository(), env!("CARGO_PKG_REPOSITORY")),
            ]
            .spacing(4)
            .into(),
            outline(s.changelog_open(), Message::OpenChangelog).into(),
        ],
    )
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
