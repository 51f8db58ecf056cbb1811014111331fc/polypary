mod dialogs;
mod shortcuts;
#[cfg(test)]
mod tests;
mod toolbar;
mod view;
mod window;

use std::path::{Path, PathBuf};

use rune::{Tx, Waker};

use crate::features::board::Board;
use crate::features::canvas::Canvas;
use crate::features::editor::open_in_editor;
use crate::features::files::{Files, Project};
use crate::features::loading::Loader;
use crate::features::tabs::{Closed, Tabs, scroll_to_tab};
use crate::features::updates::Updates;
use crate::features::welcome::Film;
use crate::shared::shipped::shipped;

pub use dialogs::OpenKind;
pub use view::FRAME_INSET;
pub use window::run;

pub const NAME: &str = "Polypary";
const EXAMPLE: &str = "demo-project";
const EXAMPLE_FILE: &str = "src/main.ts";
const NO_CODE_IN_FOLDER: &str = "This folder has no Rust, Go, TypeScript, Ruby or Bash files";

#[derive(Default)]
pub struct App {
    pub tabs: Tabs,
    pub files: Files,
    pub canvas: Canvas,
    pub film: Film,
    pub updates: Updates,
    pub file: Option<PathBuf>,
    pub shown: Option<PathBuf>,
    pub error: Option<String>,
    loader: Loader,
    line_to_reach: Option<usize>,
    is_working: bool,
    waker: Option<Waker>,
}

impl App {
    pub fn open(&mut self, path: &Path) {
        match path.canonicalize() {
            Ok(folder) if folder.is_dir() => self.open_folder(folder),
            Ok(file) => self.show(file),
            Err(error) => {
                self.error = Some(format!("Can't open {}: {error}", path.display()));
            }
        }
    }

    pub fn open_example(&mut self) {
        let folder = shipped(EXAMPLE, EXAMPLE);
        self.open(&folder);
        self.open(&folder.join(EXAMPLE_FILE));
    }

    fn open_folder(&mut self, folder: PathBuf) {
        let project = Project::in_folder(folder);
        let first = project.files.first().cloned();
        self.files.panel.set_open(true);
        self.files.show_project(project);

        match first {
            Some(file) => self.show(file),
            None => self.error = Some(NO_CODE_IN_FOLDER.into()),
        }
    }

    pub fn show(&mut self, path: PathBuf) {
        self.error = None;
        self.is_working = true;
        self.line_to_reach = None;

        if !self.files.has(&path) {
            self.files.show_project(Project::around(&path));
        }

        if let Some(drawing) = self.tabs.take_drawing(&path) {
            self.put_drawing_away();
            self.canvas.bring_back(drawing);
            self.shown = Some(path.clone());
        }

        self.files.select(&path);

        if let Err(error) = self.loader.follow(&path, self.waker.clone()) {
            self.error = Some(error);
        }

        self.file = Some(path);
    }

    fn put_drawing_away(&mut self) {
        let drawing = self.canvas.put_away();

        if let Some(shown) = self.shown.take() {
            self.tabs.put_away(&shown, drawing);
        }
    }

    pub fn close(&mut self, path: &Path, tx: &mut Tx) {
        let Some(closed) = self.tabs.close(path) else { return };

        if self.shown.as_deref() != Some(path) {
            return;
        }

        self.shown = None;

        match closed {
            Closed::Next(next) => self.show(next),
            Closed::NothingLeft => self.wait_for_a_file(tx),
        }
    }

    fn wait_for_a_file(&mut self, tx: &mut Tx) {
        self.loader.stop();
        self.files.tree.clear_selection();
        self.canvas.clear_selection();
        self.file = None;
        self.error = None;
        self.is_working = false;
        tx.set_title(NAME);
    }

    pub fn follow_link(&mut self, card: usize, tx: &mut Tx) {
        let target = &self.canvas.board.cards[card];
        let line = target.line;
        let other_file = target.other_file.as_ref().map(|file| file.path.clone());

        match other_file {
            Some(path) => self.jump(&path, line, tx),
            None => self.canvas.go_to(card, tx),
        }
    }

    pub fn jump(&mut self, path: &Path, line: usize, tx: &mut Tx) {
        self.open(path);
        self.line_to_reach = Some(line);

        if self.shown == self.file {
            self.reach_line(tx);
        }
    }

    fn reach_line(&mut self, tx: &mut Tx) {
        if let Some(line) = self.line_to_reach.take() {
            self.canvas.go_to_line(line, tx);
        }
    }

    pub fn edit(&self, line: usize) {
        if let Some(path) = self.shown.clone() {
            open_in_editor(path, line);
        }
    }

    fn receive(&mut self, tx: &mut Tx) -> bool {
        let Some(loaded) = self.loader.newest() else { return false };
        let is_shown = self.shown.as_ref() == Some(&loaded.path);
        self.is_working = !loaded.is_final;

        if self.is_working && is_shown {
            return false;
        }

        match loaded.result {
            Ok(board) => self.show_board(&loaded.path, board, tx),
            Err(error) => self.error = Some(error),
        }

        true
    }

    fn receive_update(&mut self, tx: &mut Tx) -> bool {
        self.updates.poll(tx).unwrap_or_else(|error| {
            self.error = Some(error);

            true
        })
    }

    fn show_board(&mut self, path: &Path, board: Board, tx: &mut Tx) {
        self.error = None;

        if self.shown.as_deref() == Some(path) {
            self.canvas.redraw(board, tx);
        } else {
            self.put_drawing_away();
            self.tabs.add(path);
            self.shown = Some(path.to_owned());
            self.canvas.draw(board, tx);
            tx.set_title(window_title(path));
        }

        scroll_to_tab(path, tx);
        self.reach_line(tx);
    }
}

fn window_title(path: &Path) -> String {
    format!("{} - {NAME}", path.file_name().unwrap_or_default().to_string_lossy())
}
