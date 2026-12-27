use std::path::Path;

use iced::widget::{button, column, container, row, scrollable, space, text, text_input};
use iced::{Border, Element, Fill};
use taskflow_core::{Priority, TaskBoard};

use crate::message::Message;
use crate::settings::{
    AppSettings, LanguageSetting, StartupView, ThemeSettingPref, WorkspaceStats,
};
use crate::theme::*;

#[derive(Clone, Copy)]
pub struct SettingsPanel<'a> {
    pub settings: &'a AppSettings,
    pub look_active: bool,
    pub stats: WorkspaceStats,
    pub db_path: &'a str,
    pub notice: Option<&'a SettingsNotice>,
    pub backups: &'a [crate::settings::BackupEntry],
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
}

pub(super) fn settings_view<'a>(panel: SettingsPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let mut content = column![
        text(s.settings_title())
            .size(scaled(22.0))
            .color(text_color())
    ]
    .spacing(12)
    .width(Fill);

    if let Some(notice) = panel.notice {
        content = content.push(notice_banner(notice));
    }

    content = content.push(section(
        s.settings_general(),
        column![
            choice_row(
                s.settings_language(),
                LanguageSetting::ALL
                    .into_iter()
                    .map(|option| {
                        choice(
                            s.settings_language_option(option),
                            panel.settings.language == option,
                            Message::SetLanguageSetting(option),
                        )
                    })
                    .collect(),
            ),
            choice_row(
                s.settings_theme(),
                ThemeSettingPref::ALL
                    .into_iter()
                    .map(|option| {
                        choice(
                            s.settings_theme_option(option),
                            panel.settings.theme == option,
                            Message::SetThemeSetting(option),
                        )
                    })
                    .collect(),
            ),
            if panel.look_active {
                note(s.settings_look_active_note())
            } else {
                space().height(0).into()
            },
            choice_row(
                s.settings_startup_view(),
                StartupView::ALL
                    .into_iter()
                    .map(|option| {
                        choice(
                            s.settings_startup_option(option),
                            panel.settings.startup_view == option,
                            Message::SetStartupView(option),
                        )
                    })
                    .collect(),
            ),
        ]
        .spacing(12)
        .into(),
    ));

    content = content.push(section(
        s.settings_tasks(),
        column![
            choice_row(
                s.settings_default_board(),
                [TaskBoard::Checklist, TaskBoard::Kanban]
                    .into_iter()
                    .map(|board| {
                        let label = match board {
                            TaskBoard::Checklist => s.checklist(),
                            TaskBoard::Kanban => s.kanban(),
                        };
                        choice(
                            label,
                            panel.settings.default_board == board,
                            Message::SetDefaultBoard(board),
                        )
                    })
                    .collect(),
            ),
            choice_row(
                s.settings_default_priority(),
                Priority::ALL
                    .into_iter()
                    .map(|priority| {
                        choice(
                            s.priority(priority),
                            panel.settings.default_priority == priority,
                            Message::SetDefaultPriority(priority),
                        )
                    })
                    .collect(),
            ),
            choice_row(
                s.settings_agenda_completed(),
                vec![
                    choice(
                        s.settings_off(),
                        !panel.settings.agenda_show_completed,
                        Message::SetAgendaShowCompletedDefault(false),
                    ),
                    choice(
                        s.settings_on(),
                        panel.settings.agenda_show_completed,
                        Message::SetAgendaShowCompletedDefault(true),
                    ),
                ],
            ),
        ]
        .spacing(12)
        .into(),
    ));

    let stats = panel.stats;
    content = content.push(section(
        s.settings_data(),
        column![
            row![
                stat(s.entornos(), stats.espacios),
                stat(s.proyectos(), stats.proyectos),
                stat(s.settings_open_tasks(), stats.open_tasks),
                stat(s.settings_completed_tasks(), stats.completed_tasks),
                stat(s.citas_section(), stats.citas),
            ]
            .spacing(8)
            .wrap(),
            column![
                text(s.settings_database())
                    .size(scaled(12.0))
                    .color(muted()),
                text(panel.db_path).size(scaled(12.5)).color(text_color()),
            ]
            .spacing(3),
            row![
                secondary_button(s.settings_open_folder(), Message::OpenDataFolder),
                primary_button(s.settings_create_backup(), Message::CreateJsonBackup),
            ]
            .spacing(8),
            backup_list(panel),
            import_from_path(panel),
        ]
        .spacing(12)
        .into(),
    ));

    content = content.push(history_controls(panel));

    let shortcuts: [(&str, &'static str); 10] = [
        ("Ctrl+Z", s.shortcut_undo()),
        ("Ctrl+Y / Ctrl+Shift+Z", s.shortcut_redo()),
        ("Ctrl+K / Ctrl+F", s.shortcut_search()),
        ("Ctrl+Shift+T", s.shortcut_agenda()),
        ("Ctrl+Shift+C", s.shortcut_calendar()),
        ("Ctrl+,", s.shortcut_settings()),
        ("Ctrl+B", s.shortcut_sidebar()),
        ("Ctrl+Alt+← ↑ → ↓", s.shortcut_sidebar_position()),
        ("Esc", s.shortcut_escape()),
        ("Enter", s.shortcut_enter()),
    ];
    let mut shortcut_list = column([]).spacing(6).width(Fill);
    for (keys, description) in shortcuts {
        shortcut_list = shortcut_list.push(
            row![
                container(text(keys).size(scaled(11.5)).color(text_color()))
                    .padding([2, 7])
                    .width(iced::Length::Fixed(scaled(150.0)))
                    .style(|_| container::Style {
                        background: Some(content_bg().into()),
                        border: Border {
                            color: menu_border(),
                            width: 1.0,
                            radius: 5.0.into(),
                        },
                        ..container::Style::default()
                    }),
                text(description).size(scaled(12.5)).color(text_color()),
            ]
            .spacing(10)
            .align_y(iced::Center),
        );
    }
    content = content.push(section(s.settings_shortcuts(), shortcut_list.into()));

    content = content.push(section(
        s.settings_about(),
        column![
            text(s.app_name()).size(scaled(15.0)).color(text_color()),
            about_line(s.settings_version(), env!("CARGO_PKG_VERSION")),
            about_line(s.settings_license(), "MIT"),
            about_line(s.settings_repository(), env!("CARGO_PKG_REPOSITORY")),
        ]
        .spacing(4)
        .into(),
    ));

    scrollable(content).height(Fill).width(Fill).into()
}

