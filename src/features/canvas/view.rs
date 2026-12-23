use rune::{El, col, el};
use rune_kit::{ArrowKeys, GridStyle, Kit, NodeGraph};

use super::card::card_view;
use super::colors::{card_opacity, faded_link_color, link_color};
use super::legend::legend;
use super::{FIT_PADDING, MAX_ZOOM, MIN_ZOOM};
use crate::app::App;
use crate::shared::graph::LinkKind;

const GRID_SPACING: f32 = 24.0;
const HIDDEN_PORT_RADIUS: f32 = 0.5;
const HIDDEN_PORT_HIT_SIZE: f32 = 1.0;

pub fn board_view(app: &App, kit: &Kit) -> El {
    let canvas = &app.canvas;
    let board = canvas.board.clone();
    let focus = canvas.focus;
    let flow = canvas.flow();
    let is_faded = flow.is_some();
    let color = |kind| if is_faded { faded_link_color(kind, kit) } else { link_color(kind, kit) };
    let calls = color(LinkKind::Always);
    let branches = color(LinkKind::Branch);
    let loops = color(LinkKind::Loop);
    let callbacks = color(LinkKind::Callback);
    let deferred = color(LinkKind::Deferred);
    let data = color(LinkKind::Data);
    let (dots, background) = (kit.c.border_muted, kit.c.bg_base);

    let graph = NodeGraph::new(|app: &mut App| &mut app.canvas.graph)
        .key("board")
        .label("Polypary")
        .read_only(true)
        .min_scale(MIN_ZOOM)
        .max_scale(MAX_ZOOM)
        .padding(FIT_PADDING)
        .grid(GridStyle::Dots { spacing: GRID_SPACING })
        .arrow_keys(ArrowKeys::Focus)
        .show_edge_labels(false)
        .port_radius(HIDDEN_PORT_RADIUS)
        .port_hit_size(HIDDEN_PORT_HIT_SIZE)
        .port_view(|_, _, _| el())
        .with_look(move |look| {
            look.pane_fill = background;
            look.grid = dots;
            look.edge = calls;
            look.warning = branches;
            look.info = loops;
            look.accent = callbacks;
            look.danger = deferred;
            look.success = data;
        })
        .on_change(|app: &mut App, _, _| app.canvas.selection_changed())
        .node_view(move |node, state, kit| {
            let Ok(id) = node.id.as_str().parse::<usize>() else { return el() };
            let is_off_the_way = flow.as_ref().is_some_and(|flow| !flow.cards[id]);

            card_view(&board, id, state.selected, focus.card == Some(id), kit)
                .opacity(card_opacity(is_off_the_way))
        })
        .build(&canvas.graph, canvas.viewport, kit)
        .on_layout_tx(|app: &mut App, [_, _, width, height], tx| {
            app.canvas.resized([width, height], tx);
        });

    col().w_full().h_full().clip_soft(0.0).child(graph).child(legend(&canvas.board, kit))
}
