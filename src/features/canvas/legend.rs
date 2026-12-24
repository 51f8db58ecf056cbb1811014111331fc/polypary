use rune::{El, LineCap, Shape, col, el, row, text};
use rune_kit::Kit;

use super::card::number_chip;
use super::colors::{link_color, meaning};
use super::lines::is_dashed;
use crate::features::board::Board;
use crate::shared::footer::FOOTER_HEIGHT;
use crate::shared::graph::LinkKind;

const KINDS: [LinkKind; 7] = [
    LinkKind::Always,
    LinkKind::Branch,
    LinkKind::Loop,
    LinkKind::Callback,
    LinkKind::Deferred,
    LinkKind::Goroutine,
    LinkKind::Data,
];
const ARROW_SIZE: [f32; 2] = [22.0, 10.0];
const ARROW_MIDDLE: f32 = 5.0;
const ARROW_WIDTH: f32 = 1.75;
const ARROW_HEAD: [[f32; 2]; 3] = [[14.0, 1.5], [22.0, 5.0], [14.0, 8.5]];
const SOLID: &[[f32; 2]] = &[[0.0, 15.0]];
const DASHED: &[[f32; 2]] = &[[0.0, 5.0], [9.0, 14.0]];
const ITEM_HEIGHT: f32 = 22.0;
const ITEM_GAP: f32 = 6.0;
const ITEM_MARGIN: f32 = 9.0;
const STRIP_SIDES: f32 = 4.0;
const STRIP_ABOVE_AND_BELOW: f32 = (FOOTER_HEIGHT - ITEM_HEIGHT) / 2.0;

pub fn legend(board: &Board, kit: &Kit) -> El {
    let has_run_order = board.cards.iter().any(|card| card.run_number.is_some());
    let run_order = has_run_order
        .then(|| item(number_chip(1, kit.c.layer_03, kit.c.text_muted), "Run order", kit));
    let used_kinds =
        KINDS.into_iter().filter(|kind| board.wires.iter().any(|wire| wire.kind == *kind));
    let arrows = used_kinds.map(|kind| item(arrow(kind, kit), meaning(kind), kit));
    let items: Vec<El> = run_order.into_iter().chain(arrows).collect();

    if items.is_empty() {
        return el();
    }

    let border = el().w_full().h(1.0).fill(kit.c.border_muted).a11y_hidden();
    let strip = row()
        .w_full()
        .flex_wrap()
        .justify_center()
        .px(STRIP_SIDES)
        .py(STRIP_ABOVE_AND_BELOW)
        .children(items);

    col()
        .key("legend")
        .role("group")
        .label("Legend")
        .w_full()
        .help(board.note.clone())
        .child(border)
        .child(strip)
}

fn item(mark: El, label: &str, kit: &Kit) -> El {
    let label = text(label.to_owned()).font(kit.ty.small).color(kit.c.text_muted).nowrap();

    row()
        .gap(ITEM_GAP)
        .h(ITEM_HEIGHT)
        .mx(ITEM_MARGIN)
        .center_y()
        .children([mark.a11y_hidden(), label])
}

fn arrow(kind: LinkKind, kit: &Kit) -> El {
    let color = link_color(kind, kit);
    let parts = if is_dashed(kind) { DASHED } else { SOLID };
    let line = parts.iter().fold(Shape::new(), |shape, &[start, end]| {
        let (from, to) = ([start, ARROW_MIDDLE], [end, ARROW_MIDDLE]);

        shape.segment(from, to, ARROW_WIDTH, LineCap::Butt, color)
    });

    el().size(ARROW_SIZE[0], ARROW_SIZE[1]).shape(line.fill(ARROW_HEAD, color))
}
