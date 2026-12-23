mod definitions;
mod go_checker;
mod messages;
mod server;
mod servers;

use std::path::Path;

use crate::shared::language::Language;
use crate::shared::place::Answer;
use servers::Question;

const GO_CHECKER: &str = "Go's type checker";
const RUST_SERVER: &str = "rust-analyzer";
const RUBY_SERVER: &str = "Sorbet";
const TYPESCRIPT_SERVER: &str = "TypeScript";

pub struct Resolved {
    pub server: &'static str,
    pub answers: Vec<Answer>,
}

pub fn has_server(language: Language) -> bool {
    language != Language::Bash
}

pub fn resolve(
    language: Language,
    path: &Path,
    text: &str,
    offsets: &[usize],
) -> Option<Result<Resolved, String>> {
    if offsets.is_empty() {
        return None;
    }

    let question = Question { path, text, offsets };
    let (server, answers) = match language {
        Language::Bash => return None,
        Language::Go => (GO_CHECKER, go_checker::ask(path, offsets)),
        Language::Rust => (RUST_SERVER, servers::ask_rust(&question)),
        Language::Ruby => (RUBY_SERVER, servers::ask_ruby(&question)),
        Language::TypeScript => (TYPESCRIPT_SERVER, servers::ask_typescript(&question)),
    };

    Some(match answers {
        Ok(answers) => Ok(Resolved { server, answers }),
        Err(error) => Err(format!("{server}: {error}")),
    })
}
