use tree_sitter::Node;

use super::{Collector, DataDeclaration, Owner};
use crate::features::reading::syntax::{
    NAME, RECEIVER, TYPE, children, descendants, field, is_comment, named_children,
};
use crate::shared::graph::Card;
use crate::shared::lines::Span;

const PACKAGE_VARIABLES: &str = "package variables";
const STARTING_FUNCTIONS: &[&str] = &["main", "init"];

#[derive(Default)]
struct Declarations<'t> {
    constants: Vec<Node<'t>>,
    variables: Vec<Node<'t>>,
}

impl<'t> Collector<'t> {
    pub(super) fn collect_go(&mut self, root: Node<'t>) {
        let mut found = Declarations::default();

        for node in named_children(root) {
            match node.kind() {
                "function_declaration" => self.go_function(node),
                "method_declaration" => self.go_method(node),
                "type_declaration" => self.go_types(node),
                "const_declaration" => found.constants.push(node),
                "var_declaration" => found.variables.push(node),
                _ if is_comment(node) => {}
                _ => self.hidden_lines += 1,
            }
        }

        let constant_names = declared_names(&found.constants, "const_spec");
        let variable_names = declared_names(&found.variables, "var_spec");
        self.add_constants(found.constants, constant_names);
        self.add_starting_code(PACKAGE_VARIABLES, found.variables, variable_names);
    }

    fn go_function(&mut self, node: Node<'t>) {
        let name = self.name_of(node);
        let card = Card {
            is_exported: is_exported(name),
            is_start: STARTING_FUNCTIONS.contains(&name),
            ..Card::default()
        };

        self.add_function(node, Owner::default(), card);
    }

    fn go_method(&mut self, node: Node<'t>) {
        let Some(receiver) = field(node, RECEIVER).and_then(|list| list.named_child(0)) else {
            return;
        };
        let type_names = descendants(receiver, &|child| child.kind() == "type_identifier");
        let owner = Owner {
            type_name: type_names.first().map(|name| self.text_of(*name).to_owned()),
            receiver: field(receiver, NAME).map(|name| self.text_of(name).to_owned()),
            module: None,
        };
        let card = Card {
            is_exported: is_exported(self.name_of(node)),
            params: vec![receiver.byte_range()],
            ..Card::default()
        };

        self.add_function(node, owner, card);
    }

    fn go_types(&mut self, declaration: Node<'t>) {
        let is_type = |node: &Node| matches!(node.kind(), "type_spec" | "type_alias");
        let types: Vec<Node> = named_children(declaration).into_iter().filter(is_type).collect();

        for node in &types {
            let Some(value) = field(*node, TYPE) else { continue };
            let (word, body) = self.go_type_body(value);

            self.add_data(DataDeclaration {
                node: *node,
                statement: if types.len() == 1 { declaration } else { *node },
                word,
                body: vec![body],
                is_exported: is_exported(self.name_of(*node)),
            });
        }
    }

    fn go_type_body(&self, value: Node) -> (&'static str, Span) {
        match value.kind() {
            "struct_type" => {
                let fields = value.named_child(0);

                ("struct", fields.map_or(value.byte_range(), |list| self.without_braces(list)))
            }
            "interface_type" => {
                let open = self.text_of(value).find('{').map_or(0, |at| at + 1);

                ("interface", value.start_byte() + open..value.end_byte() - 1)
            }
            _ => ("type", value.byte_range()),
        }
    }
}

fn is_exported(name: &str) -> bool {
    name.starts_with(char::is_uppercase)
}

fn declared_names<'t>(declarations: &[Node<'t>], spec: &str) -> Vec<Node<'t>> {
    let specs =
        declarations.iter().flat_map(|node| descendants(*node, &|child| child.kind() == spec));
    let is_name = |(child, field): &(Node, Option<&str>)| *field == Some(NAME) && child.is_named();

    specs.flat_map(children).filter(is_name).map(|(child, _)| child).collect()
}
