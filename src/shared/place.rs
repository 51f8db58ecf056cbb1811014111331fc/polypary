use std::path::PathBuf;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Place {
    pub other_file: Option<PathBuf>,
    pub line: usize,
}

pub type Answer = Option<Vec<Place>>;
