use tree_sitter::Node;

use super::{Collector, Owner};
use crate::features::reading::syntax::{NAME, descendants, field, is_comment, named_children};
use crate::shared::graph::Card;

const ASSIGNMENT: &str = "variable_assignment";
const SCRIPT: &str = "script";

impl<'t> Collector<'t> {
    pub(super) fn collect_bash(&mut self, root: Node<'t>) {
        let mut script = vec![];

        for node in named_children(root) {
            if node.kind() == "function_definition" {
                self.add_function(node, Owner::default(), Card::default());
            } else if !is_comment(node) {
                script.push(node);
            }
        }

        let names = script.iter().flat_map(|node| variable_names(*node)).collect();
        self.add_starting_code(SCRIPT, script, names);
    }
}

fn variable_names(statement: Node<'_>) -> Vec<Node<'_>> {
    if !matches!(statement.kind(), ASSIGNMENT | "declaration_command") {
        return vec![];
    }

    let assignments = descendants(statement, &|node| node.kind() == ASSIGNMENT);

    assignments.into_iter().filter_map(|assignment| field(assignment, NAME)).collect()
}
