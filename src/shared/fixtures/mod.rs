use std::path::{Path, PathBuf};

use crate::features::reading::{Analysis, analyze};

const FOLDER: &str = "src/shared/fixtures";

pub const FILES: [&str; 6] =
    ["checkout.ts", "services.ts", "shop.go", "shop.rs", "shop.rb", "deploy.sh"];

pub fn path(name: &str) -> PathBuf {
    Path::new(FOLDER).join(name).canonicalize().unwrap()
}

pub fn analysis(name: &str) -> Analysis {
    let path = path(name);

    analyze(&path, std::fs::read_to_string(&path).unwrap()).unwrap()
}
