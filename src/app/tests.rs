use rune::{Cursor, Env, Runtime, Tx};

use super::view::view;
use super::{App, EXAMPLE};
use crate::shared::shipped::shipped;

const WINDOW: (f32, f32) = (900.0, 560.0);
const FILE_ROW: (f32, f32) = (80.0, 126.0);
const EMPTY_SPOT: (f32, f32) = (80.0, 400.0);

#[test]
fn the_example_opens_with_its_files() {
    let mut app = App::default();

    app.open_example();

    assert_eq!(app.error, None);
    assert!(app.files.folder.is_some_and(|folder| folder.ends_with("demo-project")));
}

#[test]
fn the_app_starts_without_a_project() {
    let app = App::default();

    assert!(app.is_at_start());
    assert!(!app.is_waiting_for_a_file());
}

#[test]
fn closing_the_last_tab_keeps_the_project_and_waits_for_a_file() {
    let mut app = app_with_one_tab();
    let file = app.shown.clone().unwrap();

    app.close(&file, &mut Tx::default());

    assert!(app.is_waiting_for_a_file());
    assert!(!app.is_at_start());
}

#[test]
fn closing_the_last_tab_leaves_no_file_selected() {
    let mut app = app_with_one_tab();
    let file = app.shown.clone().unwrap();
    assert_eq!(app.files.tree.selected().collect::<Vec<_>>(), ["src/main.ts"]);

    app.close(&file, &mut Tx::default());

    assert_eq!(app.files.tree.selected().count(), 0);
}

fn app_with_one_tab() -> App {
    let mut app = App::default();
    let file = shipped("demo-project", "demo-project").join("src/main.ts").canonicalize().unwrap();
    app.show(file.clone());
    app.tabs.add(&file);
    app.shown = Some(file);

    app
}

#[test]
fn the_mouse_turns_into_a_hand_over_a_file_row() {
    let mut app = App::default();
    app.open(&shipped(EXAMPLE, EXAMPLE));
    let mut window = Runtime::new(app, view, WINDOW, Env::new(true, 1.0));
    window.frame(0.0);

    window.pointer_move(FILE_ROW.0, FILE_ROW.1);
    assert_eq!(window.cursor(), Cursor::Pointer);

    window.pointer_move(EMPTY_SPOT.0, EMPTY_SPOT.1);
    assert_eq!(window.cursor(), Cursor::Default);
}
