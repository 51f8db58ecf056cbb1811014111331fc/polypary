use tree_sitter::Node;

use super::{Callee, LocalPart, Rules, Step, local};
use crate::features::reading::syntax::{CONDITION, FUNCTION, LEFT, NAME, RIGHT, field};
use crate::shared::graph::LinkKind;

pub const FUNCTION_VALUES: &[&str] =
    &["arrow_function", "function_expression", "generator_function"];

const CONSTRUCTOR: &str = "constructor";
const INITIALIZER: &str = "initializer";
const LOCAL_PARTS: &[LocalPart] = &[
    local("variable_declarator", NAME),
    local("required_parameter", "pattern"),
    local("optional_parameter", "pattern"),
    local("arrow_function", "parameter"),
    local("for_in_statement", LEFT),
    local("catch_clause", "parameter"),
    local("function_declaration", NAME),
];

pub struct TypeScriptRules;

impl Rules for TypeScriptRules {
    fn is_name(&self, node_kind: &str) -> bool {
        matches!(node_kind, "identifier" | "type_identifier" | "shorthand_property_identifier")
    }

    fn is_self(&self, text: &str) -> bool {
        text == "this"
    }

    fn local_parts(&self) -> &'static [LocalPart] {
        LOCAL_PARTS
    }

    fn callee<'t>(
        &self,
        node: Node<'t>,
        _parent: Option<Node<'t>>,
        _text: &str,
    ) -> Option<Callee<'t>> {
        if !matches!(node.kind(), "call_expression" | "new_expression") {
            return None;
        }

        let called = field(node, FUNCTION).or_else(|| field(node, CONSTRUCTOR))?;

        match called.kind() {
            "identifier" | "super" => Some(Callee::plain(called)),
            "member_expression" => Callee::member(called, "property", "object"),
            _ => None,
        }
    }

    fn own_link_kind(&self, step: &Step) -> Option<LinkKind> {
        match step.parent.kind() {
            "if_statement" | "ternary_expression" => step.outside(CONDITION, LinkKind::Branch),
            "switch_case" | "switch_default" | "catch_clause" => Some(LinkKind::Branch),
            "for_in_statement" => step.outside(RIGHT, LinkKind::Loop),
            "for_statement" => step.outside(INITIALIZER, LinkKind::Loop),
            "while_statement" | "do_statement" => Some(LinkKind::Loop),
            "function_declaration" | "generator_function_declaration" | "method_definition" => {
                Some(LinkKind::Callback)
            }
            kind => FUNCTION_VALUES.contains(&kind).then_some(LinkKind::Callback),
        }
    }
}
