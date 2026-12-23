use std::path::Path;

use crate::shared::language::Language;

const EXTENSIONS_WITH_CASTS: &[&str] = &["ts", "mts", "cts"];

pub fn grammar(language: Language, path: &Path) -> tree_sitter::Language {
    match language {
        Language::TypeScript if has_casts(path) => {
            tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
        }
        Language::TypeScript => tree_sitter_typescript::LANGUAGE_TSX.into(),
        Language::Go => tree_sitter_go::LANGUAGE.into(),
        Language::Rust => tree_sitter_rust::LANGUAGE.into(),
        Language::Ruby => tree_sitter_ruby::LANGUAGE.into(),
        Language::Bash => tree_sitter_bash::LANGUAGE.into(),
    }
}

fn has_casts(path: &Path) -> bool {
    let extension = path.extension().and_then(|extension| extension.to_str());

    extension.is_some_and(|extension| EXTENSIONS_WITH_CASTS.contains(&extension))
}
