use std::path::Path;

use super::Canvas;
use super::lines::highlight_id;
use super::state::Focus;
use crate::features::board::board;
use crate::features::reading::analyze;
use crate::shared::graph::LinkKind;

const HOT: f32 = 2.0;

fn canvas(code: &str) -> Canvas {
    let analysis = analyze(Path::new("log.ts"), code.to_owned()).unwrap();
    let mut canvas = Canvas::default();
    canvas.load(board(&analysis, &analysis.links_by_name(), "name"));

    canvas
}

fn highlighted_cards(canvas: &Canvas) -> Vec<&str> {
    let is_visible = |wire: usize| {
        let edge = canvas.graph.edge(&highlight_id(wire, &canvas.board)).unwrap();

        !canvas.graph.resolve_edge_path(edge).unwrap().subpaths.is_empty()
    };
    let wires = (0..canvas.board.wires.len()).filter(|&wire| is_visible(wire));

    wires.map(|wire| canvas.board.cards[canvas.board.wires[wire].to].title.as_str()).collect()
}

#[test]
fn hover_only_emphasizes_the_matching_arrow() {
    let mut canvas = canvas(
        "function log(x: number) {}
        function run(xs: number[]) { log(0); xs.map(log) }",
    );
    let board = canvas.board.clone();
    let first = &board.wires[0];
    let hover = Focus { card: Some(first.from), link: Some((first.to, LinkKind::Callback)) };

    assert_eq!(canvas.graph.edges().len(), 2 * board.wires.len());

    for focus in [Focus::default(), hover, Focus::default()] {
        canvas.set_focus(focus);

        for edge in canvas.graph.edges() {
            let id = edge.id.as_str().parse::<usize>().unwrap();
            let is_callback = board.wires[id % board.wires.len()].kind == LinkKind::Callback;
            let stroke = canvas.graph.edge_stroke(&edge.id).unwrap();
            let is_hot = stroke.width().unwrap() > HOT;

            assert!(canvas.graph.resolved_edge_markers(&edge.id).end().is_some());
            assert_eq!(stroke.opacity(), 1.0);
            assert_eq!(!stroke.dash().is_empty(), is_callback);
            assert_eq!(is_hot, focus == hover && is_callback);
        }
    }
}

#[test]
fn a_click_shows_only_the_lines_on_the_way_there() {
    let mut canvas = canvas(
        "function deep() {}
        function log() { deep() }
        function run() { log(); other() }
        function other() {}",
    );
    let log = canvas.board.cards.iter().position(|card| card.title == "log").unwrap();

    assert!(highlighted_cards(&canvas).is_empty());

    canvas.select(log);

    assert_eq!(highlighted_cards(&canvas), ["log"]);

    canvas.graph.clear_selection();
    canvas.follow_selection();

    assert!(highlighted_cards(&canvas).is_empty());
}
