use std::rc::Rc;

use rune::Path;
use rune_kit::{EdgeStroke, GraphEdge, GraphEdgeId, PortSide};

use crate::features::board::{Board, Flow, Wire};
use crate::shared::graph::LinkKind;

const CORNER_RADIUS: f32 = 10.0;
const DASHES: [f32; 2] = [5.0, 4.0];
const HOT_WIDTH: f32 = 2.75;
const TREE_WIDTH: f32 = 1.75;
const EXTRA_WIDTH: f32 = 1.25;

pub fn is_dashed(kind: LinkKind) -> bool {
    matches!(kind, LinkKind::Callback | LinkKind::Goroutine)
}

pub fn stroke(wire: &Wire, is_hot: bool) -> EdgeStroke {
    let width = match (is_hot, wire.is_in_tree) {
        (true, _) => HOT_WIDTH,
        (false, true) => TREE_WIDTH,
        (false, false) => EXTRA_WIDTH,
    };
    let stroke = EdgeStroke::new().with_width(width);

    if is_dashed(wire.kind) { stroke.with_dash(DASHES) } else { stroke }
}

pub fn line_id(wire: usize) -> GraphEdgeId {
    wire.to_string().into()
}

pub fn highlight_id(wire: usize, board: &Board) -> GraphEdgeId {
    line_id(board.wires.len() + wire)
}

pub fn router(
    board: &Board,
    flow: Option<Rc<Flow>>,
) -> impl Fn([f32; 2], PortSide, [f32; 2], PortSide, &GraphEdge) -> Option<Path> + 'static {
    let paths: Vec<Path> = board.wires.iter().map(|wire| rounded(&wire.path)).collect();

    move |_, _, _, _, edge| {
        let id = edge.id.as_str().parse::<usize>().ok()?;
        let Some(highlighted) = id.checked_sub(paths.len()) else {
            return paths.get(id).cloned();
        };
        let is_in_flow = flow.as_ref().is_some_and(|flow| flow.wires[highlighted]);

        if is_in_flow { paths.get(highlighted).cloned() } else { Some(Path::new()) }
    }
}

fn rounded(points: &[[f32; 2]]) -> Path {
    let start = Path::new().move_to(points[0]);
    let path = points.windows(3).fold(start, |path, corner| {
        let [before, turn, after] = [corner[0], corner[1], corner[2]];

        path.line_to(toward(turn, before)).quad_to(turn, toward(turn, after))
    });

    path.line_to(points[points.len() - 1])
}

fn toward(from: [f32; 2], to: [f32; 2]) -> [f32; 2] {
    let (across, down) = (to[0] - from[0], to[1] - from[1]);
    let share = (CORNER_RADIUS / across.hypot(down)).min(0.5);

    [from[0] + across * share, from[1] + down * share]
}
