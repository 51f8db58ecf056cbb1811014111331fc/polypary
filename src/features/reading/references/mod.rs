mod calls;
mod locals;
mod names;
mod walker;

use std::collections::{HashMap, HashSet};

use super::cards::Collector;
use crate::shared::graph::LinkKind;
use crate::shared::lines::Span;
use walker::{Scope, Walker};

pub struct Reference {
    pub from: usize,
    pub at: Span,
    pub kind: LinkKind,
    pub options: Vec<usize>,
    pub guess: Option<usize>,
    pub is_certain: bool,
}

pub fn find_references(collected: &Collector) -> Vec<Reference> {
    let mut targets_by_name: HashMap<&str, Vec<usize>> = HashMap::new();

    for (at, target) in collected.targets.iter().enumerate() {
        targets_by_name.entry(&target.name).or_default().push(at);
    }

    let scope = Scope {
        collected,
        targets_by_name,
        source_roots: collected
            .sources
            .iter()
            .map(|source| source.root.id())
            .collect::<HashSet<_>>(),
    };

    collected.sources.iter().flat_map(|source| Walker::new(&scope, source).walk()).collect()
}
