use std::collections::HashSet;

use tree_sitter::Node;

use crate::features::reading::rules::{LocalPart, Rules};
use crate::features::reading::syntax::{Child, children, descendants};
use crate::features::reading::targets::Source;

const DESTRUCTURED_NAME: &str = "shorthand_property_identifier_pattern";

pub struct LocalNames<'a, 't> {
    rules: &'static dyn Rules,
    text: &'t str,
    source: &'a Source<'t>,
    found: HashSet<&'t str>,
}

impl<'a, 't> LocalNames<'a, 't> {
    pub fn find(
        rules: &'static dyn Rules,
        text: &'t str,
        source: &'a Source<'t>,
    ) -> HashSet<&'t str> {
        let mut names = Self { rules, text, source, found: HashSet::new() };
        names.visit(source.root, None);

        names.found
    }

    fn visit(&mut self, node: Node<'t>, parent: Option<Node<'t>>) {
        let inside = children(node);

        if !self.declares_the_card(node, parent) {
            for part in self.rules.local_parts().iter().filter(|part| part.node == node.kind()) {
                self.add(part, &inside);
            }
        }

        for (child, _) in inside {
            self.visit(child, Some(node));
        }
    }

    fn declares_the_card(&self, node: Node, parent: Option<Node>) -> bool {
        if self.source.is_declaration {
            return node == self.source.root;
        }

        parent.is_none_or(|parent| parent == self.source.root)
    }

    fn add(&mut self, part: &LocalPart, inside: &[Child<'t>]) {
        let (rules, text) = (self.rules, self.text);
        let is_name = |node: Node| rules.is_name(node.kind()) || node.kind() == DESTRUCTURED_NAME;
        let named_parts =
            inside.iter().filter(|(_, field)| part.field.is_none() || *field == part.field);

        for (child, _) in named_parts {
            self.found
                .extend(descendants(*child, &is_name).iter().map(|name| &text[name.byte_range()]));
        }
    }
}
