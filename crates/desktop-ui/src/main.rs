mod app;
mod message;
mod persist;
mod shortcuts;
mod theme;
mod update;
mod view;

use app::TaskflowApp;

pub fn main() -> iced::Result {
    iced::application(TaskflowApp::default, TaskflowApp::update, TaskflowApp::view)
        .title(TaskflowApp::title)
        .subscription(TaskflowApp::subscription)
        .window_size((1024.0, 680.0))
        .run()
}
