use rune::tok::TextStyle;

use crate::shared::graph::LinkKind;

pub const CODE: TextStyle = TextStyle::new(12.5, 400.0).mono().lh(ROW);
pub const SIGNATURE: TextStyle = TextStyle::new(12.0, 400.0).mono().lh(SIGNATURE_ROW);
pub const TITLE: TextStyle = TextStyle::new(13.0, 530.0).lh(20.0);
pub const SMALL: TextStyle = TextStyle::new(12.0, 400.0).lh(20.0);

pub const ROW: f32 = 20.0;
pub const SIGNATURE_ROW: f32 = 19.0;
pub const SIGNATURE_PADDING: f32 = 7.0;
pub const HEADER: f32 = 36.0;
pub const HEADER_GAP: f32 = 9.0;
pub const OTHER_FILE_ROW: f32 = 34.0;
pub const CARD_EDGE: f32 = 12.0;
pub const LINE_NUMBERS: f32 = 44.0;
pub const PADDING: f32 = 8.0;
pub const MAX_PARAM: f32 = 640.0;
pub const MAX_RETURNS: f32 = 320.0;
pub const DOT: f32 = 8.0;

pub(super) const CHUNK_GAP: f32 = 9.0;
pub(super) const MARGIN: f32 = 40.0;
pub(super) const LEVEL_GAP: f32 = 96.0;
pub(super) const SIBLING_GAP: f32 = 48.0;
pub(super) const TREE_GAP: f32 = 96.0;

const DIGIT: f32 = 7.0;
const NUMBER_PADDING: f32 = 10.0;
const MIN_NUMBER: f32 = 24.0;

pub fn pin_width(kind: LinkKind, run_number: Option<usize>) -> f32 {
    match run_number {
        Some(number) if kind != LinkKind::Data => number_width(number),
        _ => DOT,
    }
}

pub fn number_width(number: usize) -> f32 {
    (number.to_string().len() as f32 * DIGIT + NUMBER_PADDING).max(MIN_NUMBER)
}

pub(super) fn text_width(text: &str, style: TextStyle) -> f32 {
    rune::text::measure(text, &[], style, None).0
}
