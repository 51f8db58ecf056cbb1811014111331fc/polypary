use super::App;

#[test]
fn the_example_opens_with_its_files() {
    let mut app = App::default();

    app.open_example();

    assert_eq!(app.error, None);
    assert!(app.files.folder.is_some_and(|folder| folder.ends_with("demo-project")));
}
