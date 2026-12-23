mod view;

use std::path::{Path, PathBuf};

use rune::Tx;

use crate::features::canvas::Drawing;

pub use view::tab_strip;

const STRIP: &str = "tabs";

struct Tab {
    path: PathBuf,
    drawing: Option<Drawing>,
}

#[derive(Default)]
pub struct Tabs {
    tabs: Vec<Tab>,
}

pub enum Closed {
    NothingLeft,
    Next(PathBuf),
}

impl Tabs {
    pub fn add(&mut self, path: &Path) {
        if !self.tabs.iter().any(|tab| tab.path == path) {
            self.tabs.push(Tab { path: path.to_owned(), drawing: None });
        }
    }

    pub fn close(&mut self, path: &Path) -> Option<Closed> {
        let at = self.tabs.iter().position(|tab| tab.path == path)?;
        self.tabs.remove(at);
        let neighbour = self.tabs.get(at).or(self.tabs.last());

        Some(neighbour.map_or(Closed::NothingLeft, |tab| Closed::Next(tab.path.clone())))
    }

    pub fn put_away(&mut self, path: &Path, drawing: Drawing) {
        if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.path == path) {
            tab.drawing = Some(drawing);
        }
    }

    pub fn take_drawing(&mut self, path: &Path) -> Option<Drawing> {
        self.tabs.iter_mut().find(|tab| tab.path == path)?.drawing.take()
    }
}

pub fn scroll_to_tab(path: &Path, tx: &mut Tx) {
    tx.scroll_into_view_in(format!("{STRIP}-scroll"), format!("t-{}", path.display()));
}
