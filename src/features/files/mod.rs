mod project;
mod view;

use std::path::{Path, PathBuf};

use rune_kit::shell::PaneState;
use rune_kit::{FileNode, FileTree, TreeModel};

pub use project::Project;
pub use view::side_panel;

const WIDTH: f32 = 200.0;
const MIN_WIDTH: f32 = 140.0;
const MAX_WIDTH: f32 = 480.0;

pub struct Files {
    pub folder: Option<PathBuf>,
    pub tree: TreeModel<FileNode<()>>,
    pub panel: PaneState,
}

impl Default for Files {
    fn default() -> Self {
        Self {
            folder: None,
            tree: TreeModel::new(),
            panel: PaneState::new(WIDTH).range(MIN_WIDTH, MAX_WIDTH),
        }
    }
}

impl Files {
    pub fn show_project(&mut self, project: Project) {
        let Project { folder, files } = project;
        let names = files.iter().filter_map(|file| file.strip_prefix(&folder).ok());
        self.tree = FileTree::new().build(names.map(|name| (name.to_string_lossy(), ())));
        self.folder = Some(folder);
    }

    pub fn is_open(&self) -> bool {
        self.folder.is_some() && self.panel.is_open()
    }

    pub fn has(&self, file: &Path) -> bool {
        self.folder.as_ref().is_some_and(|folder| file.starts_with(folder))
    }

    pub fn select(&mut self, file: &Path) {
        let inside = self.folder.as_ref().and_then(|folder| file.strip_prefix(folder).ok());

        if let Some(row) = inside.and_then(Path::to_str) {
            self.tree.expand_to(row);
            self.tree.select(row);
        }
    }
}
