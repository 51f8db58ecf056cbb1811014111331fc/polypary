use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use serde_json::json;

use super::server::Server;
use crate::shared::place::Answer;
use crate::shared::shipped::shipped;

const SERVERS: &str = "servers";
const SERVERS_SOURCE: &str = "servers/bin";
const RUST_EDITION: &str = "2024";
const RUBY_FOLDER: &str = "polypary-ruby";
const RUBY_FILE: &str = "file.rb";
const SORBET_OPTIONS: &[&str] =
    &["--lsp", "--disable-watchman", "--typed=true", "--silence-dev-message"];
const TYPESCRIPT_OPTIONS: &[&str] = &["--lsp", "--stdio"];

pub struct Question<'a> {
    pub path: &'a Path,
    pub text: &'a str,
    pub offsets: &'a [usize],
}

impl<'a> Question<'a> {
    fn folder(&self) -> &'a Path {
        self.path.parent().unwrap_or(self.path)
    }
}

pub fn bundled_command(program: &str) -> Command {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    let folder = FOLDER.get_or_init(|| shipped(SERVERS, SERVERS_SOURCE));
    let mut command = Command::new(folder.join(program));
    command.env_clear().stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());

    command
}

pub fn ask_rust(question: &Question) -> Result<Vec<Answer>, String> {
    let single_file_crate = json!({
        "crates": [{ "root_module": question.path, "edition": RUST_EDITION, "deps": [] }],
    });
    let options = json!({
        "linkedProjects": [single_file_crate],
        "checkOnSave": false,
        "cachePriming": { "enable": false },
    });
    let command = bundled_command("rust-analyzer");
    let mut server = Server::start(command, question.folder(), options)?;
    server.wait_until_loaded()?;

    server.definitions("rust", question)
}

pub fn ask_ruby(question: &Question) -> Result<Vec<Answer>, String> {
    let temporary = std::env::temp_dir().canonicalize().map_err(|error| error.to_string())?;
    let empty_folder = temporary.join(format!("{RUBY_FOLDER}-{}", std::process::id()));
    std::fs::create_dir_all(&empty_folder).map_err(|error| error.to_string())?;

    let mut command = bundled_command("sorbet");
    command.args(SORBET_OPTIONS).arg(&empty_folder);
    let copy = Question { path: &empty_folder.join(RUBY_FILE), ..*question };
    let answers = Server::start(command, &empty_folder, json!({}))
        .and_then(|mut server| server.definitions("ruby", &copy));
    let _ = std::fs::remove_dir(&empty_folder);

    answers
}

pub fn ask_typescript(question: &Question) -> Result<Vec<Answer>, String> {
    let mut command = bundled_command("typescript/tsc");
    command.args(TYPESCRIPT_OPTIONS);

    Server::start(command, question.folder(), json!({}))?
        .definitions(typescript_dialect(question.path), question)
}

fn typescript_dialect(path: &Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("tsx") => "typescriptreact",
        Some("jsx") => "javascriptreact",
        Some("js" | "mjs" | "cjs") => "javascript",
        _ => "typescript",
    }
}
