use tree_sitter::Node;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TargetKind {
    Function,
    Getter,
    Type,
    Value,
}

pub struct Target {
    pub name: String,
    pub kind: TargetKind,
    pub owner: Option<String>,
    pub card: usize,
    pub lines: Vec<usize>,
}

pub struct Source<'t> {
    pub card: usize,
    pub root: Node<'t>,
    pub is_declaration: bool,
    pub name: Option<Node<'t>>,
    pub owner: Option<String>,
    pub receiver: Option<String>,
}

impl<'t> Source<'t> {
    pub fn statement(card: usize, root: Node<'t>) -> Self {
        Self { card, root, is_declaration: false, name: None, owner: None, receiver: None }
    }
}
