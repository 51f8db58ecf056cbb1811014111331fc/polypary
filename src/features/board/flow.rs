use super::model::{Board, Wire};
use crate::shared::graph::LinkKind;

pub struct Flow {
    pub cards: Vec<bool>,
    pub wires: Vec<bool>,
}

impl Board {
    pub fn flow_to(&self, card: usize) -> Flow {
        let mut flow =
            Flow { cards: vec![false; self.cards.len()], wires: vec![false; self.wires.len()] };
        let mut to_visit = vec![card];
        flow.cards[card] = true;

        while let Some(reached) = to_visit.pop() {
            for (id, wire) in self.wires.iter().enumerate() {
                if wire.to != reached || !self.leads_to(wire, card) {
                    continue;
                }

                flow.wires[id] = true;

                if !std::mem::replace(&mut flow.cards[wire.from], true) {
                    to_visit.push(wire.from);
                }
            }
        }

        flow
    }

    fn leads_to(&self, wire: &Wire, card: usize) -> bool {
        let only_reads = wire.kind == LinkKind::Data && self.cards[wire.to].run_number.is_some();
        let comes_after = wire.from == card && wire.to != card;

        !only_reads && !comes_after
    }
}
