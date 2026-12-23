use std::path::PathBuf;

use crate::shared::lines::Span;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LinkKind {
    Always,
    Branch,
    Loop,
    Callback,
    Deferred,
    Goroutine,
    Data,
}

#[derive(Clone, Default, Debug)]
pub struct Card {
    pub name: String,
    pub data_word: Option<&'static str>,
    pub is_start: bool,
    pub is_exported: bool,
    pub is_async: bool,
    pub params: Vec<Span>,
    pub returns: Option<Span>,
    pub line: usize,
    pub body: Vec<Span>,
    pub other_file: Option<PathBuf>,
}

impl Card {
    pub fn is_data(&self) -> bool {
        self.data_word.is_some()
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Link {
    pub from: usize,
    pub to: usize,
    pub kind: LinkKind,
    pub at: Span,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TokenClass {
    Keyword,
    Text,
    Number,
    Comment,
}
