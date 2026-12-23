use rune::Path;
use rune_kit::{
    EdgeMarker, EdgeMarkers, GraphEdge, GraphEdgeId, GraphNode, GraphNodeId, NodeGraphState,
    PortEndpoint, PortSpec, PortTone,
};

use super::lines::{highlight_id, line_id, router, stroke};
use crate::features::board::{Board, Wire};
use crate::shared::graph::LinkKind;

const INPUT: &str = "in";
const OUTPUT: &str = "out";
const ARROWHEAD: f32 = 11.0;

pub fn node_id(card: usize) -> GraphNodeId {
    GraphNodeId::new(card.to_string())
}

pub fn graph_of(board: &Board) -> NodeGraphState {
    let mut graph = NodeGraphState::new()
        .with_allow_cycles(true)
        .with_allow_self_loops(true)
        .with_allow_parallel_edges(true);

    for &card in &board.order {
        graph.add_node(node(board, card));
    }

    graph.set_edge_router(|_, _, _, _, _| Some(Path::new()));

    for (id, wire) in lines_from_bottom_to_top(board) {
        graph.add_edge_with_stroke(edge(id, wire), stroke(wire, false));
    }

    let arrowhead = EdgeMarker::filled_triangle().with_size(ARROWHEAD);

    graph
        .with_edge_router(router(board, None))
        .with_default_edge_markers(EdgeMarkers::none().with_end(arrowhead))
}

fn node(board: &Board, id: usize) -> GraphNode {
    let card = &board.cards[id];
    let [width, height] = card.size;

    GraphNode::new(node_id(id), card.title.clone(), card.at)
        .size(width, height)
        .port(PortSpec::input(INPUT, "start"))
        .port(PortSpec::output(OUTPUT, "calls"))
}

fn lines_from_bottom_to_top(board: &Board) -> Vec<(GraphEdgeId, &Wire)> {
    let mut wires: Vec<(usize, &Wire)> = board.wires.iter().enumerate().collect();
    wires.sort_by_key(|(_, wire)| {
        (wire.is_in_tree, wire.kind != LinkKind::Data, wire.kind == LinkKind::Always)
    });

    let lines = wires.iter().map(|&(id, wire)| (line_id(id), wire));
    let highlights = wires.iter().map(|&(id, wire)| (highlight_id(id, board), wire));

    lines.chain(highlights).collect()
}

fn edge(id: GraphEdgeId, wire: &Wire) -> GraphEdge {
    let from = PortEndpoint::new(node_id(wire.from), OUTPUT);
    let to = PortEndpoint::new(node_id(wire.to), INPUT);

    GraphEdge::new(id, from, to).tone(tone(wire.kind)).selectable(false)
}

fn tone(kind: LinkKind) -> PortTone {
    match kind {
        LinkKind::Always => PortTone::Neutral,
        LinkKind::Branch => PortTone::Warning,
        LinkKind::Loop | LinkKind::Goroutine => PortTone::Info,
        LinkKind::Callback => PortTone::Accent,
        LinkKind::Deferred => PortTone::Danger,
        LinkKind::Data => PortTone::Success,
    }
}
