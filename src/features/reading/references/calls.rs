use tree_sitter::Node;

use super::walker::{Guess, Walker};
use crate::features::reading::syntax::{descendants, named_child_of_kind, named_children};
use crate::features::reading::targets::TargetKind;
use crate::shared::graph::LinkKind;
use crate::shared::language::Language;

const CLASSES: &[&str] = &["class_declaration", "abstract_class_declaration", "class"];
const RUBY_CLASS_METHOD_SUFFIX: &str = ".self";
const RUBY_CONSTRUCTOR: &str = "initialize";
const PATH_JOINER: &str = "::";

pub struct Call<'t> {
    pub name: Node<'t>,
    pub receiver: Option<Node<'t>>,
    pub whole: Node<'t>,
}

impl<'t> Walker<'_, 't> {
    pub fn call(&mut self, call: Call<'t>, kind: LinkKind) {
        match (self.language, self.text_of(call.name)) {
            (Language::Ruby, "new") => self.ruby_constructor(call, kind),
            (Language::Bash, "trap") => self.bash_trap(call),
            (Language::TypeScript, "super") => self.parent_constructor(call, kind),
            _ => self.function_call(call, kind),
        }
    }

    fn refer_for_sure(&mut self, name: Node, kind: LinkKind, target: Option<usize>) {
        self.refer(name, kind, target.into_iter().collect(), Guess::certain(target));
    }

    fn ruby_constructor(&mut self, call: Call<'t>, kind: LinkKind) {
        let named_class =
            call.receiver.map(|node| self.text_of(node)).filter(|text| !self.rules.is_self(text));
        let own_class = self
            .source
            .owner
            .as_deref()
            .map(|owner| owner.trim_end_matches(RUBY_CLASS_METHOD_SUFFIX));
        let constructors = self.targets_named(RUBY_CONSTRUCTOR, |_| true);
        let target = self.owned_by(&constructors, named_class.or(own_class));

        self.refer_for_sure(call.name, kind, target);
    }

    fn bash_trap(&mut self, call: Call<'t>) {
        let Some(action) = named_children(call.whole).get(1).copied() else { return };
        let script = self.text_of(action);
        let target = self.scope.collected.targets.iter().position(|target| {
            target.kind == TargetKind::Function && has_word(script, &target.name)
        });

        self.refer_for_sure(action, LinkKind::Callback, target);
    }

    fn parent_constructor(&mut self, call: Call<'t>, kind: LinkKind) {
        let heritage = named_child_of_kind(self.class_around(), "class_heritage");
        let names = heritage.map(|node| descendants(node, &|child| child.kind() == "identifier"));
        let parent = names.and_then(|names| names.first().copied());
        let target = parent.and_then(|name| {
            let types =
                self.targets_named(self.text_of(name), |target| target.kind == TargetKind::Type);

            self.owned_by(&types, None)
        });

        self.refer_for_sure(call.name, kind, target);
    }

    fn class_around(&self) -> Node<'t> {
        let above = std::iter::successors(Some(self.source.root), |node| node.parent());
        let mut top = self.source.root;

        for node in above {
            top = node;

            if CLASSES.contains(&node.kind()) {
                break;
            }
        }

        top
    }

    fn function_call(&mut self, call: Call<'t>, kind: LinkKind) {
        let options = self.callable_targets(&call);

        if options.is_empty() {
            return self.refer_elsewhere(call.name, kind);
        }

        let guess = match call.receiver {
            Some(receiver) => self.guess_method(&options, call.name, receiver),
            None => self.guess_function(&options, call.name),
        };

        self.refer(call.name, kind, options, guess);
    }

    fn callable_targets(&self, call: &Call) -> Vec<usize> {
        let constructs = call.whole.kind() == "new_expression";

        self.targets_named(self.text_of(call.name), |target| {
            let is_class = target.kind == TargetKind::Type
                && !self.scope.collected.cards[target.card].is_data();

            target.kind == TargetKind::Function || (constructs && is_class)
        })
    }

    fn guess_function(&self, options: &[usize], name: Node) -> Guess {
        let is_local_function =
            self.language == Language::TypeScript && self.locals.contains(self.text_of(name));

        if is_local_function {
            return Guess::default();
        }

        let own_method = self.owned_by(options, self.source.owner.as_deref());

        if self.language == Language::Ruby && own_method.is_some() {
            return Guess::certain(own_method);
        }

        Guess::uncertain(self.owned_by(options, None))
    }

    fn guess_method(&self, options: &[usize], name: Node, receiver: Node) -> Guess {
        let text = self.text_of(receiver);
        let between = receiver.end_byte()..name.start_byte();
        let is_self = self.rules.is_self(text) || self.source.receiver.as_deref() == Some(text);
        let is_type =
            is_type_path(text) || self.scope.collected.text.get(between) == Some(PATH_JOINER);
        let is_ruby = self.language == Language::Ruby;
        let methods: Vec<usize> =
            options.iter().copied().filter(|&at| self.target(at).owner.is_some()).collect();
        let type_name = last_path_part(text);
        let owner = if is_self { self.source.owner.as_deref() } else { Some(type_name) };
        let class_method = (is_ruby && !is_self)
            .then(|| format!("{type_name}{RUBY_CLASS_METHOD_SUFFIX}"))
            .and_then(|class| self.owned_by(&methods, Some(&class)));

        if let Some(target) = class_method.or_else(|| self.owned_by(&methods, owner)) {
            return Guess { target: Some(target), is_certain: is_ruby };
        }

        let only_method = match methods[..] {
            [only] if !is_self && !is_type => Some(only),
            _ => None,
        };

        Guess::uncertain(only_method)
    }
}

fn last_path_part(path: &str) -> &str {
    let without_generics = path.split_once('<').map_or(path, |(before, _)| before);

    without_generics.rsplit_once(PATH_JOINER).map_or(without_generics, |(_, last)| last)
}

fn is_type_path(text: &str) -> bool {
    let is_path_letter = |letter: char| letter.is_alphanumeric() || matches!(letter, '_' | ':');

    text.starts_with(char::is_uppercase) && text.chars().all(is_path_letter)
}

fn has_word(text: &str, word: &str) -> bool {
    let is_word_letter = |letter: char| letter.is_alphanumeric() || letter == '_';

    text.match_indices(word).any(|(at, _)| {
        let (before, after) = (&text[..at], &text[at + word.len()..]);

        !before.ends_with(is_word_letter) && !after.starts_with(is_word_letter)
    })
}
