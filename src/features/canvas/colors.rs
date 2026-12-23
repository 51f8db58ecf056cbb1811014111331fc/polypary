use rune::Color;
use rune_kit::Kit;
use rune_theme_opencode::scale;

use crate::shared::graph::LinkKind;

const FADED: f32 = 0.22;
const LINE_STEP_ON_DARK: u8 = 9;
const TEXT_STEP: u8 = 11;
const DATA_SOFTENING: f32 = 0.42;

pub fn link_color(kind: LinkKind, kit: &Kit) -> Color {
    let step = if kit.dark { LINE_STEP_ON_DARK } else { TEXT_STEP };
    let color = match kind {
        LinkKind::Always => kit.c.icon_muted,
        LinkKind::Data => {
            scale(scale_name(kind), kit.dark, step).mix(kit.c.icon_muted, DATA_SOFTENING)
        }
        _ => scale(scale_name(kind), kit.dark, step),
    };

    rune_kit::over(color, kit.c.bg_base)
}

pub fn faded_link_color(kind: LinkKind, kit: &Kit) -> Color {
    rune_kit::over(link_color(kind, kit).alpha(FADED), kit.c.bg_base)
}

pub fn number_color(kind: LinkKind, kit: &Kit) -> Color {
    if kind == LinkKind::Always {
        return kit.c.text_muted;
    }

    scale(scale_name(kind), kit.dark, TEXT_STEP)
}

pub fn other_file_color(kit: &Kit) -> Color {
    scale("blue", kit.dark, TEXT_STEP)
}

pub fn card_opacity(is_faded: bool) -> f32 {
    if is_faded { FADED } else { 1.0 }
}

pub fn meaning(kind: LinkKind) -> &'static str {
    match kind {
        LinkKind::Always => "Direct call",
        LinkKind::Branch => "Conditional call",
        LinkKind::Loop => "Call in a loop",
        LinkKind::Callback => "Callback",
        LinkKind::Deferred => "Deferred call",
        LinkKind::Goroutine => "Goroutine",
        LinkKind::Data => "Reference",
    }
}

fn scale_name(kind: LinkKind) -> &'static str {
    match kind {
        LinkKind::Always => "gray",
        LinkKind::Branch => "amber",
        LinkKind::Loop | LinkKind::Goroutine => "blue",
        LinkKind::Callback => "lilac",
        LinkKind::Deferred => "coral",
        LinkKind::Data => "apple",
    }
}
