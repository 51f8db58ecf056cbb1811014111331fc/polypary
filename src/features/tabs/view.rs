use std::path::Path;

use rune::{El, icon, row};
use rune_kit::Kit;
use rune_kit::shell::{TabItem, TabOrientation, TabOverflow, TabStrip};
use rune_theme_opencode::{icons, tree_icons};

use super::{STRIP, Tab, Tabs};
use crate::app::App;

const TOOLBAR_BUTTONS: f32 = 180.0;
const WINDOW_BUTTONS: f32 = 110.0;
const MIN_WIDTH: f32 = 120.0;
const HEIGHT: f32 = 24.0;
const GAP: f32 = 2.0;
const FADE: f32 = 24.0;
const ICON: f32 = 14.0;

pub fn tab_strip(app: &App, kit: &Kit) -> El {
    let window_buttons = if app.files.is_open() { 0.0 } else { WINDOW_BUTTONS };
    let width = (app.canvas.viewport[0] - TOOLBAR_BUTTONS - window_buttons).max(MIN_WIDTH);
    let ids: Vec<String> =
        app.tabs.tabs.iter().map(|tab| tab.path.to_string_lossy().into_owned()).collect();
    let items: Vec<TabItem<_>> =
        app.tabs.tabs.iter().zip(&ids).map(|(tab, id)| tab_item(app, tab, id, kit)).collect();
    let strip = TabStrip::new(STRIP, TabOrientation::Horizontal)
        .label("Open files")
        .tabs(items)
        .active(app.shown.as_deref().and_then(Path::to_str))
        .viewport_width(Some(width))
        .overflow(TabOverflow::Scroll { fade_width: FADE })
        .row_height(HEIGHT)
        .gap(GAP)
        .close_icon(&icons::XMARK_SMALL)
        .hover_none(true)
        .fill(kit.c.bg_base)
        .on_select(|app: &mut App, id, _| app.show(id.into()))
        .on_close(|app: &mut App, id, tx| app.close(id.as_ref(), tx))
        .build(kit);

    row().w(width).child(strip.w_full())
}

fn tab_item<'a>(app: &App, tab: &Tab, id: &'a str, kit: &Kit) -> TabItem<'a, App> {
    let file_type = tree_icons::file(id);
    let avatar = icon(file_type.icon(), ICON).color(file_type.color(kit.dark));

    TabItem::new(id, app.tabs.title(tab)).avatar(avatar).help(id)
}

impl Tabs {
    fn title(&self, tab: &Tab) -> String {
        let name = name_of(&tab.path);
        let same_name = self.tabs.iter().filter(|other| name_of(&other.path) == name);

        if same_name.count() == 1 {
            return name;
        }

        format!("{}/{name}", tab.path.parent().map(name_of).unwrap_or_default())
    }
}

fn name_of(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}
