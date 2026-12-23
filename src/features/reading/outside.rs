use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::analysis::{Analysis, analyze};
use super::targets::TargetKind;
use crate::shared::graph::{Card, LinkKind};
use crate::shared::place::{Answer, Place};

const FOREIGN_FOLDERS: &[&str] = &["node_modules", "vendor"];
const TYPES_ONLY_SUFFIX: &str = ".d.ts";

impl Analysis {
    pub fn add_outside(&mut self, answers: &[Answer]) {
        let mut files: HashMap<PathBuf, Option<Analysis>> = HashMap::new();
        let mut added: HashMap<(PathBuf, usize), usize> = HashMap::new();

        for place in self.places_that_run(answers) {
            let Some(path) = &place.other_file else { continue };
            let other = files.entry(path.clone()).or_insert_with(|| read_project_file(path));
            let Some(other) = other else { continue };
            let Some(theirs) = other.function_at(place.line) else { continue };
            let card = *added.entry((path.clone(), theirs)).or_insert_with(|| {
                self.cards.push(card_from(path, &other.cards[theirs]));

                self.cards.len() - 1
            });

            self.outside_cards.insert(place, card);
        }
    }

    fn places_that_run(&self, answers: &[Answer]) -> Vec<Place> {
        let asked = self.references.iter().filter(|reference| !reference.is_certain);
        let running = asked.zip(answers).filter(|(reference, _)| reference.kind != LinkKind::Data);

        running.filter_map(|(_, answer)| answer.clone()).flatten().collect()
    }

    fn function_at(&self, line: usize) -> Option<usize> {
        let mut functions = self.targets.iter().filter(|target| {
            target.kind != TargetKind::Value && !self.cards[target.card].is_data()
        });

        functions.find(|target| target.lines.contains(&line)).map(|target| target.card)
    }
}

fn read_project_file(path: &Path) -> Option<Analysis> {
    let is_foreign = path
        .components()
        .filter_map(|part| part.as_os_str().to_str())
        .any(|part| FOREIGN_FOLDERS.contains(&part));

    if is_foreign || path.to_string_lossy().ends_with(TYPES_ONLY_SUFFIX) {
        return None;
    }

    analyze(path, std::fs::read_to_string(path).ok()?).ok()
}

fn card_from(path: &Path, theirs: &Card) -> Card {
    Card {
        name: theirs.name.clone(),
        line: theirs.line,
        is_async: theirs.is_async,
        other_file: Some(path.to_owned()),
        ..Card::default()
    }
}
