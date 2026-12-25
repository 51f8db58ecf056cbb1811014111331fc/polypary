use rune::{Cursor, Curve, Cx, Easing, El, Player};
use rune_kit::shell::{SidebarToggle, SplitView};
use rune_kit::{ControlSize, Kit, root};

use super::App;
use super::toolbar::toolbar;
use crate::features::canvas::board_view;
use crate::features::files::side_panel;
use crate::features::updates::restart_dialog;
use crate::features::welcome::{no_file_open, welcome};

pub const FRAME_INSET: f32 = 8.0;
const PANEL_PADDING: f32 = 8.0;
const TOGGLE_PAST_WINDOW_BUTTONS: f32 = 16.0;
const TOGGLE_EDGE: f32 = 18.0;
const TOGGLE_GAP: f32 = 4.0;
const HOVER_IN: Curve = Curve::tween(0.12, Easing::EASE_OUT);
const HOVER_OUT: Curve = Curve::tween(0.2, Easing::EASE_OUT);

pub fn view(app: &App, cx: &mut Cx<App>) -> El {
    cx.press_cursor(Cursor::Pointer);

    let plays_film = app.is_at_start() && !cx.is_reduced_motion();
    let film = plays_film.then(|| app.film.play(app.waker.as_ref()));

    if film.is_none() {
        app.film.stop();
    }

    let kit = rune_theme_opencode::kit(cx.system_dark() || film.is_some());
    app.canvas.is_dark.set(kit.dark);

    let toggle = SidebarToggle::new()
        .size(ControlSize::Large)
        .past_lights(TOGGLE_PAST_WINDOW_BUTTONS)
        .edge(TOGGLE_EDGE)
        .gap(TOGGLE_GAP)
        .in_header();
    let mut split = SplitView::new(main_area(app, film, kit));

    if app.files.folder.is_some() {
        split = split.sidebar(
            &app.files.panel,
            |app: &mut App| &mut app.files.panel,
            side_panel(app, kit),
        );
    }

    let mut overlays = Vec::new();
    restart_dialog(app, kit, &mut overlays);

    let window = split
        .toolbar(toolbar(app, kit))
        .titlebar_inset(cx.titlebar_inset())
        .frame_inset(FRAME_INSET)
        .toolbar_in_panel()
        .sidebar_padding(PANEL_PADDING, PANEL_PADDING)
        .sidebar_toggle(toggle)
        .reduced_motion(cx.is_reduced_motion())
        .build(kit);

    root(window.hover_motion_within(HOVER_IN, HOVER_OUT), overlays)
}

fn main_area(app: &App, film: Option<Player>, kit: &Kit) -> El {
    if app.shown.is_some() {
        return board_view(app, kit);
    }

    let page =
        if app.is_waiting_for_a_file() { no_file_open(kit) } else { welcome(app, film, kit) };

    page.on_layout_tx(|app: &mut App, [_, _, width, height], tx| {
        app.canvas.resized([width, height], tx);
    })
}

impl App {
    pub(super) fn is_at_start(&self) -> bool {
        self.files.folder.is_none() && self.has_nothing_to_show()
    }

    pub(super) fn is_waiting_for_a_file(&self) -> bool {
        self.files.folder.is_some() && self.has_nothing_to_show()
    }

    fn has_nothing_to_show(&self) -> bool {
        self.shown.is_none() && self.file.is_none() && self.error.is_none()
    }
}
