use tree_sitter::Node;

use super::syntax::{children, descendants, is_comment};
use crate::shared::graph::TokenClass;
use crate::shared::lines::Span;

pub type Token = (Span, TokenClass);

pub fn highlight(node: Node, tokens: &mut Vec<Token>) {
    let class = whole_class(node);

    if class.is_none() && node.child_count() > 0 {
        for (child, _) in children(node) {
            highlight(child, tokens);
        }

        return;
    }

    if let Some(class) = class.or_else(|| leaf_class(node)) {
        tokens.push((node.byte_range(), class));
    }
}

fn whole_class(node: Node) -> Option<TokenClass> {
    if is_comment(node) {
        return Some(TokenClass::Comment);
    }

    if is_keyword_value(node.kind()) {
        return Some(TokenClass::Keyword);
    }

    let is_plain_string = is_string(node.kind()) && descendants(node, &is_embedded_code).is_empty();

    is_plain_string.then_some(TokenClass::Text)
}

fn leaf_class(node: Node) -> Option<TokenClass> {
    let kind = node.kind();

    if matches!(kind, "\"" | "`") || kind.contains("heredoc") {
        return Some(TokenClass::Text);
    }

    if is_number(kind) {
        return Some(TokenClass::Number);
    }

    let is_word = kind.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'_');

    (!node.is_named() && is_word).then_some(TokenClass::Keyword)
}

fn is_keyword_value(kind: &str) -> bool {
    matches!(
        kind,
        "predefined_type"
            | "this"
            | "super"
            | "self"
            | "true"
            | "false"
            | "null"
            | "undefined"
            | "nil"
    )
}

fn is_string(kind: &str) -> bool {
    kind.contains("string")
        || matches!(kind, "heredoc_body" | "char_literal" | "rune_literal" | "regex")
}

fn is_number(kind: &str) -> bool {
    kind == "number" || ["integer", "float", "int_literal"].iter().any(|part| kind.contains(part))
}

fn is_embedded_code(node: Node) -> bool {
    matches!(
        node.kind(),
        "interpolation"
            | "simple_expansion"
            | "expansion"
            | "command_substitution"
            | "template_substitution"
    )
}
