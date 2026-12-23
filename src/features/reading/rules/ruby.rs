use tree_sitter::Node;

use super::{Callee, LocalPart, Rules, Step, all_local, local};
use crate::features::reading::syntax::{BLOCK, BODY, CONDITION, LEFT, METHOD, RECEIVER, field};
use crate::shared::graph::LinkKind;

const LOOP_PREFIX: &str = "each";
const LOOPS: &[&str] = &[
    "map",
    "flat_map",
    "times",
    "upto",
    "downto",
    "step",
    "select",
    "filter",
    "filter_map",
    "reject",
    "sum",
    "reduce",
    "inject",
    "find",
    "detect",
    "any?",
    "all?",
    "none?",
    "loop",
    "group_by",
    "sort_by",
    "min_by",
    "max_by",
    "partition",
    "zip",
    "cycle",
];
const LOCAL_PARTS: &[LocalPart] = &[
    local("assignment", LEFT),
    all_local("method_parameters"),
    all_local("block_parameters"),
    all_local("exception_variable"),
    local("for", "pattern"),
];

pub struct RubyRules;

impl Rules for RubyRules {
    fn is_name(&self, node_kind: &str) -> bool {
        matches!(node_kind, "identifier" | "constant")
    }

    fn is_self(&self, text: &str) -> bool {
        text == "self"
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
        if node.kind() != "call" {
            return None;
        }

        Callee::member(node, METHOD, RECEIVER)
    }

    fn own_link_kind(&self, step: &Step) -> Option<LinkKind> {
        match step.parent.kind() {
            "if" | "unless" | "if_modifier" | "unless_modifier" | "conditional" => {
                step.outside(CONDITION, LinkKind::Branch)
            }
            "elsif" | "when" | "in_clause" | "rescue" | "rescue_modifier" => Some(LinkKind::Branch),
            "while" | "until" | "while_modifier" | "until_modifier" => Some(LinkKind::Loop),
            "for" => step.inside(BODY, LinkKind::Loop),
            "call" if step.is_in(BLOCK) => Some(block_kind(step)),
            "lambda" => Some(LinkKind::Callback),
            _ => (step.child.kind() == "method").then_some(LinkKind::Callback),
        }
    }
}

fn block_kind(step: &Step) -> LinkKind {
    let method = field(step.parent, METHOD).map_or("", |node| &step.text[node.byte_range()]);

    if method.starts_with(LOOP_PREFIX) || LOOPS.contains(&method) {
        return LinkKind::Loop;
    }

    LinkKind::Callback
}
