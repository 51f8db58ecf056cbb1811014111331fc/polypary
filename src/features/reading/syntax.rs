use tree_sitter::Node;

pub const VALUE: &str = "value";
pub const ARGUMENTS: &str = "arguments";
pub const BLOCK: &str = "block";
pub const BODY: &str = "body";
pub const CONDITION: &str = "condition";
pub const DECLARATION: &str = "declaration";
pub const FUNCTION: &str = "function";
pub const LEFT: &str = "left";
pub const METHOD: &str = "method";
pub const NAME: &str = "name";
pub const RECEIVER: &str = "receiver";
pub const RIGHT: &str = "right";
pub const TYPE: &str = "type";
pub const TYPE_PARAMETERS: &str = "type_parameters";

const COMMENT: &str = "comment";

pub type Child<'t> = (Node<'t>, Option<&'static str>);

pub fn field<'t>(node: Node<'t>, name: &str) -> Option<Node<'t>> {
    node.child_by_field_name(name)
}

pub fn children(node: Node<'_>) -> Vec<Child<'_>> {
    let mut cursor = node.walk();
    let mut found = Vec::with_capacity(node.child_count());
    let mut has_more = cursor.goto_first_child();

    while has_more {
        found.push((cursor.node(), cursor.field_name()));
        has_more = cursor.goto_next_sibling();
    }

    found
}

pub fn named_children(node: Node<'_>) -> Vec<Node<'_>> {
    children(node).into_iter().map(|(child, _)| child).filter(Node::is_named).collect()
}

pub fn named_child_of_kind<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    named_children(node).into_iter().find(|child| child.kind() == kind)
}

pub fn descendants<'t>(node: Node<'t>, passes: &impl Fn(Node<'t>) -> bool) -> Vec<Node<'t>> {
    let mut found = if passes(node) { vec![node] } else { vec![] };

    for (child, _) in children(node) {
        found.extend(descendants(child, passes));
    }

    found
}

pub fn has_child(node: Node, kind: &str) -> bool {
    children(node).iter().any(|(child, _)| child.kind() == kind)
}

pub fn row(node: Node) -> usize {
    node.start_position().row
}

pub fn is_comment(node: Node) -> bool {
    node.kind().contains(COMMENT)
}
