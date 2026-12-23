use tree_sitter::Node;

use super::{Collector, DataDeclaration, ON_LOAD, Owner};
use crate::features::reading::syntax::{
    ARGUMENTS, BODY, LEFT, NAME, RECEIVER, field, is_comment, named_children,
};
use crate::features::reading::targets::TargetKind;
use crate::shared::graph::Card;

const CLASS: &str = "class";
const CLASS_METHOD_SUFFIX: &str = ".self";
const HIDING_WORDS: &[&str] = &["private", "protected"];
const IMPORT_WORDS: &[&str] = &["require", "require_relative"];
const METHOD_SUFFIX: &str = "method";
const MODULE: &str = "module";
const PUBLIC: &str = "public";
const SELF: &str = "self";

#[derive(Default)]
struct Section<'t> {
    statements: Vec<Node<'t>>,
    is_private: bool,
}

impl<'t> Collector<'t> {
    pub(super) fn collect_ruby(&mut self, root: Node<'t>) {
        let on_load = self.ruby_section(named_children(root), None);
        let names = constant_names(&on_load);

        self.add_starting_code(ON_LOAD, on_load, names);
    }

    fn ruby_section(&mut self, nodes: Vec<Node<'t>>, owner: Option<&str>) -> Vec<Node<'t>> {
        let mut section = Section::default();

        for node in nodes {
            self.ruby_statement(node, owner, &mut section);
        }

        section.statements
    }

    fn ruby_statement(&mut self, node: Node<'t>, owner: Option<&str>, section: &mut Section<'t>) {
        let wrapped = wrapped_method(node);
        let definition = wrapped.unwrap_or(node);
        let text = self.text_of(node);

        match definition.kind() {
            "method" => {
                let is_hidden_here =
                    wrapped.is_some() && HIDING_WORDS.iter().any(|word| text.starts_with(word));
                let is_exported = owner.is_some() && !section.is_private && !is_hidden_here;
                let card = Card { is_exported, ..Card::default() };
                self.add_function(definition, Owner::of_type(owner), card);
            }
            "singleton_method" => self.ruby_class_method(definition, owner),
            CLASS | MODULE if field(node, NAME).is_some() => self.ruby_class(node),
            _ if is_comment(definition) => {}
            _ if HIDING_WORDS.contains(&text) => section.is_private = true,
            _ if text == PUBLIC => section.is_private = false,
            _ if is_import(text) => self.hidden_lines += 1,
            _ => section.statements.push(node),
        }
    }

    fn ruby_class_method(&mut self, node: Node<'t>, class: Option<&str>) {
        let owner = class.map(|class| format!("{class}{CLASS_METHOD_SUFFIX}"));
        let name = format!("{}.{}", class.unwrap_or(SELF), self.full_name(node));
        let card = Card { is_exported: true, name, ..Card::default() };

        self.add_function(node, Owner::of_type(owner.as_deref()), card);
    }

    fn ruby_class(&mut self, node: Node<'t>) {
        let members = field(node, BODY).map(named_children).unwrap_or_default();
        let statements = self.ruby_section(members, Some(self.name_of(node)));
        let id = self.add_data(DataDeclaration {
            node,
            statement: node,
            word: if node.kind() == CLASS { CLASS } else { MODULE },
            body: statements.iter().map(|statement| statement.byte_range()).collect(),
            is_exported: false,
        });
        self.cards[id].params =
            field(node, "superclass").into_iter().map(|parent| parent.byte_range()).collect();

        for name in constant_names(&statements) {
            self.add_target(name, TargetKind::Value, None, id);
        }
    }
}

fn wrapped_method(node: Node<'_>) -> Option<Node<'_>> {
    if node.kind() != "call" || field(node, RECEIVER).is_some() {
        return None;
    }

    let arguments = named_children(field(node, ARGUMENTS)?);

    arguments.into_iter().find(|argument| argument.kind().ends_with(METHOD_SUFFIX))
}

fn is_import(text: &str) -> bool {
    text.split([' ', '(']).next().is_some_and(|word| IMPORT_WORDS.contains(&word))
}

fn constant_names<'t>(statements: &[Node<'t>]) -> Vec<Node<'t>> {
    let assignments = statements.iter().filter(|statement| statement.kind() == "assignment");
    let names = assignments.filter_map(|assignment| field(*assignment, LEFT));

    names.filter(|name| name.kind() == "constant").collect()
}
