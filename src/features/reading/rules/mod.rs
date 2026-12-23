mod bash;
mod go;
mod ruby;
mod rust;
mod typescript;

use tree_sitter::Node;

use super::syntax::{RIGHT, field};
use crate::shared::graph::LinkKind;
use crate::shared::language::Language;

pub use typescript::FUNCTION_VALUES;

const OPERATOR: &str = "operator";
const SHORT_CIRCUITS: &[&str] = &["&&", "||", "??", "and", "or", "||=", "&&=", "??="];

pub struct Callee<'t> {
    pub name: Node<'t>,
    pub receiver: Option<Node<'t>>,
}

impl<'t> Callee<'t> {
    fn plain(name: Node<'t>) -> Self {
        Self { name, receiver: None }
    }

    fn member(node: Node<'t>, name: &str, receiver: &str) -> Option<Self> {
        Some(Self { name: field(node, name)?, receiver: field(node, receiver) })
    }
}

pub struct LocalPart {
    pub node: &'static str,
    pub field: Option<&'static str>,
}

const fn local(node: &'static str, field: &'static str) -> LocalPart {
    LocalPart { node, field: Some(field) }
}

const fn all_local(node: &'static str) -> LocalPart {
    LocalPart { node, field: None }
}

pub struct Step<'a, 't> {
    pub parent: Node<'t>,
    pub child: Node<'t>,
    pub field: Option<&'static str>,
    pub text: &'a str,
}

impl Step<'_, '_> {
    fn is_in(&self, name: &str) -> bool {
        self.field == Some(name)
    }

    fn inside(&self, name: &str, kind: LinkKind) -> Option<LinkKind> {
        self.is_in(name).then_some(kind)
    }

    fn outside(&self, name: &str, kind: LinkKind) -> Option<LinkKind> {
        (!self.is_in(name)).then_some(kind)
    }

    fn is_short_circuit(&self) -> bool {
        let operator = field(self.parent, OPERATOR).map(|node| &self.text[node.byte_range()]);

        self.is_in(RIGHT) && operator.is_some_and(|operator| SHORT_CIRCUITS.contains(&operator))
    }
}

pub trait Rules {
    fn is_name(&self, node_kind: &str) -> bool;

    fn local_parts(&self) -> &'static [LocalPart];

    fn callee<'t>(
        &self,
        node: Node<'t>,
        parent: Option<Node<'t>>,
        text: &str,
    ) -> Option<Callee<'t>>;

    fn own_link_kind(&self, step: &Step) -> Option<LinkKind>;

    fn is_self(&self, _text: &str) -> bool {
        false
    }

    fn scheduled_call(&self, _call: Node) -> Option<LinkKind> {
        None
    }

    fn link_kind(&self, step: &Step) -> Option<LinkKind> {
        if step.is_short_circuit() {
            return Some(LinkKind::Branch);
        }

        self.own_link_kind(step)
    }
}

pub fn rules(language: Language) -> &'static dyn Rules {
    match language {
        Language::TypeScript => &typescript::TypeScriptRules,
        Language::Go => &go::GoRules,
        Language::Rust => &rust::RustRules,
        Language::Ruby => &ruby::RubyRules,
        Language::Bash => &bash::BashRules,
    }
}
