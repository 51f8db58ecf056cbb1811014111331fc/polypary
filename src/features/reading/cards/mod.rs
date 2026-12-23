mod bash;
mod go;
mod ruby;
mod rust;
mod typescript;

use tree_sitter::Node;

use super::syntax::{BLOCK, BODY, NAME, TYPE_PARAMETERS, field, is_comment, named_children, row};
use super::targets::{Source, Target, TargetKind};
use crate::shared::graph::Card;
use crate::shared::language::Language;
use crate::shared::lines::Span;

const ATTRIBUTE: &str = "attribute";
const BLOCKS: &[&str] = &[
    BLOCK,
    "compound_statement",
    "subshell",
    "statement_block",
    "object_type",
    "interface_body",
    "enum_body",
];
const BLOCK_SUFFIX: &str = "_list";
const BRACES: [char; 2] = ['{', '('];
const CONSTANTS: &str = "constants";
const CONSTANT_WORD: &str = "const";
const ON_LOAD: &str = "on load";
const RETURN_TYPE_PREFIX: [char; 2] = [':', ' '];
const SHEBANG: &str = "#!";
const UNNAMED: &str = "default";

pub struct Collector<'t> {
    pub language: Language,
    pub text: &'t str,
    pub cards: Vec<Card>,
    pub targets: Vec<Target>,
    pub sources: Vec<Source<'t>>,
    pub hidden_lines: usize,
}

#[derive(Clone, Default)]
struct Owner {
    type_name: Option<String>,
    receiver: Option<String>,
    module: Option<String>,
}

impl Owner {
    fn of_type(name: Option<&str>) -> Self {
        Self { type_name: name.map(str::to_owned), ..Self::default() }
    }

    fn label(&self) -> Option<&String> {
        self.type_name.as_ref().or(self.module.as_ref())
    }
}

struct DataDeclaration<'t> {
    node: Node<'t>,
    statement: Node<'t>,
    word: &'static str,
    body: Vec<Span>,
    is_exported: bool,
}

impl<'t> Collector<'t> {
    pub fn collect(language: Language, text: &'t str, root: Node<'t>) -> Self {
        let mut collector = Self {
            language,
            text,
            cards: vec![],
            targets: vec![],
            sources: vec![],
            hidden_lines: 0,
        };

        match language {
            Language::TypeScript => collector.collect_typescript(root),
            Language::Go => collector.collect_go(root),
            Language::Rust => collector.collect_rust(root),
            Language::Ruby => collector.collect_ruby(root),
            Language::Bash => collector.collect_bash(root),
        }

        collector
    }

