use super::model::Pin;
use super::style::{PADDING, pin_width};
use crate::shared::graph::Link;

const PIN_GAP: f32 = 3.0;

pub struct PinRow {
    pub pins: Vec<Pin>,
    pub width: f32,
}

pub fn pin_row<'a>(
    links: impl DoubleEndedIterator<Item = &'a Link>,
    run_numbers: &[Option<usize>],
    y: f32,
) -> PinRow {
    let mut width = PADDING;
    let mut pins = vec![];

    for link in links.rev() {
        let right = width + pin_width(link.kind, run_numbers[link.to]);
        pins.push(Pin { right, y, kind: link.kind, to: link.to });
        width = right + PIN_GAP;
    }

    pins.reverse();

    PinRow { pins, width }
}
