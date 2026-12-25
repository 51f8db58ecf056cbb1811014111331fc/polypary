use rune::{El, row, text};
use rune_kit::Kit;

use super::logo::logo;

pub const FOOTER_HEIGHT: f32 = 32.0;
pub const STATUS_INSET: f32 = 8.0;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const LOGO: f32 = 10.0;
const LOGO_TO_VERSION: f32 = 6.0;
const VERSION_OPACITY: f32 = 0.5;

pub fn update_or_version(update: Option<El>, kit: &Kit) -> El {
    let shown = update.unwrap_or_else(|| version(kit));

    row().w_full().h(FOOTER_HEIGHT).center_y().child(shown)
}

fn version(kit: &Kit) -> El {
    let color = kit.c.text_base;
    let number = text(VERSION).font(kit.ty.ui_medium).color(color);

    row()
        .center_y()
        .px(STATUS_INSET)
        .gap(LOGO_TO_VERSION)
        .opacity(VERSION_OPACITY)
        .children([logo(LOGO, color), number])
}
