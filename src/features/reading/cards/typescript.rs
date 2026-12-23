use tree_sitter::Node;

use super::{Collector, DataDeclaration, ON_LOAD, Owner};
use crate::features::reading::rules::FUNCTION_VALUES;
use crate::features::reading::syntax::{
    BODY, DECLARATION, NAME, TYPE, VALUE, descendants, field, has_child, is_comment,
    named_child_of_kind, named_children, row,
};
use crate::features::reading::targets::{Source, TargetKind};
use crate::shared::graph::Card;
use crate::shared::lines::Span;

const ACCESS_WORDS: &[&str] = &["get", "set"];
const CONSTRUCTOR: &str = "constructor";
const ENUM: &str = "enum_declaration";
const EXPORT: &str = "export_statement";
const GLOBAL: &str = "global";
const MEMBER_LISTS: &[&str] = &["object_type", "interface_body", "enum_body"];
const METHOD_DEFINITION: &str = "method_definition";
const VARIABLE: &str = "variable_declarator";

#[derive(Default)]
struct TopLevel<'t> {
    on_load: Vec<Node<'t>>,
    names: Vec<Node<'t>>,
    exported_names: Vec<&'t str>,
    overloads: Vec<(&'t str, usize)>,
}

struct Declaration<'t> {
    node: Node<'t>,
    statement: Node<'t>,
    is_exported: bool,
}

struct FunctionDeclaration<'a, 't> {
    holder: Node<'t>,
    function: Node<'t>,
    statement: Node<'t>,
    class: Option<&'a str>,
    is_exported: bool,
}

struct ClassBody<'t> {
    fields: Vec<Span>,
    constructor: Option<Node<'t>>,
}

impl<'t> Collector<'t> {
    pub(super) fn collect_typescript(&mut self, root: Node<'t>) {
        let mut found = TopLevel::default();

        for statement in named_children(root) {
            self.ts_statement(statement, &mut found);
        }

        let TopLevel { on_load, names, exported_names, overloads } = found;

        for target in self.targets.iter_mut().filter(|target| target.owner.is_none()) {
            let same_name = overloads.iter().filter(|(name, _)| *name == target.name);
            target.lines.extend(same_name.map(|(_, line)| line));
            self.cards[target.card].is_exported |= exported_names.contains(&target.name.as_str());
        }

        self.add_starting_code(ON_LOAD, on_load, names);
    }

    fn ts_statement(&mut self, statement: Node<'t>, found: &mut TopLevel<'t>) {
        let is_export = statement.kind() == EXPORT;
        let exported =
            field(statement, DECLARATION).or_else(|| field(statement, VALUE)).filter(|_| is_export);

        if is_export && exported.is_none_or(|value| value.kind() == "identifier") {
            self.ts_export_list(statement, exported, found);

            return;
        }

        let node = exported.unwrap_or(statement);
        self.ts_declaration(Declaration { node, statement, is_exported: is_export }, found);
    }

    fn ts_export_list(
        &mut self,
        statement: Node<'t>,
        value: Option<Node<'t>>,
        found: &mut TopLevel<'t>,
    ) {
        self.hidden_lines += 1;

        if field(statement, "source").is_some() {
            return;
        }

        let listed = descendants(statement, &|node| node.kind() == "export_specifier");
        let names = listed.into_iter().filter_map(|specifier| field(specifier, NAME));
        found.exported_names.extend(value.into_iter().chain(names).map(|name| self.text_of(name)));
    }

