use std::collections::HashSet;

use crate::shared::graph::{Card, Link, LinkKind};

pub struct Order {
    pub order: Vec<usize>,
    pub parents: Vec<Option<usize>>,
    pub entries: HashSet<usize>,
}

pub fn run_order(cards: &[Card], links: &[Link]) -> Order {
    let is_call = |link: &&Link| {
        link.kind != LinkKind::Data && !cards[link.from].is_data() && !cards[link.to].is_data()
    };

    walk_all(cards, links.iter().filter(is_call), |card| !card.is_data())
}

pub fn data_order(cards: &[Card], links: &[Link]) -> Order {
    let is_use = |link: &&Link| {
        link.kind == LinkKind::Data && cards[link.from].is_data() && cards[link.to].is_data()
    };

    walk_all(cards, links.iter().filter(is_use), Card::is_data)
}

fn walk_all<'a>(
    cards: &[Card],
    links: impl Iterator<Item = &'a Link>,
    belongs: impl Fn(&Card) -> bool,
) -> Order {
    let mut next = vec![vec![]; cards.len()];
    let mut reached = HashSet::new();

    for link in links {
        next[link.from].push(link.to);

        if link.from != link.to {
            reached.insert(link.to);
        }
    }

    let members: Vec<usize> = (0..cards.len()).filter(|&card| belongs(&cards[card])).collect();
    let mut entries: Vec<usize> =
        members.iter().copied().filter(|card| !reached.contains(card)).collect();
    entries.sort_by_key(|&card| start_rank(&cards[card]));

    let mut walk = Walk {
        next,
        seen: vec![false; cards.len()],
        order: vec![],
        parents: vec![None; cards.len()],
    };

    for &card in entries.iter().chain(&members) {
        walk.visit(card, None);
    }

    Order { order: walk.order, parents: walk.parents, entries: entries.into_iter().collect() }
}

fn start_rank(card: &Card) -> (bool, bool) {
    (!card.is_start, !card.is_start && !card.is_exported)
}

struct Walk {
    next: Vec<Vec<usize>>,
    seen: Vec<bool>,
    order: Vec<usize>,
    parents: Vec<Option<usize>>,
}

impl Walk {
    fn visit(&mut self, card: usize, parent: Option<usize>) {
        if std::mem::replace(&mut self.seen[card], true) {
            return;
        }

        self.order.push(card);
        self.parents[card] = parent;

        for next in std::mem::take(&mut self.next[card]) {
            self.visit(next, Some(card));
        }
    }
}
