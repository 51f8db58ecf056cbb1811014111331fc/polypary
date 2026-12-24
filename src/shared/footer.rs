use rune::{El, row, text};
use rune_kit::Kit;

pub const FOOTER_HEIGHT: f32 = 32.0;
const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

pub fn version(kit: &Kit) -> El {
    let label = text(VERSION).font(kit.ty.small).color(kit.c.text_muted);

    row().w_full().h(FOOTER_HEIGHT).center_y().justify_end().child(label)
}
