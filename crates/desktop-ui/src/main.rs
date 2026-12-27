// Release builds are a native Windows GUI app: no console window, and closing a
// terminal cannot take Obriva down with it. `--uninstall` is a silent no-op that
// exits 0, so it does not need a console either. Debug builds keep the console.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod cli;
mod i18n;
mod icon;
mod look;
mod material;
mod message;
mod persist;
mod settings;
mod shortcuts;
mod theme;
mod update;
mod view;

use app::TaskflowApp;
use cli::parse_args;
use iced::Font;

pub fn main() -> iced::Result {
    prefer_fast_windows_gpu_backend();

    let cli = parse_args(std::env::args());
    if cli.uninstall {
        std::process::exit(0);
    }

    let look_path = look::look_json_path();
    let look = look::load_look(look_path.as_deref(), &cli, material::system_prefers_dark());
    let font = font_from_look(&look);

    let boot_cli = cli;
    let boot_look = look;
    let boot_look_path = look_path;
    iced::application(
        move || {
            TaskflowApp::boot_prepared(boot_cli.clone(), boot_look.clone(), boot_look_path.clone())
        },
        TaskflowApp::update,
        TaskflowApp::view,
    )
    .title(TaskflowApp::title)
    .subscription(TaskflowApp::subscription)
    .theme(TaskflowApp::iced_theme)
    .default_font(font)
    .window(iced::window::Settings {
        icon: icon::window_icon(),
        ..Default::default()
    })
    .window_size((1024.0, 680.0))
    .transparent(true)
    .run()
}

fn font_from_look(look: &look::Look) -> Font {
    match &look.font {
        Some(name) => Font::with_name(Box::leak(name.clone().into_boxed_str())),
        None => Font::DEFAULT,
    }
}

/// iced's wgpu compositor defaults to `Backends::all()`, which also probes the
/// slower GL backend. On Windows, DX12 is the native path and Vulkan remains a
/// fallback; tiny-skia still covers adapter failure. Honor an explicit
/// `WGPU_BACKEND` if the user already set one.
fn prefer_fast_windows_gpu_backend() {
    #[cfg(windows)]
    {
        if std::env::var_os("WGPU_BACKEND").is_none() {
            // SAFETY: called at process start, before iced or any worker threads.
            unsafe {
                std::env::set_var("WGPU_BACKEND", "dx12,vulkan");
            }
        }
    }
}
