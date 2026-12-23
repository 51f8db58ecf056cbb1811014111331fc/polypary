use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use super::Reference;
use super::calls::Call;
use super::locals::LocalNames;
use crate::features::reading::cards::Collector;
use crate::features::reading::rules::{Callee, Rules, Step, rules};
use crate::features::reading::syntax::{
    BLOCK, CONDITION, Child, FUNCTION, METHOD, NAME, RECEIVER, children,
};
use crate::features::reading::targets::{Source, Target};
use crate::shared::graph::LinkKind;
use crate::shared::language::Language;

const CALL_PARTS: &[&str] = &[FUNCTION, "constructor", METHOD, RECEIVER, NAME, BLOCK];
const LANGUAGES_WITH_IMPORTS: &[Language] = &[Language::TypeScript, Language::Go, Language::Rust];
const MACRO_TOKENS: &str = "token_tree";
const MODIFIER_SUFFIX: &str = "_modifier";

pub struct Scope<'a, 't> {
    pub collected: &'a Collector<'t>,
    pub targets_by_name: HashMap<&'a str, Vec<usize>>,
    pub source_roots: HashSet<usize>,
}

#[derive(Default)]
pub struct Guess {
    pub target: Option<usize>,
    pub is_certain: bool,
}

impl Guess {
    pub fn certain(target: Option<usize>) -> Self {
        Self { target, is_certain: true }
    }

    pub fn uncertain(target: Option<usize>) -> Self {
        Self { target, is_certain: false }
    }
}

pub struct Walker<'a, 't> {
    pub scope: &'a Scope<'a, 't>,
    pub language: Language,
    pub rules: &'static dyn Rules,
    pub source: &'a Source<'t>,
    pub locals: HashSet<&'t str>,
    references: Vec<Reference>,
}

impl<'a, 't> Walker<'a, 't> {
    pub fn new(scope: &'a Scope<'a, 't>, source: &'a Source<'t>) -> Self {
        let Collector { language, text, .. } = *scope.collected;
        let rules = rules(language);
        let locals = LocalNames::find(rules, text, source);

        Self { scope, language, rules, source, locals, references: vec![] }
    }

    pub fn walk(mut self) -> Vec<Reference> {
        let root = self.source.root;

        if !self.source.is_declaration {
            self.visit(root, None, LinkKind::Always);

            return self.references;
        }

        for (child, _) in children(root) {
            if Some(child) != self.source.name {
                self.visit(child, Some(root), LinkKind::Always);
            }
        }

        self.references
    }

    pub fn visit(&mut self, node: Node<'t>, parent: Option<Node<'t>>, kind: LinkKind) {
        let is_another_card =
            node != self.source.root && self.scope.source_roots.contains(&node.id());

        if is_another_card {
            return;
        }

        let inside = self.in_running_order(node);

        match self.rules.callee(node, parent, self.scope.collected.text) {
            Some(callee) => self.visit_call(node, callee, &inside, kind),
            None => self.visit_other(node, parent, &inside, kind),
        }
    }

    fn visit_call(
        &mut self,
        node: Node<'t>,
        callee: Callee<'t>,
        inside: &[Child<'t>],
        kind: LinkKind,
    ) {
        if let Some(receiver) = callee.receiver.filter(|_| !inside.is_empty()) {
            self.visit(receiver, None, kind);
        }

        let is_call_part =
            |field: Option<&str>| field.is_some_and(|field| CALL_PARTS.contains(&field));

        for child in inside.iter().filter(|(_, field)| !is_call_part(*field)) {
            self.step_into(node, child, kind);
        }

        if self.runs_code() {
            let call = Call { name: callee.name, receiver: callee.receiver, whole: node };
            self.call(call, self.rules.scheduled_call(node).unwrap_or(kind));
        }

        for child in inside.iter().filter(|(_, field)| *field == Some(BLOCK)) {
            self.step_into(node, child, kind);
        }
    }

    fn visit_other(
        &mut self,
        node: Node<'t>,
        parent: Option<Node<'t>>,
        inside: &[Child<'t>],
        kind: LinkKind,
    ) {
        match node.kind() {
            "member_expression" if self.language == Language::TypeScript => self.member(node, kind),
            "jsx_closing_element" => {}
            "simple_symbol" => self.symbol(node, parent),
            leaf if self.rules.is_name(leaf) => self.name(node, kind),
            _ => {
                for child in inside {
                    self.step_into(node, child, kind);
                }
            }
        }
    }

    fn step_into(&mut self, parent: Node<'t>, (child, field): &Child<'t>, kind: LinkKind) {
        let text = self.scope.collected.text;
        let step = Step { parent, child: *child, field: *field, text };

        self.visit(*child, Some(parent), self.rules.link_kind(&step).unwrap_or(kind));
    }

    fn in_running_order(&self, node: Node<'t>) -> Vec<Child<'t>> {
        let mut inside = children(node);

        if node.kind().ends_with(MODIFIER_SUFFIX) {
            inside.sort_by_key(|(_, field)| *field != Some(CONDITION));
        }

        if node.kind() == MACRO_TOKENS {
            self.put_macro_arguments_first(node, &mut inside);
        }

        inside
    }

    fn put_macro_arguments_first(&self, tokens: Node<'t>, inside: &mut [Child<'t>]) {
        let mut at = 0;

        while at + 1 < inside.len() {
            let name = inside[at].0;

            if self.rules.callee(name, Some(tokens), self.scope.collected.text).is_some() {
                inside.swap(at, at + 1);
                at += 1;
            }

            at += 1;
        }
    }

    pub fn text_of(&self, node: Node) -> &'t str {
        &self.scope.collected.text[node.byte_range()]
    }

    pub fn target(&self, at: usize) -> &'a Target {
        &self.scope.collected.targets[at]
    }

    pub fn runs_code(&self) -> bool {
        !self.scope.collected.cards[self.source.card].is_data()
    }

    pub fn targets_named(&self, name: &str, passes: impl Fn(&Target) -> bool) -> Vec<usize> {
        let all = self.scope.targets_by_name.get(name).into_iter().flatten();

        all.copied().filter(|&at| passes(self.target(at))).collect()
    }

    pub fn owned_by(&self, options: &[usize], owner: Option<&str>) -> Option<usize> {
        options.iter().copied().find(|&at| self.target(at).owner.as_deref() == owner)
    }

    pub fn refer(&mut self, name: Node, kind: LinkKind, mut options: Vec<usize>, guess: Guess) {
        let card = self.source.card;
        options.retain(|&at| kind != LinkKind::Data || self.target(at).card != card);

        if !options.is_empty() {
            self.push(name, kind, options, guess);
        }
    }

    pub fn refer_elsewhere(&mut self, name: Node, kind: LinkKind) {
        if LANGUAGES_WITH_IMPORTS.contains(&self.language) && self.runs_code() {
            self.push(name, kind, vec![], Guess::default());
        }
    }

    fn push(&mut self, name: Node, kind: LinkKind, options: Vec<usize>, guess: Guess) {
        self.references.push(Reference {
            from: self.source.card,
            at: name.byte_range(),
            kind,
            options,
            guess: guess.target,
            is_certain: guess.is_certain,
        });
    }
}
