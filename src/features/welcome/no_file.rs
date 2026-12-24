use std::f32::consts::PI;

use rune::{El, Icon, col, icon, text};
use rune_kit::Kit;

static LOGO: Icon = Icon {
    name: "polypary",
    view: 96.0,
    body: r#"<path fill="currentColor" d="M24 0h48v48H24zM0 96V48a48 48 0 0 1 48 48zM96 96V48a48 48 0 0 0-48 48z"/>"#,
};
const LOGO_SIZE: f32 = 84.0;
const LOGO_TO_TEXT: f32 = 20.0;
const TEXT_GAP: f32 = 4.0;
const TOP_TO_BOTTOM: f32 = PI;
const FADE: [(f32, f32); 2] = [(0.0, 0.8), (1.0, 0.15)];

pub fn no_file_open(kit: &Kit) -> El {
    let logo = icon(&LOGO, LOGO_SIZE)
        .color(kit.c.text_faint)
        .mask_linear(TOP_TO_BOTTOM, FADE)
        .mb(LOGO_TO_TEXT)
        .a11y_hidden();
    let title = text("No file open").font(kit.ty.body_medium).color(kit.c.text_base);
    let details = text("Choose a file to see its graph.").font(kit.ty.ui).color(kit.c.text_muted);

    col()
        .key("no file open")
        .w_full()
        .h_full()
        .center()
        .gap(TEXT_GAP)
        .children([logo, title, details])
}
