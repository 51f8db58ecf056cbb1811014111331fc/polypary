use rune::{El, TextStyle, Tx, col, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Dialog, DialogMetrics, Kit};
use rune_theme_opencode::icons;

use crate::app::App;
use crate::shared::footer::VERSION;
use crate::shared::logo::logo;

const WIDTH: f32 = 400.0;
const EDGE: f32 = 16.0;
const CORNER: f32 = 12.0;
const LOGO: f32 = 16.0;
const LOGO_TO_NAME: f32 = 8.0;
const LINE: f32 = 20.0;
const VERSION_SIZE: f32 = 24.0;
const VERSION_LINE: f32 = 32.0;
const VERSION_GAP: f32 = 10.0;
const ARROW: f32 = 16.0;
const NAME_TO_VERSIONS: f32 = 12.0;
const VERSIONS_TO_DETAILS: f32 = 6.0;
const BUTTON_GAP: f32 = 8.0;
const HEADER: &str = "Polypary update";
const DETAILS: &str = "Polypary will restart and close any open project.";

pub fn restart_dialog(app: &App, kit: &Kit, overlays: &mut Vec<El>) {
    let Some(version) = &app.updates.offered else { return };
    let page = col().w_full().padding(EDGE).children([
        header(kit),
        versions(version, kit).mt(NAME_TO_VERSIONS),
        details(kit).mt(VERSIONS_TO_DETAILS),
    ]);

    Dialog::alert("restart to update", format!("Update to {version}?"))
        .description(DETAILS)
        .header(false)
        .width(WIDTH)
        .fit()
        .open(true)
        .on_close(|app: &mut App| app.updates.keep_running())
        .child(page)
        .footer(buttons(kit))
        .footer_fill(kit.c.layer_02)
        .build(&with_round_dialogs(kit), overlays);
}

fn with_round_dialogs(kit: &Kit) -> Kit {
    let mut kit = kit.clone();
    kit.metrics.dialog =
        Some(DialogMetrics { radius: CORNER, padding: EDGE, ..DialogMetrics::kit(&kit) });

    kit
}

fn header(kit: &Kit) -> El {
    let color = kit.c.text_muted;
    let name = text(HEADER).font(kit.ty.ui_medium).color(color);

    row().center_y().gap(LOGO_TO_NAME).children([logo(LOGO, kit.c.text_base), name])
}

fn versions(new: &str, kit: &Kit) -> El {
    let font = TextStyle { size: VERSION_SIZE, ..kit.ty.body_medium }.lh(VERSION_LINE);

    row().center_y().gap(VERSION_GAP).children([
        text(VERSION).font(font).color(kit.c.text_muted),
        icon(&icons::ARROW_RIGHT, ARROW).color(kit.c.text_base).a11y_hidden(),
        text(new.to_owned()).font(font).color(kit.c.text_base),
    ])
}

fn details(kit: &Kit) -> El {
    text(DETAILS).font(kit.ty.ui.lh(LINE)).color(kit.c.text_muted).wrap().w_full()
}

fn buttons(kit: &Kit) -> El {
    let cancel = Button::new("Not now")
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Large)
        .on_press(|app: &mut App, _: &mut Tx| app.updates.keep_running());
    let restart = Button::new("Restart")
        .icon(&icons::OUTLINE_ROTATE_CLOCKWISE)
        .variant(ButtonVariant::Contrast)
        .control_size(ControlSize::Large)
        .on_press(|app: &mut App, _: &mut Tx| app.updates.install());

    row()
        .gap(BUTTON_GAP)
        .children([cancel.build(kit).key("keep running"), restart.build(kit).key("restart")])
}
