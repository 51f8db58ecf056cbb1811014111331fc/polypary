use std::path::Path;
use std::time::Duration;

use rune::{App as Window, AppSpec, Chrome};

use super::view::view;
use super::{App, NAME};

const SIZE: (f32, f32) = (1280.0, 820.0);
const MIN_SIZE: (f32, f32) = (640.0, 420.0);
const WINDOW_BUTTONS: (f32, f32) = (16.0, 25.0);
const READY_LIMIT: Duration = Duration::from_secs(30);

pub fn run() {
    let (path, tool_options) = arguments();
    let spec = AppSpec::<App> {
        min_size: Some(MIN_SIZE),
        setup: Some(|app, waker| {
            app.updates.start(waker.clone());
            app.waker = Some(waker);

            if let Some(path) = app.file.clone() {
                app.show(path);
            }
        }),
        poll: Some(|app, _, tx| app.receive(tx) | app.receive_update(tx)),
        on_key: Some(App::key),
        fonts: rune_theme_opencode::FONTS,
        families: rune_theme_opencode::FAMILIES,
        ..AppSpec::new(NAME, SIZE, App::default, view)
    };
    let chrome = Chrome {
        full_size_content: true,
        traffic_lights: Some(WINDOW_BUTTONS),
        drag_regions: true,
    };

    Window::new(spec)
        .chrome(chrome)
        .args(tool_options)
        .init(move || app_showing(path.as_deref()))
        .settle_ready(READY_LIMIT, |app| !app.is_working)
        .on_quit(|app, _| app.updates.install_on_quit())
        .on_open_files(|app, files, _| {
            if let Some(file) = files.first() {
                app.open(file);
            }
        })
        .run();
}

fn arguments() -> (Option<String>, Vec<String>) {
    let mut arguments: Vec<String> = std::env::args().skip(1).collect();
    let has_path = arguments.first().is_some_and(|argument| !argument.starts_with('-'));
    let path = has_path.then(|| arguments.remove(0));

    (path, arguments)
}

fn app_showing(path: Option<&str>) -> App {
    let mut app = App::default();

    if let Some(path) = path {
        app.open(Path::new(path));
    }

    app
}