fn section<'a>(title: &'static str, body: Element<'a, Message>) -> Element<'a, Message> {
    container(
        column![text(title).size(scaled(14.0)).color(text_color()), body]
            .spacing(12)
            .width(Fill),
    )
    .width(Fill)
    .padding(14)
    .style(|_| container::Style {
        background: Some(menu_bg().into()),
        border: Border {
            color: menu_border(),
            width: 1.0,
            radius: 8.0.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn choice_row<'a>(label: &'static str, options: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    column![
        text(label).size(scaled(12.0)).color(muted()),
        row(options).spacing(6).wrap(),
    ]
    .spacing(6)
    .width(Fill)
    .into()
}

fn choice(label: &'static str, selected: bool, message: Message) -> Element<'static, Message> {
    button(text(label).size(scaled(12.0)))
        .padding([4, 10])
        .on_press(message)
        .style(move |_, status| pill_button_style(selected, Some(accent_color()), status))
        .into()
}

fn note<'a>(label: &'static str) -> Element<'a, Message> {
    text(label).size(scaled(11.5)).color(muted()).into()
}

fn stat<'a>(label: &'static str, value: usize) -> Element<'a, Message> {
    container(
        column![
            text(value.to_string())
                .size(scaled(18.0))
                .color(text_color()),
            text(label).size(scaled(11.5)).color(muted()),
        ]
        .spacing(2),
    )
    .padding([8, 12])
    .style(|_| container::Style {
        background: Some(content_bg().into()),
        border: Border {
            color: menu_border(),
            width: 1.0,
            radius: 6.0.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn about_line<'a>(label: &'static str, value: &'static str) -> Element<'a, Message> {
    row![
        text(label).size(scaled(12.0)).color(muted()),
        text(value).size(scaled(12.5)).color(text_color()),
    ]
    .spacing(8)
    .into()
}

fn secondary_button(label: &'static str, message: Message) -> Element<'static, Message> {
    button(text(label).size(scaled(12.5)).color(text_color()))
        .padding([6, 12])
        .on_press(message)
        .style(|_, status| menu_button_style(content_bg(), status))
        .into()
}

fn primary_button(label: &'static str, message: Message) -> Element<'static, Message> {
    button(text(label).size(scaled(12.5)).color(accent_text()))
        .padding([6, 12])
        .on_press(message)
        .style(|_, status| primary_button_style(status))
        .into()
}

fn notice_banner(notice: &SettingsNotice) -> Element<'_, Message> {
    let s = strings();
    let (label, tint) = match notice {
        SettingsNotice::BackupSaved(file) => (s.settings_backup_saved(file), accent_color()),
        SettingsNotice::BackupFailed => (s.settings_backup_failed().to_owned(), danger()),
        SettingsNotice::OpenFolderFailed => (s.settings_open_folder_failed().to_owned(), danger()),
        SettingsNotice::SettingsSaveFailed => (s.settings_save_failed().to_owned(), danger()),
        SettingsNotice::ImportRestored {
            file,
            safety_backup,
        } => (s.settings_import_restored(file, safety_backup), accent_color()),
        SettingsNotice::ImportFailed(error) => (s.settings_import_failed(error), danger()),
        SettingsNotice::ImportPathEmpty => (s.settings_import_path_empty().to_owned(), danger()),
    };
    container(
        row![
            text(label).size(scaled(12.5)).color(tint).width(Fill),
            button(text("×").size(scaled(13.0)).color(muted()))
                .padding([0, 6])
                .on_press(Message::DismissSettingsNotice)
                .style(|_, status| menu_button_style(iced::Color::TRANSPARENT, status)),
        ]
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([8, 12])
    .style(move |_| container::Style {
        background: Some(tinted_bg(tint).into()),
        border: Border {
            color: tint,
            width: 1.0,
            radius: 6.0.into(),
        },
        ..container::Style::default()
    })
    .into()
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
            text(s.settings_backups_found())
                .size(scaled(12.0))
                .color(muted())
                .width(Fill),
            secondary_button(s.settings_refresh_backups(), Message::RefreshBackups),
        ]
        .spacing(8)
        .align_y(iced::Center),
    ]
    .spacing(6)
    .width(Fill);

    if panel.backups.is_empty() {
        list = list.push(note(s.settings_no_backups()));
        return list.into();
    }

    for entry in panel.backups {
        let confirming = panel.restore_confirm == Some(entry.path.as_path());
        let mut line = row![
            column![
                text(entry.filename.clone())
                    .size(scaled(12.5))
                    .color(text_color()),
                text(format_size(entry.size)).size(scaled(11.0)).color(muted()),
            ]
            .spacing(2)
            .width(Fill),
        ]
        .spacing(6)
        .align_y(iced::Center);

        if confirming {
            line = line.push(
                text(s.settings_restore_question())
                    .size(scaled(11.5))
                    .color(danger()),
            );
            line = line.push(danger_button(
                s.settings_confirm_restore(),
                Message::ConfirmRestoreBackup,
            ));
            line = line.push(secondary_button(
                s.settings_cancel_restore(),
                Message::CancelRestoreBackup,
            ));
        } else {
            line = line.push(secondary_button(
                s.settings_restore(),
                Message::RequestRestoreBackup(entry.path.clone()),
            ));
        }

        list = list.push(
            container(line)
                .width(Fill)
                .padding([6, 10])
                .style(move |_| container::Style {
                    background: Some(content_bg().into()),
                    border: Border {
                        color: if confirming { danger() } else { menu_border() },
                        width: 1.0,
                        radius: 6.0.into(),
                    },
                    ..container::Style::default()
                }),
        );
    }
    list.into()
}

fn import_from_path<'a>(panel: SettingsPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    column![
        text(s.settings_import_path_label())
            .size(scaled(12.0))
            .color(muted()),
        row![
            text_input(s.settings_import_path_placeholder(), panel.import_path)
                .id(crate::app::IMPORT_PATH_ID)
                .on_input(Message::ImportPathChanged)
                .on_submit(Message::ImportBackupFromPath)
                .size(scaled(12.5))
                .padding([6, 10])
                .width(Fill),
            primary_button(s.settings_import_from_path(), Message::ImportBackupFromPath),
        ]
        .spacing(8)
        .align_y(iced::Center),
        note(s.settings_import_hint()),
    ]
    .spacing(6)
    .width(Fill)
    .into()
}

fn history_controls<'a>(panel: SettingsPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    section(
        s.settings_history(),
        column![
            row![
                history_button(s.undo(), panel.can_undo, Message::Undo),
                history_button(s.redo(), panel.can_redo, Message::Redo),
            ]
            .spacing(8),
            note(s.settings_history_hint()),
        ]
        .spacing(8)
        .into(),
    )
}

fn history_button(
    label: &'static str,
    enabled: bool,
    message: Message,
) -> Element<'static, Message> {
    let mut control = button(text(label).size(scaled(12.5)).color(if enabled {
        text_color()
    } else {
        muted()
    }))
    .padding([6, 12])
    .style(|_, status| menu_button_style(content_bg(), status));
    if enabled {
        control = control.on_press(message);
    }
    control.into()
}

fn danger_button(label: &'static str, message: Message) -> Element<'static, Message> {
    button(text(label).size(scaled(12.5)).color(danger()))
        .padding([6, 12])
        .on_press(message)
        .style(|_, status| menu_button_style(content_bg(), status))
        .into()
}
