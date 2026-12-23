use std::path::PathBuf;

use rune::{FileDialogOptions, Tx};

use super::App;
use crate::shared::language::EXTENSIONS;

#[derive(Clone, Copy, PartialEq)]
pub enum OpenKind {
    Any,
    Folder,
}

impl App {
    pub fn ask_for(&mut self, kind: OpenKind, tx: &mut Tx) {
        let options = FileDialogOptions { title: "Open".into(), ..FileDialogOptions::new() };

        match kind {
            OpenKind::Folder => tx.open_folder(options, |app: &mut App, answer, _| {
                app.open_answer(answer.map_err(|error| error.to_string()));
            }),
            OpenKind::Any => {
                let options = options.filter("Code", EXTENSIONS).allow_directories(true);

                tx.open_file(options, |app: &mut App, answer, _| {
                    app.open_answer(answer.map_err(|error| error.to_string()));
                })
            }
        }
    }

    fn open_answer(&mut self, answer: Result<Option<PathBuf>, String>) {
        match answer {
            Ok(Some(path)) => self.open(&path),
            Ok(None) => {}
            Err(error) => self.error = Some(error),
        }
    }
}
