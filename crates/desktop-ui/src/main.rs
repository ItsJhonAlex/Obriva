// Release builds are a native Windows GUI app: no console window, and closing a
// terminal cannot take Obriva down with it. `--uninstall` closes the running
// copy without printing anything, so it does not need a console either. Debug
// builds keep the console.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod cli;
mod i18n;
mod icon;
mod instance;
mod links;
mod look;
mod material;
mod message;
mod motion;
mod persist;
mod settings;
mod shortcuts;
mod theme;
mod tray;
mod update;
mod view;

use app::TaskflowApp;
use cli::parse_args;

pub fn main() -> iced::Result {
    prefer_fast_windows_gpu_backend();

    let cli = parse_args(std::env::args());
    if cli.uninstall {
        instance::close_running_copy();
        std::process::exit(0);
    }
    // No window, tray icon or instance lock: it runs next to the app.
    if cli.mcp {
        std::process::exit(mcp_server::run());
    }

    let look_path = look::look_json_path();
    let look = look::load_look(look_path.as_deref(), &cli, material::system_prefers_dark());

    // Before anything opens the database. The lock lasts until `main` returns.
    let _instance = match instance::claim(i18n::Strings::new(look.language)) {
        instance::Claim::Owned(lock) => Some(lock),
        instance::Claim::Unavailable => None,
        instance::Claim::AlreadyRunning => return Ok(()),
    };

    // Widgets set the font of the active look themselves; this default only
    // covers text that iced creates on its own.
    let font = theme::font_of(&look);

    let boot_cli = cli;
    let boot_look = look;
    let boot_look_path = look_path;
    let result = iced::application(
        move || {
            TaskflowApp::boot_prepared(boot_cli.clone(), boot_look.clone(), boot_look_path.clone())
        },
        TaskflowApp::update,
        TaskflowApp::view,
    )
    .title(TaskflowApp::title)
    .subscription(TaskflowApp::subscription)
    .theme(TaskflowApp::iced_theme)
    .style(TaskflowApp::window_style)
    .default_font(font)
    .window(iced::window::Settings {
        icon: icon::window_icon(),
        ..Default::default()
    })
    .window_size((1024.0, 680.0))
    .transparent(true)
    // Closing the window leaves Obriva in the tray; see `CloseRequested`.
    .exit_on_close_request(false)
    .run();
    tray::remove();
    result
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
