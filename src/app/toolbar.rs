use rune::{El, Icon, Tx, text};
use rune_kit::shell::Toolbar;
use rune_kit::{IconButton, IconButtonVariant, Kit};
use rune_theme_opencode::icons;

use super::{App, NAME, OpenKind};
use crate::features::tabs::tab_strip;

const ZOOM_IN: f32 = 1.25;
const ZOOM_OUT: f32 = 0.8;

pub fn toolbar(app: &App, kit: &Kit) -> Toolbar {
    let bar = Toolbar::new().label(NAME);

    if app.is_waiting_for_a_file() {
        return with_open_buttons(bar, kit);
    }

    if app.shown.is_none() {
        return bar;
    }

    let error = app
        .error
        .clone()
        .map(|error| text(error).font(kit.ty.small).color(kit.c.text_muted).truncate());
    let bar = error.into_iter().fold(bar.leading(tab_strip(app, kit)), Toolbar::leading);

    with_open_buttons(bar, kit)
        .trailing(button("zoom out", &icons::MINUS, "Zoom out", kit, |app, tx| {
            app.canvas.zoom_by(ZOOM_OUT, tx);
        }))
        .trailing(button("zoom in", &icons::PLUS, "Zoom in", kit, |app, tx| {
            app.canvas.zoom_by(ZOOM_IN, tx);
        }))
        .trailing(button("fit", &icons::OUTLINE_MAXIMIZE, "Show everything", kit, |app, tx| {
            app.canvas.fit(tx);
        }))
}

fn with_open_buttons(bar: Toolbar, kit: &Kit) -> Toolbar {
    bar.trailing(button("open file", &icons::OPEN_FILE, "Open file", kit, |app, tx| {
        app.ask_for(OpenKind::Any, tx);
    }))
    .trailing(button("open folder", &icons::FOLDER, "Open folder", kit, |app, tx| {
        app.ask_for(OpenKind::Folder, tx);
    }))
}

fn button(
    key: &'static str,
    icon: &'static Icon,
    label: &str,
    kit: &Kit,
    action: fn(&mut App, &mut Tx),
) -> El {
    IconButton::new(icon)
        .variant(IconButtonVariant::GhostMuted)
        .label(label)
        .help(label)
        .on_press(action)
        .build(kit)
        .key(key)
}
