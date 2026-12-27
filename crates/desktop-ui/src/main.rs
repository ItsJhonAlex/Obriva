mod app;
mod cli;
mod i18n;
mod look;
mod material;
mod message;
mod persist;
mod shortcuts;
mod theme;
mod update;
mod view;

use app::TaskflowApp;
use cli::parse_args;
use iced::Font;

pub fn main() -> iced::Result {
    let cli = parse_args(std::env::args());
    if cli.uninstall {
        std::process::exit(0);
    }

    let boot_cli = cli.clone();
    iced::application(
        move || TaskflowApp::boot(boot_cli.clone()),
        TaskflowApp::update,
        TaskflowApp::view,
    )
    .title(TaskflowApp::title)
    .subscription(TaskflowApp::subscription)
    .theme(TaskflowApp::iced_theme)
    .default_font(default_font())
    .window_size((1024.0, 680.0))
    .transparent(true)
    .run()
}

fn default_font() -> Font {
    let look_path = look::look_json_path();
    let cli = parse_args(std::env::args());
    let look = look::load_look(look_path.as_deref(), &cli, material::system_prefers_dark());
    match look.font {
        Some(name) => Font::with_name(Box::leak(name.into_boxed_str())),
        None => Font::DEFAULT,
    }
}