    fn ts_declaration(&mut self, declaration: Declaration<'t>, found: &mut TopLevel<'t>) {
        let Declaration { node, statement, is_exported } = declaration;

        match node.kind() {
            "hash_bang_line" | "empty_statement" => {}
            _ if is_comment(node) => {}
            "import_statement" => self.hidden_lines += 1,
            "function_signature" => {
                self.hidden_lines += 1;
                found
                    .overloads
                    .extend(field(node, NAME).map(|name| (self.text_of(name), row(node))));
            }
            "interface_declaration" => self.ts_interface(declaration),
            "type_alias_declaration" => {
                let members = self.ts_members(field(node, VALUE));
                self.ts_data(declaration, "type", members);
            }
            ENUM if !calls_something(node) => {
                let members = self.ts_members(field(node, BODY));
                self.ts_data(declaration, "enum", members);
            }
            "ambient_declaration" => self.ts_ambient(declaration),
            "class_declaration" | "abstract_class_declaration" | "class" => {
                self.ts_class(declaration)
            }
            "lexical_declaration" | "variable_declaration" => self.ts_variables(declaration, found),
            kind if is_function(kind) || (is_exported && FUNCTION_VALUES.contains(&kind)) => {
                self.ts_function(FunctionDeclaration {
                    holder: node,
                    function: node,
                    statement,
                    class: None,
                    is_exported,
                });
            }
            kind => {
                found.names.extend(field(node, NAME).filter(|_| kind == ENUM));
                found.on_load.push(statement);
            }
        }
    }

    fn ts_data(
        &mut self,
        declaration: Declaration<'t>,
        word: &'static str,
        body: Vec<Span>,
    ) -> usize {
        let Declaration { node, statement, is_exported } = declaration;

        self.add_data(DataDeclaration { node, statement, word, body, is_exported })
    }

    fn ts_interface(&mut self, declaration: Declaration<'t>) {
        let parents = named_children(declaration.node)
            .into_iter()
            .filter(|child| child.kind() == "extends_type_clause")
            .map(|clause| clause.byte_range())
            .collect();
        let members = self.ts_members(field(declaration.node, BODY));
        let id = self.ts_data(declaration, "interface", members);
        self.cards[id].params = parents;
    }

    fn ts_ambient(&mut self, declaration: Declaration<'t>) {
        let node = declaration.node;
        let declared =
            named_children(node).into_iter().find(|child| !is_comment(*child)).unwrap_or(node);
        let variables =
            variables_in(declared).into_iter().filter_map(|variable| field(variable, NAME));
        let names: Vec<Node> = field(declared, NAME).into_iter().chain(variables).collect();
        let labels: Vec<&str> = names.iter().map(|name| self.text_of(*name)).collect();
        let is_signature = declared.kind() == "function_signature";
        let kind = if is_signature { TargetKind::Function } else { TargetKind::Type };
        let body = vec![declaration.statement.byte_range()];
        let id = self.ts_data(declaration, "declare", body);
        self.cards[id].name = if labels.is_empty() { GLOBAL.into() } else { labels.join(", ") };

        for name in names {
            self.add_target(name, kind, None, id);
        }
    }

    fn ts_variables(&mut self, declaration: Declaration<'t>, found: &mut TopLevel<'t>) {
        let Declaration { node, statement, is_exported } = declaration;
        let variables = variables_in(node);
        let functions: Vec<_> =
            variables.iter().filter_map(|variable| function_value(*variable)).collect();

        if functions.len() < variables.len() {
            let patterns = variables.iter().filter_map(|variable| field(*variable, NAME));
            found
                .names
                .extend(patterns.flat_map(|pattern| descendants(pattern, &is_declared_name)));
            found.on_load.push(statement);

            return;
        }

        for (holder, function) in variables.into_iter().zip(functions) {
            self.ts_function(FunctionDeclaration {
                holder,
                function,
                statement,
                class: None,
                is_exported,
            });
        }
    }

    fn ts_function(&mut self, declaration: FunctionDeclaration<'_, 't>) {
        let FunctionDeclaration { holder, function, statement, class, is_exported } = declaration;
        let access = ACCESS_WORDS.iter().find(|word| has_child(holder, word));
        let access_prefix = access.map_or(String::new(), |word| format!("{word} "));
        let class_prefix = class.map_or(String::new(), |class| format!("{class}."));
        let name = format!("{}{}", self.name_of(holder), self.type_parameters(function));
        let card = Card {
            name: format!("{access_prefix}{class_prefix}{name}"),
            is_exported,
            is_async: has_child(function, "async"),
            params: self.params(function),
            returns: self.returns(function),
            line: row(statement),
            body: self.body_with_comments(statement, self.body_of(function)),
            ..Card::default()
        };
        let kind = if access.is_some() { TargetKind::Getter } else { TargetKind::Function };
        let id = self.add_card(card, function, field(holder, NAME), kind, Owner::of_type(class));

        if let Some(annotation) = field(holder, TYPE).filter(|_| holder != function) {
            let owner = class.map(str::to_owned);
            self.sources.push(Source { owner, ..Source::statement(id, annotation) });
        }
    }

