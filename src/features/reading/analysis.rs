use std::collections::HashMap;
use std::path::{Path, PathBuf};

use tree_sitter::Parser;

use super::cards::Collector;
use super::grammar::grammar;
use super::highlight::{Token, highlight};
use super::references::{Reference, find_references};
use super::targets::Target;
use crate::shared::graph::Card;
use crate::shared::language::Language;
use crate::shared::place::Place;

const NOT_SUPPORTED: &str = "this file type is not supported";
const NOT_PARSED: &str = "the parser gave up";

pub struct Analysis {
    pub path: PathBuf,
    pub language: Language,
    pub text: String,
    pub cards: Vec<Card>,
    pub tokens: Vec<Token>,
    pub hidden_lines: usize,
    pub(super) targets: Vec<Target>,
    pub(super) references: Vec<Reference>,
    pub(super) outside_cards: HashMap<Place, usize>,
}

pub fn analyze(path: &Path, text: String) -> Result<Analysis, String> {
    let language = Language::of(path).ok_or(NOT_SUPPORTED)?;
    let mut parser = Parser::new();
    parser.set_language(&grammar(language, path)).map_err(|error| error.to_string())?;

    let tree = parser.parse(&text, None).ok_or(NOT_PARSED)?;
    let collected = Collector::collect(language, &text, tree.root_node());
    let references = find_references(&collected);
    let mut tokens = vec![];
    highlight(tree.root_node(), &mut tokens);

    let Collector { cards, targets, hidden_lines, .. } = collected;

    Ok(Analysis {
        path: path.to_owned(),
        language,
        cards,
        tokens,
        hidden_lines,
        targets,
        references,
        text,
        outside_cards: HashMap::new(),
    })
}
