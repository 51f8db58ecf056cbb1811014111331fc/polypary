use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::servers::bundled_command;
use crate::shared::place::{Answer, Place};

const COLUMNS: usize = 3;

pub fn ask(path: &Path, offsets: &[usize]) -> Result<Vec<Answer>, String> {
    let output =
        bundled_command("goresolve").arg(path).output().map_err(|error| error.to_string())?;

    if !output.status.success() {
        return Err(output.status.to_string());
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let places: HashMap<usize, Option<Place>> = text.lines().filter_map(read_line).collect();
    let answer = |offset| places.get(offset).map(|place| place.iter().cloned().collect());

    Ok(offsets.iter().map(answer).collect())
}

fn read_line(line: &str) -> Option<(usize, Option<Place>)> {
    let mut columns = line.splitn(COLUMNS, ' ');
    let offset = columns.next()?.parse().ok()?;
    let line = columns.next()?.parse().ok();
    let other_file = columns.next().filter(|file| !file.is_empty()).map(PathBuf::from);

    Some((offset, line.map(|line| Place { other_file, line })))
}