    fn ts_class(&mut self, declaration: Declaration<'t>) {
        let Declaration { node, statement, is_exported } = declaration;
        let name = field(node, NAME);
        let class = self.name_of(node);
        let parents = named_child_of_kind(node, "class_heritage").map(named_children);
        let card = Card {
            name: format!("new {}", self.full_name(node)),
            is_exported,
            params: parents.into_iter().flatten().map(|parent| parent.byte_range()).collect(),
            returns: name.map(|name| name.byte_range()),
            line: row(statement),
            ..Card::default()
        };
        let class_target = self.targets.len();
        let id = self.add_card(card, node, name, TargetKind::Type, Owner::of_type(Some(class)));

        if let Some(target) = self.targets.get_mut(class_target) {
            target.owner = None;
        }

        let ClassBody { fields, constructor } = self.ts_class_body(node, class);
        self.cards[id].body = self.body_with_comments(statement, fields);

        if let Some(constructor) = constructor {
            self.ts_constructor(constructor, id, class);

            if name.is_some() {
                self.targets[class_target].lines.push(row(constructor));
            }
        }
    }

    fn ts_class_body(&mut self, node: Node<'t>, class: &str) -> ClassBody<'t> {
        let mut body = ClassBody { fields: vec![], constructor: None };

        for member in field(node, BODY).map(named_children).unwrap_or_default() {
            match member.kind() {
                METHOD_DEFINITION if self.name_of(member) == CONSTRUCTOR => {
                    body.constructor = Some(member);
                }
                METHOD_DEFINITION => self.ts_method(member, member, class),
                "public_field_definition" => match function_value(member) {
                    Some(function) => self.ts_method(member, function, class),
                    None => body.fields.push(self.with_comments(member)),
                },
                "class_static_block" => body.fields.push(self.with_comments(member)),
                _ => {}
            }
        }

        body
    }

    fn ts_method(&mut self, member: Node<'t>, function: Node<'t>, class: &str) {
        self.ts_function(FunctionDeclaration {
            holder: member,
            function,
            statement: member,
            class: Some(class),
            is_exported: false,
        });
    }

    fn ts_constructor(&mut self, constructor: Node<'t>, card: usize, class: &str) {
        let params = self.params(constructor);
        let body = self.body_of(constructor);
        self.cards[card].params.extend(params);
        self.cards[card].body.extend(body);
        self.sources.push(Source {
            is_declaration: true,
            name: field(constructor, NAME),
            owner: Some(class.to_owned()),
            ..Source::statement(card, constructor)
        });
    }

    fn ts_members(&self, body: Option<Node>) -> Vec<Span> {
        let Some(body) = body else { return vec![] };
        let is_on_one_line = row(body) == body.end_position().row;

        if is_on_one_line && MEMBER_LISTS.contains(&body.kind()) {
            return named_children(body).iter().map(|member| member.byte_range()).collect();
        }

        vec![self.without_braces(body)]
    }
}

fn is_function(kind: &str) -> bool {
    matches!(kind, "function_declaration" | "generator_function_declaration")
}

fn is_declared_name(node: Node) -> bool {
    matches!(node.kind(), "identifier" | "shorthand_property_identifier_pattern")
}

fn calls_something(node: Node) -> bool {
    !descendants(node, &|child| child.kind() == "call_expression").is_empty()
}

fn variables_in(declaration: Node<'_>) -> Vec<Node<'_>> {
    named_children(declaration).into_iter().filter(|child| child.kind() == VARIABLE).collect()
}

fn function_value(holder: Node<'_>) -> Option<Node<'_>> {
    field(holder, VALUE).filter(|value| FUNCTION_VALUES.contains(&value.kind()))
}
