use rune::{El, Player, SurfaceFit, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use rune_theme_opencode::icons;

use crate::app::{App, OpenKind};
use crate::features::updates::{Opens, update_button};
use crate::shared::footer::update_or_version;

const FILM_SHAPE: f32 = 16.0 / 9.0;
const FILM_SIDES: f32 = 64.0;
const FILM_ABOVE_AND_BELOW: f32 = 144.0;
const FILM_WIDTHS: (f32, f32) = (160.0, 1000.0);
const FILM_TO_BUTTONS: f32 = 24.0;
const BUTTON_WIDTH: f32 = 164.0;
const BUTTON_GAP: f32 = 10.0;
const TEXT_GAP: f32 = 8.0;
const TEXT_TO_BUTTONS: f32 = 12.0;
const VERSION_EDGE: f32 = 16.0;

pub fn welcome(app: &App, film: Option<Player>, kit: &Kit) -> El {
    let has_no_side_panel = app.files.folder.is_none();
    let version_in_corner = has_no_side_panel.then(|| {
        update_or_version(update_button(app, Opens::Left, kit), kit)
            .justify_end()
            .px(VERSION_EDGE)
            .mb(VERSION_EDGE)
    });

    col()
        .key("welcome")
        .w_full()
        .h_full()
        .child(introduction(app, film, kit).grow(1.0))
        .children(version_in_corner)
}

fn introduction(app: &App, film: Option<Player>, kit: &Kit) -> El {
    let page = col().w_full().center();

    match film {
        Some(film) => page
            .gap(FILM_TO_BUTTONS)
            .children([film_view(&film, app.canvas.viewport), buttons(kit)]),
        None => {
            page.gap(TEXT_GAP).children(message(app, kit)).child(buttons(kit).mt(TEXT_TO_BUTTONS))
        }
    }
}

fn film_view(film: &Player, [width, height]: [f32; 2]) -> El {
    let fitting = (width - FILM_SIDES).min((height - FILM_ABOVE_AND_BELOW) * FILM_SHAPE);
    let film_width = fitting.clamp(FILM_WIDTHS.0, FILM_WIDTHS.1);

    el().size(film_width, film_width / FILM_SHAPE).video(film, SurfaceFit::Fit).a11y_hidden()
}

fn message(app: &App, kit: &Kit) -> [El; 2] {
    let (title, details) = match (&app.error, &app.file) {
        (Some(error), _) => ("That didn't work", error.as_str()),
        (None, Some(_)) => ("Reading…", ""),
        (None, None) => (
            "See your code as a graph, in the order it runs",
            "Rust, Go, TypeScript, Ruby and Bash",
        ),
    };

    [
        text(title).font(kit.ty.body_medium).color(kit.c.text_base),
        text(details.to_owned()).font(kit.ty.ui).color(kit.c.text_muted),
    ]
}

fn buttons(kit: &Kit) -> El {
    let open = Button::new("Open project")
        .icon(&icons::FOLDER)
        .variant(ButtonVariant::Contrast)
        .control_size(ControlSize::ExtraLarge)
        .help("Open a file or folder")
        .shortcut("cmd+o")
        .on_press(|app: &mut App, tx: &mut Tx| app.ask_for(OpenKind::Any, tx));
    let example = Button::new("See an example")
        .icon(&icons::CUBE)
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::ExtraLarge)
        .help("Open the example project")
        .on_press(|app: &mut App, _: &mut Tx| app.open_example());

    row().gap(BUTTON_GAP).children([
        open.build(kit).w(BUTTON_WIDTH).key("welcome open"),
        example.build(kit).w(BUTTON_WIDTH).key("welcome demo"),
    ])
}
