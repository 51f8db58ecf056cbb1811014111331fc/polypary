use tree_sitter::Node;

use super::{Callee, LocalPart, Rules, Step, all_local};
use crate::features::reading::syntax::{BODY, CONDITION, NAME, field};
use crate::shared::graph::LinkKind;

const LOCAL_PARTS: &[LocalPart] = &[all_local("declaration_command")];

pub struct BashRules;

impl Rules for BashRules {
    fn is_name(&self, node_kind: &str) -> bool {
        node_kind == "variable_name"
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
        if node.kind() != "command" {
            return None;
        }

        let word = field(node, NAME)?.named_child(0)?;

        (word.kind() == "word").then(|| Callee::plain(word))
    }

    fn own_link_kind(&self, step: &Step) -> Option<LinkKind> {
        match step.parent.kind() {
            "if_statement" => step.outside(CONDITION, LinkKind::Branch),
            "elif_clause" | "else_clause" | "case_item" => Some(LinkKind::Branch),
            "list" => {
                let runs_first = step.parent.named_child(0) == Some(step.child);

                (!runs_first).then_some(LinkKind::Branch)
            }
            "while_statement" => Some(LinkKind::Loop),
            "for_statement" | "c_style_for_statement" => step.inside(BODY, LinkKind::Loop),
            "function_definition" => Some(LinkKind::Callback),
            _ => None,
        }
    }
}
