use std::path::{Path, PathBuf};

const RESOURCES: &str = "Resources";
const CONTENTS_ABOVE_PROGRAM: usize = 2;

pub fn shipped(name: &str, source: &str) -> PathBuf {
    let program = std::env::current_exe().and_then(|path| path.canonicalize()).unwrap_or_default();
    let contents = program.ancestors().nth(CONTENTS_ABOVE_PROGRAM);
    let bundled = contents.map(|folder| folder.join(RESOURCES).join(name));

    bundled
        .filter(|folder| folder.is_dir())
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join(source))
}
