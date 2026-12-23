use tree_sitter::Node;

use super::{Callee, LocalPart, Rules, Step, local};
use crate::features::reading::syntax::{BODY, CONDITION, FUNCTION, NAME, VALUE, field};
use crate::shared::graph::LinkKind;

const IDENTIFIER: &str = "identifier";
const PATTERN: &str = "pattern";
const MACRO_TOKENS: &str = "token_tree";
const LOCAL_PARTS: &[LocalPart] = &[
    local("let_declaration", PATTERN),
    local("parameter", PATTERN),
    local("for_expression", PATTERN),
    local("closure_expression", "parameters"),
    local("let_condition", PATTERN),
];

pub struct RustRules;

impl Rules for RustRules {
    fn is_name(&self, node_kind: &str) -> bool {
        matches!(node_kind, "identifier" | "type_identifier" | "field_identifier")
    }

    fn is_self(&self, text: &str) -> bool {
        matches!(text, "self" | "Self")
    }

    fn local_parts(&self) -> &'static [LocalPart] {
        LOCAL_PARTS
    }

    fn callee<'t>(
        &self,
        node: Node<'t>,
        parent: Option<Node<'t>>,
        text: &str,
    ) -> Option<Callee<'t>> {
        let is_in_macro = parent.is_some_and(|parent| parent.kind() == MACRO_TOKENS);

        match node.kind() {
            IDENTIFIER if is_in_macro => macro_callee(node, text),
            "call_expression" => call_callee(node),
            _ => None,
        }
    }

    fn own_link_kind(&self, step: &Step) -> Option<LinkKind> {
        match step.parent.kind() {
            "if_expression" => step.outside(CONDITION, LinkKind::Branch),
            "match_arm" => Some(LinkKind::Branch),
            "let_declaration" => step.inside("alternative", LinkKind::Branch),
            "for_expression" => step.inside(BODY, LinkKind::Loop),
            "while_expression" | "loop_expression" => Some(LinkKind::Loop),
            "closure_expression" | "function_item" => Some(LinkKind::Callback),
            _ => None,
        }
    }
}

fn macro_callee<'t>(name: Node<'t>, text: &str) -> Option<Callee<'t>> {
    let arguments = name.next_sibling()?;

    if arguments.kind() != MACRO_TOKENS || !text[arguments.byte_range()].starts_with('(') {
        return None;
    }

    let joiner =
        name.prev_sibling().filter(|before| matches!(&text[before.byte_range()], "." | "::"));

    Some(Callee { name, receiver: joiner.and_then(|joiner| joiner.prev_sibling()) })
}

fn call_callee(call: Node<'_>) -> Option<Callee<'_>> {
    let mut called = field(call, FUNCTION)?;

    if called.kind() == "generic_function" {
        called = field(called, FUNCTION)?;
    }

    match called.kind() {
        IDENTIFIER => Some(Callee::plain(called)),
        "field_expression" => Callee::member(called, "field", VALUE),
        "scoped_identifier" => Callee::member(called, NAME, "path"),
        _ => None,
    }
}
