use std::fs::DirEntry;
use std::path::{Path, PathBuf};

use crate::shared::language::Language;

const SKIPPED_FOLDERS: &[&str] = &["node_modules", "target", "vendor", "dist", "build"];
const PROJECT_MARKERS: &[&str] =
    &[".git", "package.json", "tsconfig.json", "go.mod", "Cargo.toml", "Gemfile"];
const MAX_FILES: usize = 2000;

#[derive(Clone, Copy, PartialEq)]
enum Depth {
    Folder,
    Everything,
}

pub struct Project {
    pub folder: PathBuf,
    pub files: Vec<PathBuf>,
}

impl Project {
    pub fn in_folder(folder: PathBuf) -> Self {
        let mut files = vec![];
        find_code(&folder, Depth::Everything, &mut files);

        Self::new(folder, files)
    }

    pub fn around(file: &Path) -> Self {
        let own_folder = file.parent().unwrap_or(file);
        let project_folder = project_folder_of(file);
        let mut files = vec![];
        find_code(own_folder, Depth::Folder, &mut files);

        if let Some(folder) = project_folder {
            find_code(folder, Depth::Everything, &mut files);
        }

        Self::new(project_folder.unwrap_or(own_folder).to_owned(), files)
    }

    fn new(folder: PathBuf, mut files: Vec<PathBuf>) -> Self {
        files.sort();
        files.dedup();

        Self { folder, files }
    }
}

fn project_folder_of(file: &Path) -> Option<&Path> {
    let home = std::env::home_dir();
    let mut below_home =
        file.ancestors().skip(1).take_while(|folder| Some(*folder) != home.as_deref());

    below_home.find(|folder| PROJECT_MARKERS.iter().any(|marker| folder.join(marker).exists()))
}

fn find_code(folder: &Path, depth: Depth, found: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();

    for entry in entries.filter(|entry| !is_hidden(entry)) {
        if found.len() >= MAX_FILES {
            return;
        }

        let Ok(kind) = entry.file_type() else { continue };
        let path = entry.path();

        if kind.is_file() && Language::of(&path).is_some() {
            found.push(path);
        } else if kind.is_dir() && depth == Depth::Everything && !is_skipped(&entry) {
            find_code(&path, depth, found);
        }
    }
}

fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name().to_string_lossy().starts_with('.')
}

fn is_skipped(folder: &DirEntry) -> bool {
    SKIPPED_FOLDERS.contains(&&*folder.file_name().to_string_lossy())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_opened_by_itself_lists_its_project() {
        let example = Path::new("demo-project").canonicalize().unwrap();

        let project = Project::around(&example.join("src/main.ts"));

        assert_eq!(project.folder, example);
        assert!(project.files.contains(&example.join("kitchen/main.go")));
    }

    #[test]
    fn a_file_outside_any_project_only_lists_its_own_folder() {
        let alone = std::env::temp_dir().join("polypary-no-project");
        std::fs::create_dir_all(alone.join("deeper")).unwrap();

        for name in ["a.ts", "b.go", "deeper/c.rs"] {
            std::fs::write(alone.join(name), "").unwrap();
        }

        let project = Project::around(&alone.join("a.ts"));

        assert_eq!(project.folder, alone);
        assert_eq!(project.files, [alone.join("a.ts"), alone.join("b.go")]);
    }
}
