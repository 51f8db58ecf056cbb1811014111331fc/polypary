use tree_sitter::Node;

use super::calls::Call;
use super::walker::{Guess, Walker};
use crate::features::reading::syntax::{METHOD, field};
use crate::features::reading::targets::TargetKind;
use crate::shared::graph::LinkKind;
use crate::shared::language::Language;

const IDENTIFIER: &str = "identifier";
const FIELD_NAME: &str = "field_identifier";
const SYMBOL_PREFIX: char = ':';

impl<'t> Walker<'_, 't> {
    pub fn name(&mut self, node: Node<'t>, kind: LinkKind) {
        let text = self.text_of(node);
        let is_local = self.locals.contains(text);
        let options = self.targets_named(text, |_| true);

        if self.is_bare_ruby_method(node, &options) {
            if !is_local && self.runs_code() {
                self.call(Call { name: node, receiver: None, whole: node }, kind);
            }

            return;
        }

        let hides_the_target = is_local && matches!(self.language, Language::Ruby | Language::Bash);

        if node.kind() == FIELD_NAME || hides_the_target {
            return;
        }

        if let Some(plain) = self.owned_by(&options, None) {
            let is_function = self.target(plain).kind == TargetKind::Function;
            let kind = if is_function { LinkKind::Callback } else { LinkKind::Data };
            self.refer(node, kind, options, Guess::uncertain((!is_local).then_some(plain)));
        } else if options.is_empty() && !is_local && node.kind() == IDENTIFIER {
            self.refer_elsewhere(node, LinkKind::Callback);
        }
    }

    fn is_bare_ruby_method(&self, node: Node, options: &[usize]) -> bool {
        let names_a_method =
            || options.iter().any(|&at| self.target(at).kind == TargetKind::Function);

        self.language == Language::Ruby && node.kind() == IDENTIFIER && names_a_method()
    }

    pub fn member(&mut self, node: Node<'t>, kind: LinkKind) {
        let (Some(object), Some(property)) = (field(node, "object"), field(node, "property"))
        else {
            return;
        };

        self.visit(object, None, kind);

        if !self.runs_code() {
            return;
        }

        let options = self.targets_named(self.text_of(property), |target| target.owner.is_some());
        let runs_a_getter = options.iter().any(|&at| self.target(at).kind == TargetKind::Getter);
        let object = self.text_of(object);
        let owner =
            if self.rules.is_self(object) { self.source.owner.as_deref() } else { Some(object) };
        let guess = self.owned_by(&options, owner);
        let kind = if runs_a_getter { kind } else { LinkKind::Callback };
        self.refer(property, kind, options, Guess::uncertain(guess));
    }

    pub fn symbol(&mut self, node: Node<'t>, parent: Option<Node<'t>>) {
        let hands_over_a_method = parent.is_some_and(|parent| {
            parent.kind() == "block_argument" || self.is_method_lookup(parent)
        });

        if !hands_over_a_method {
            return;
        }

        let name = self.text_of(node).trim_start_matches(SYMBOL_PREFIX);
        let options = self.targets_named(name, |target| target.kind == TargetKind::Function);
        let guess = self
            .owned_by(&options, self.source.owner.as_deref())
            .or_else(|| options.first().copied());
        self.refer(node, LinkKind::Callback, options, Guess::uncertain(guess));
    }

    fn is_method_lookup(&self, arguments: Node) -> bool {
        let method = arguments.parent().and_then(|call| field(call, METHOD));

        arguments.kind() == "argument_list"
            && method.is_some_and(|method| self.text_of(method) == "method")
    }
}
