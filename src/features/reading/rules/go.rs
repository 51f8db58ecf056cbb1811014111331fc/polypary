use tree_sitter::Node;

use super::{Callee, LocalPart, Rules, Step, local};
use crate::features::reading::syntax::{CONDITION, FUNCTION, LEFT, NAME, field};
use crate::shared::graph::LinkKind;

const CALL: &str = "call_expression";
const CASE_SUFFIX: &str = "_case";
const INITIALIZER: &str = "initializer";
const RANGE: &str = "range_clause";
const LOCAL_PARTS: &[LocalPart] = &[
    local("short_var_declaration", LEFT),
    local(RANGE, LEFT),
    local("var_spec", NAME),
    local("const_spec", NAME),
    local("parameter_declaration", NAME),
];

pub struct GoRules;

impl Rules for GoRules {
    fn is_name(&self, node_kind: &str) -> bool {
        matches!(node_kind, "identifier" | "type_identifier" | "field_identifier")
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
        if node.kind() != CALL {
            return None;
        }

        let called = field(node, FUNCTION)?;

        match called.kind() {
            "identifier" => Some(Callee::plain(called)),
            "selector_expression" => Callee::member(called, "field", "operand"),
            _ => None,
        }
    }

    fn scheduled_call(&self, call: Node) -> Option<LinkKind> {
        match call.parent()?.kind() {
            "defer_statement" => Some(LinkKind::Deferred),
            "go_statement" => Some(LinkKind::Goroutine),
            _ => None,
        }
    }

    fn own_link_kind(&self, step: &Step) -> Option<LinkKind> {
        match step.parent.kind() {
            "if_statement" if step.is_in(INITIALIZER) => None,
            "if_statement" => step.outside(CONDITION, LinkKind::Branch),
            "for_statement" => (step.child.kind() != RANGE).then_some(LinkKind::Loop),
            "func_literal" => self.function_value_kind(step.parent),
            kind => kind.ends_with(CASE_SUFFIX).then_some(LinkKind::Branch),
        }
    }
}

impl GoRules {
    fn function_value_kind(&self, function: Node) -> Option<LinkKind> {
        let call = function
            .parent()
            .filter(|parent| parent.kind() == CALL && field(*parent, FUNCTION) == Some(function));

        match call {
            Some(call) => self.scheduled_call(call),
            None => Some(LinkKind::Callback),
        }
    }
}
