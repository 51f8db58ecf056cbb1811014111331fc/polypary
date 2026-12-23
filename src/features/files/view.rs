use rune::El;
use rune_kit::{FileNode, Kit, Tree};
use rune_theme_opencode::tree_icons;

use crate::app::App;

pub fn side_panel(app: &App, kit: &Kit) -> El {
    let is_dark = kit.dark;

    Tree::new(|app: &App| &app.files.tree, |app: &mut App| &mut app.files.tree, FileNode::label)
        .name("Files")
        .style(tree_icons::style(kit))
        .row(move |file, row| {
            tree_icons::item(&file.name, &file.path, file.dir, row.selected, is_dark)
        })
        .open_on_click(true)
        .on_open(|app: &mut App, row, _| {
            if let Some(folder) = &app.files.folder {
                app.show(folder.join(row));
            }
        })
        .build(app, kit)
}
