use rune::{El, col};
use rune_kit::{FileNode, Kit, Tree};
use rune_theme_opencode::tree_icons;

use crate::app::{App, FRAME_INSET};
use crate::features::updates::{Opens, update_button};
use crate::shared::footer::update_or_version;

pub fn side_panel(app: &App, kit: &Kit) -> El {
    col().w_full().grow(1.0).min_h(0.0).children([
        file_tree(app, kit).grow(1.0).min_h(0.0),
        update_or_version(update_button(app, Opens::Right, kit), kit).mb(FRAME_INSET),
    ])
}

fn file_tree(app: &App, kit: &Kit) -> El {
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
