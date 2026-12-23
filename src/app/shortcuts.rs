use rune::{KeyEvent, Tx};
use rune_kit::shell;

use super::{App, OpenKind};

const OPEN: char = 'o';
const CLOSE: char = 'w';

impl App {
    pub fn key(&mut self, key: &KeyEvent, tx: &mut Tx) -> bool {
        if key.is_command(OPEN) {
            let kind = if key.mods.shift { OpenKind::Folder } else { OpenKind::Any };
            self.ask_for(kind, tx);

            return true;
        }

        if key.is_command(CLOSE)
            && let Some(shown) = self.shown.clone()
        {
            self.close(&shown, tx);

            return true;
        }

        if shell::is_sidebar_toggle(key) {
            self.files.panel.toggle();

            return true;
        }

        false
    }
}