    fn text_of(&self, node: Node) -> &'t str {
        &self.text[node.byte_range()]
    }

    fn name_of(&self, node: Node) -> &'t str {
        field(node, NAME).map_or(UNNAMED, |name| self.text_of(name))
    }

    fn type_parameters(&self, node: Node) -> &'t str {
        field(node, TYPE_PARAMETERS).map_or("", |parameters| self.text_of(parameters))
    }

    fn full_name(&self, node: Node) -> String {
        format!("{}{}", self.name_of(node), self.type_parameters(node))
    }

    fn without_braces(&self, node: Node) -> Span {
        let is_block = BLOCKS.contains(&node.kind()) || node.kind().ends_with(BLOCK_SUFFIX);

        if is_block && self.text_of(node).starts_with(BRACES) {
            return node.start_byte() + 1..node.end_byte() - 1;
        }

        node.byte_range()
    }

    fn body_of(&self, node: Node) -> Option<Span> {
        field(node, BODY).map(|body| self.without_braces(body))
    }

    fn body_with_comments(
        &self,
        statement: Node,
        body: impl IntoIterator<Item = Span>,
    ) -> Vec<Span> {
        self.comments_above(statement).into_iter().chain(body).collect()
    }

    fn comments_above(&self, node: Node) -> Option<Span> {
        let mut first = node;

        while let Some(note) =
            first.prev_named_sibling().filter(|note| self.is_attached(*note, first))
        {
            first = note;
        }

        if first == node {
            return None;
        }

        Some(first.start_byte()..node.prev_named_sibling()?.end_byte())
    }

    fn is_attached(&self, note: Node, below: Node) -> bool {
        let is_note = is_comment(note) || note.kind() == "attribute_item";
        let text = self.text_of(note);
        let end = note.start_byte() + text.trim_end().len();
        let line_breaks = self.text[end..below.start_byte()].matches('\n').count();
        let is_after_code =
            note.prev_named_sibling().is_some_and(|before| before.end_position().row == row(note));

        is_note && line_breaks <= 1 && !is_after_code && !text.starts_with(SHEBANG)
    }

    fn with_comments(&self, node: Node) -> Span {
        let start = self.comments_above(node).map_or(node.start_byte(), |above| above.start);

        start..node.end_byte()
    }

    fn params(&self, function: Node) -> Vec<Span> {
        let list = field(function, "parameters").map(named_children).unwrap_or_default();
        let single = field(function, "parameter");
        let is_param = |node: &Node| !is_comment(*node) && !node.kind().contains(ATTRIBUTE);

        list.into_iter().chain(single).filter(is_param).map(|param| param.byte_range()).collect()
    }

    fn returns(&self, function: Node) -> Option<Span> {
        let node = field(function, "result").or_else(|| field(function, "return_type"))?;
        let text = self.text_of(node);
        let skipped = text.len() - text.trim_start_matches(RETURN_TYPE_PREFIX).len();

        Some(node.start_byte() + skipped..node.end_byte())
    }

    fn add_target(&mut self, name: Node, kind: TargetKind, owner: Option<String>, card: usize) {
        let lines = vec![row(name)];

        self.targets.push(Target { name: self.text_of(name).to_owned(), kind, owner, card, lines });
    }

    fn add_card(
        &mut self,
        card: Card,
        root: Node<'t>,
        name: Option<Node<'t>>,
        kind: TargetKind,
        owner: Owner,
    ) -> usize {
        let id = self.cards.len();
        self.cards.push(card);

        if let Some(name) = name {
            self.add_target(name, kind, owner.type_name.clone(), id);
        }

        self.sources.push(Source {
            card: id,
            root,
            is_declaration: true,
            name,
            owner: owner.type_name,
            receiver: owner.receiver,
        });

        id
    }

    fn add_function(&mut self, node: Node<'t>, owner: Owner, extra: Card) {
        let prefix = owner
            .label()
            .map_or(String::new(), |label| format!("{label}{}", member_joiner(self.language)));
        let default_name = format!("{prefix}{}", self.full_name(node));
        let card = Card {
            name: if extra.name.is_empty() { default_name } else { extra.name },
            params: extra.params.into_iter().chain(self.params(node)).collect(),
            returns: self.returns(node),
            line: row(node),
            body: self.body_with_comments(node, self.body_of(node)),
            ..extra
        };

        self.add_card(card, node, field(node, NAME), TargetKind::Function, owner);
    }

    fn add_data(&mut self, declaration: DataDeclaration<'t>) -> usize {
        let DataDeclaration { node, statement, word, body, is_exported } = declaration;
        let card = Card {
            name: self.full_name(node),
            data_word: Some(word),
            is_exported,
            line: row(statement),
            body: self.body_with_comments(statement, body),
            ..Card::default()
        };

        self.add_card(card, node, field(node, NAME), TargetKind::Type, Owner::default())
    }

    fn add_group(&mut self, statements: Vec<Node<'t>>, names: Vec<Node<'t>>, extra: Card) {
        let Some(first) = statements.first() else { return };
        let id = self.cards.len();
        let body = statements.iter().map(|statement| self.with_comments(*statement)).collect();
        self.cards.push(Card { line: row(*first), body, ..extra });
        self.sources.extend(statements.into_iter().map(|root| Source::statement(id, root)));

        for name in names {
            self.add_target(name, TargetKind::Value, None, id);
        }
    }

    fn add_constants(&mut self, statements: Vec<Node<'t>>, names: Vec<Node<'t>>) {
        let card =
            Card { name: CONSTANTS.into(), data_word: Some(CONSTANT_WORD), ..Card::default() };

        self.add_group(statements, names, card);
    }

    fn add_starting_code(&mut self, title: &str, statements: Vec<Node<'t>>, names: Vec<Node<'t>>) {
        let card = Card { name: title.into(), is_start: true, ..Card::default() };

        self.add_group(statements, names, card);
    }
}

fn member_joiner(language: Language) -> &'static str {
    match language {
        Language::Rust => "::",
        Language::Ruby => "#",
        _ => ".",
    }
}
