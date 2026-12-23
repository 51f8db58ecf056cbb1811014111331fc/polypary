mod card;
mod code_rows;
mod flow;
mod layout;
mod model;
mod painter;
mod pins;
mod routing;
mod run_order;
mod style;
#[cfg(test)]
mod tests;
mod wires;

pub use flow::Flow;
pub use model::{Board, BoardCard, Look, Mark, OtherFile, Pin, Styled, Wire};
pub use style::*;

use crate::features::reading::Analysis;
use crate::shared::graph::Link;
use card::CardMaker;
use layout::Layout;
use run_order::{data_order, run_order};

pub fn board(analysis: &Analysis, links: &[Link], matched_by: &str) -> Board {
    let calls = run_order(&analysis.cards, links);
    let uses = data_order(&analysis.cards, links);
    let maker = CardMaker::new(analysis, links, &calls);
    let (mut cards, wires): (Vec<_>, Vec<_>) =
        (0..analysis.cards.len()).map(|id| maker.make(id)).unzip();
    let parents: Vec<Option<usize>> =
        calls.parents.iter().zip(&uses.parents).map(|(call, used)| call.or(*used)).collect();
    let mut wires = wires::without_repeats(wires.into_iter().flatten().collect());
    wires::mark_tree(&mut wires, &analysis.cards, &parents);

    let mut layout = Layout::new(parents);
    let bottom = layout.place(&mut cards, &calls.order, MARGIN, 0.0);
    let calls_width = cards.iter().map(|card| card.right() * 2.0).fold(0.0, f32::max);
    let uses_top = if calls.order.is_empty() { MARGIN } else { bottom + TREE_GAP };
    layout.place(&mut cards, &uses.order, uses_top, calls_width);
    routing::route_all(&mut wires, &cards, &layout);

    Board {
        cards,
        order: calls.order.into_iter().chain(uses.order).collect(),
        wires,
        note: note(matched_by, analysis.hidden_lines),
    }
}

fn note(matched_by: &str, hidden_lines: usize) -> String {
    let hidden = match hidden_lines {
        0 => String::new(),
        1 => ". 1 import or declaration line hidden".into(),
        count => format!(". {count} import or declaration lines hidden"),
    };

    format!("Links matched by {matched_by}{hidden}")
}
