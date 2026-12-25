use rune::{Curve, Easing, El, Icon, TextStyle, Tx, el, icon, row, row_reverse, text};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, Kit, Loader, ProgressCircle};
use rune_theme_opencode::icons;
use rune_update::machine::View;

use super::Updates;
use crate::app::App;
use crate::shared::footer::{STATUS_INSET, VERSION};

const BUTTON: f32 = 24.0;
const ICON: f32 = 12.0;
const RING: f32 = 1.5;
const DOT: f32 = 6.0;
const ARROW: f32 = 12.0;
const VERSION_GAP: f32 = 4.0;
const DETAILS_END: f32 = 10.0;
const SOFT_EDGE: f32 = 6.0;
const TEXT_GAP: f32 = 6.0;
const PERCENT: f32 = 100.0;
const SLIDE: Curve = Curve::tween(0.22, Easing::cubic(0.23, 1.0, 0.32, 1.0));
const CANCEL_SIDES: f32 = 4.0;
const SINGLE_CLICK: u32 = 1;
const CANCEL: &str = "Cancel";
const RESTARTING: &str = "Restarting";

#[derive(Clone, Copy)]
pub enum Opens {
    Left,
    Right,
}

pub fn update_button(app: &App, opens: Opens, kit: &Kit) -> Option<El> {
    button_or_status(&app.updates.view()?, &app.updates, opens, kit)
}

pub fn button_or_status(view: &View, updates: &Updates, opens: Opens, kit: &Kit) -> Option<El> {
    let shown = match view {
        View::Installing(_) => restarting(kit),
        _ => {
            let pill = Pill {
                label: label(view, updates.downloaded())?,
                is_open: updates.is_pointed_at,
                opens,
            };

            match view {
                View::Ready(new) => offer(pill, &icons::OUTLINE_ROTATE_CLOCKWISE, new, kit),
                View::DownloadRequired(new) => offer(pill, &icons::DOWNLOAD, new, kit),
                _ => downloading(pill, updates.downloaded(), kit),
            }
        }
    };

    Some(shown.mx(STATUS_INSET))
}

pub fn label(view: &View, downloaded: f32) -> Option<String> {
    match view {
        View::Downloading(_) => {
            Some(format!("Downloading update ({:.0}%). Click to cancel.", downloaded * PERCENT))
        }
        View::Ready(version) => {
            Some(format!("Update {version} downloaded. Click to restart and install."))
        }
        View::DownloadRequired(version) => {
            Some(format!("Update {version} is available. Click to download."))
        }
        _ => None,
    }
}

struct Pill {
    label: String,
    is_open: bool,
    opens: Opens,
}

impl Pill {
    fn build(self, glyph: El, details: El, details_width: f32, kit: &Kit) -> El {
        let glyph = row().size(BUTTON, BUTTON).center().child(glyph);
        let details = row().grow(1.0).min_w(0.0).center_y().clip_fade_x(SOFT_EDGE).child(details);
        let content = match self.opens {
            Opens::Right => {
                row().child(glyph).child(details.justify_end().pr(DETAILS_END).ml(-SOFT_EDGE))
            }
            Opens::Left => row_reverse().child(glyph).child(details.pl(DETAILS_END).mr(-SOFT_EDGE)),
        };
        let width = if self.is_open { BUTTON + details_width + DETAILS_END } else { BUTTON };
        let button = IconButton::from_el(content.w_full())
            .variant(IconButtonVariant::Neutral)
            .control_size(ControlSize::Small)
            .side(BUTTON)
            .label(self.label.clone())
            .help(self.label)
            .on_press(|app: &mut App, tx: &mut Tx| {
                if tx.press_clicks() <= SINGLE_CLICK {
                    app.updates.click(tx);
                }
            })
            .build(kit)
            .radius(BUTTON / 2.0)
            .animated_width(width, SLIDE)
            .key("update");

        row()
            .child(button)
            .on_hover_change(|app: &mut App, is_inside, _: &mut Tx| app.updates.point_at(is_inside))
    }
}

fn offer(pill: Pill, glyph: &'static Icon, new: &str, kit: &Kit) -> El {
    let font = kit.ty.ui_medium;
    let glyph = icon(glyph, ICON).color(kit.c.text_base);

    pill.build(glyph, versions(new, font, kit), versions_width(new, font), kit).child(dot(kit))
}

fn downloading(pill: Pill, downloaded: f32, kit: &Kit) -> El {
    let font = kit.ty.ui_medium;
    let (glyph, color) = match pill.is_open {
        true => (&icons::CLOSE, kit.c.text_base),
        false => (&icons::DOWNLOAD, kit.c.text_muted),
    };
    let ring = ProgressCircle::new(downloaded).size(BUTTON).thickness(RING).color(color);
    let glyph_in_ring = row()
        .size(BUTTON, BUTTON)
        .center()
        .child(icon(glyph, ICON).color(color))
        .child(ring.build(kit).absolute(0.0, 0.0));
    let cancel = text(CANCEL).font(font).color(color).nowrap().mx(CANCEL_SIDES);

    pill.build(glyph_in_ring, cancel, text_width(CANCEL, font) + 2.0 * CANCEL_SIDES, kit)
}

fn versions(new: &str, font: TextStyle, kit: &Kit) -> El {
    row().center_y().gap(VERSION_GAP).children([
        text(VERSION).font(font).color(kit.c.text_muted).nowrap(),
        icon(&icons::ARROW_RIGHT, ARROW).color(kit.c.text_muted),
        text(new.to_owned()).font(font).color(kit.c.text_base).nowrap(),
    ])
}

fn versions_width(new: &str, font: TextStyle) -> f32 {
    text_width(VERSION, font) + VERSION_GAP + ARROW + VERSION_GAP + text_width(new, font)
}

fn text_width(text: &str, font: TextStyle) -> f32 {
    rune::text::measure(text, &[], font, None).0.ceil()
}

fn dot(kit: &Kit) -> El {
    el().size(DOT, DOT)
        .radius(DOT / 2.0)
        .fill(kit.c.bg_accent)
        .pin(None, Some(0.0), Some(0.0), None)
        .a11y_hidden()
}

fn restarting(kit: &Kit) -> El {
    let color = kit.c.text_muted;
    let loader = Loader::new().size(ICON).color(color).build(kit).a11y_hidden();
    let label = text(RESTARTING).font(kit.ty.ui_medium).color(color);

    row().center_y().gap(TEXT_GAP).children([loader, label])
}
