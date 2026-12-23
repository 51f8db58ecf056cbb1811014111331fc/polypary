use tree_sitter::Node;

use super::{Collector, DataDeclaration, Owner};
use crate::features::reading::syntax::{
    BODY, NAME, TYPE, children, field, has_child, is_comment, named_children,
};
use crate::shared::graph::Card;
use crate::shared::lines::Span;

const FUNCTION_ITEM: &str = "function_item";
const MAIN: &str = "main";
const PATH_JOINER: &str = "::";

impl<'t> Collector<'t> {
    pub(super) fn collect_rust(&mut self, root: Node<'t>) {
        let mut constants = vec![];
        self.rust_items(named_children(root), &Owner::default(), &mut constants);
        let names = constants.iter().filter_map(|constant| field(*constant, NAME)).collect();

        self.add_constants(constants, names);
    }

    fn rust_items(&mut self, items: Vec<Node<'t>>, owner: &Owner, constants: &mut Vec<Node<'t>>) {
        for item in items {
            self.rust_item(item, owner, constants);
        }
    }

    fn rust_item(&mut self, item: Node<'t>, owner: &Owner, constants: &mut Vec<Node<'t>>) {
        let body = self.body_of(item).into_iter().collect();

        match item.kind() {
            FUNCTION_ITEM => self.rust_function(item, owner),
            "struct_item" => self.rust_data(item, "struct", body),
            "enum_item" => self.rust_data(item, "enum", body),
            "union_item" => self.rust_data(item, "union", body),
            "type_item" => {
                let value = field(item, TYPE).into_iter().map(|value| value.byte_range());
                self.rust_data(item, "type", value.collect());
            }
            "trait_item" => {
                self.rust_data(item, "trait", body);
                self.rust_trait_defaults(item, constants);
            }
            "macro_definition" => self.rust_data(item, "macro", vec![item.byte_range()]),
            "impl_item" => self.rust_impl(item, constants),
            "mod_item" if field(item, BODY).is_some() => self.rust_module(item, constants),
            "const_item" | "static_item" => constants.push(item),
            "attribute_item" | "function_signature_item" | "associated_type" => {}
            _ if is_comment(item) => {}
            _ => self.hidden_lines += 1,
        }
    }

    fn rust_function(&mut self, item: Node<'t>, owner: &Owner) {
        let is_async = children(item).iter().any(|(child, _)| {
            child.kind() == "function_modifiers" && self.text_of(*child).contains("async")
        });
        let card = Card {
            is_exported: is_public(item),
            is_async,
            is_start: self.name_of(item) == MAIN && owner.label().is_none(),
            ..Card::default()
        };

        self.add_function(item, owner.clone(), card);
    }

    fn rust_data(&mut self, node: Node<'t>, word: &'static str, body: Vec<Span>) {
        let is_exported = is_public(node);

        self.add_data(DataDeclaration { node, statement: node, word, body, is_exported });
    }

    fn rust_impl(&mut self, item: Node<'t>, constants: &mut Vec<Node<'t>>) {
        let Some(implemented) = field(item, TYPE) else { return };
        let path = self.text_of(field(implemented, TYPE).unwrap_or(implemented));
        let owner = Owner::of_type(path.rsplit(PATH_JOINER).next());

        self.rust_items(members(item), &owner, constants);
    }

    fn rust_trait_defaults(&mut self, item: Node<'t>, constants: &mut Vec<Node<'t>>) {
        let owner = Owner::of_type(Some(self.name_of(item)));
        let defaults = members(item).into_iter().filter(|member| member.kind() == FUNCTION_ITEM);

        self.rust_items(defaults.collect(), &owner, constants);
    }

    fn rust_module(&mut self, item: Node<'t>, constants: &mut Vec<Node<'t>>) {
        let owner = Owner { module: Some(self.name_of(item).to_owned()), ..Owner::default() };

        self.rust_items(members(item), &owner, constants);
    }
}

fn members(item: Node<'_>) -> Vec<Node<'_>> {
    field(item, BODY).map(named_children).unwrap_or_default()
}

fn is_public(item: Node) -> bool {
    has_child(item, "visibility_modifier")
}
