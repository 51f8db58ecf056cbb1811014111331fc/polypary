use super::analysis::Analysis;
use super::references::Reference;
use crate::shared::graph::{Link, LinkKind};
use crate::shared::place::{Answer, Place};

impl Analysis {
    pub fn questions(&self) -> Vec<usize> {
        let uncertain = self.references.iter().filter(|reference| !reference.is_certain);

        uncertain.map(|reference| reference.at.start).collect()
    }

    pub fn links_by_name(&self) -> Vec<Link> {
        self.links(&[])
    }

    pub fn links(&self, answers: &[Answer]) -> Vec<Link> {
        let mut answers = answers.iter();
        let mut links = vec![];

        for reference in &self.references {
            let answer = if reference.is_certain { None } else { answers.next() };
            let card = match answer.and_then(Option::as_ref) {
                Some(places) => self.card_at(reference, places),
                None => reference.guess.map(|target| self.targets[target].card),
            };

            links.extend(card.and_then(|to| self.link(reference, to)));
        }

        links
    }

    fn card_at(&self, reference: &Reference, places: &[Place]) -> Option<usize> {
        let is_here = |line: &usize| {
            places.iter().any(|place| place.other_file.is_none() && place.line == *line)
        };
        let mut options = reference.options.iter().map(|&target| &self.targets[target]);

        if let Some(target) = options.find(|target| target.lines.iter().any(is_here)) {
            return Some(target.card);
        }

        if reference.kind == LinkKind::Data {
            return None;
        }

        places.iter().find_map(|place| self.outside_cards.get(place)).copied()
    }

    fn link(&self, reference: &Reference, to: usize) -> Option<Link> {
        let from = reference.from;
        let is_use = reference.kind == LinkKind::Data
            || self.cards[to].is_data()
            || self.cards[from].is_data();

        if is_use && to == from {
            return None;
        }

        let kind = if is_use { LinkKind::Data } else { reference.kind };

        Some(Link { from, to, kind, at: reference.at.clone() })
    }
}
