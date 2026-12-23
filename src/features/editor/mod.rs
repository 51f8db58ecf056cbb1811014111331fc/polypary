use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

use crate::shared::uri::escape;

const OPENER: &str = "/usr/bin/open";
const EDITOR_LINK: &str = "zed://file";

pub fn open_in_editor(path: PathBuf, line: usize) {
    std::thread::spawn(move || {
        let link = format!("{EDITOR_LINK}{}:{line}", escape(&path));

        if !open(link.into()) {
            open(path.into());
        }
    });
}

fn open(target: OsString) -> bool {
    Command::new(OPENER).arg(target).status().is_ok_and(|status| status.success())
}
