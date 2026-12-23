use std::path::Path;

pub const EXTENSIONS: &[&str] =
    &["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs", "go", "rs", "rb", "sh", "bash"];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Language {
    TypeScript,
    Go,
    Rust,
    Ruby,
    Bash,
}

impl Language {
    pub fn of(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()? {
            "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => Some(Self::TypeScript),
            "go" => Some(Self::Go),
            "rs" => Some(Self::Rust),
            "rb" => Some(Self::Ruby),
            "sh" | "bash" => Some(Self::Bash),
            _ => None,
        }
    }
}
