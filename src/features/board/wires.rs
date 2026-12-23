use std::collections::HashSet;

use super::model::Wire;
use crate::shared::graph::{Card, LinkKind};

impl Wire {
    pub fn unrouted(from: usize, to: usize, kind: LinkKind, start_y: f32) -> Self {
        Self { from, to, kind, start_y, is_in_tree: false, path: vec![] }
    }
}

pub fn without_repeats(mut wires: Vec<Wire>) -> Vec<Wire> {
    let mut seen = HashSet::new();
    wires.retain(|wire| seen.insert((wire.from, wire.to, wire.kind)));

    wires
}

pub fn mark_tree(wires: &mut [Wire], cards: &[Card], parents: &[Option<usize>]) {
    let mut has_wire = vec![false; cards.len()];

    for wire in wires {
        let is_from_parent = parents[wire.to] == Some(wire.from);
        let fits_the_card = cards[wire.to].is_data() == (wire.kind == LinkKind::Data);
        wire.is_in_tree = !has_wire[wire.to] && is_from_parent && fits_the_card;
        has_wire[wire.to] |= wire.is_in_tree;
    }
}
