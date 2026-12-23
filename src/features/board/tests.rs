use std::path::Path;

use super::{Board, BoardCard, Wire, board};
use crate::features::reading::analyze;
use crate::shared::fixtures;
use crate::shared::graph::LinkKind;

const ROOM_FOR_ARROWHEAD: f32 = 10.0;

fn draw_fixture(name: &str) -> Board {
    let analysis = fixtures::analysis(name);

    board(&analysis, &analysis.links_by_name(), "name")
}

fn draw(name: &str, code: &str) -> Board {
    let analysis = analyze(Path::new(name), code.to_owned()).unwrap();

    board(&analysis, &analysis.links_by_name(), "name")
}

fn tree_wires(board: &Board) -> impl Iterator<Item = &Wire> {
    board.wires.iter().filter(|wire| wire.is_in_tree)
}

fn overlap(first: &BoardCard, second: &BoardCard) -> bool {
    first.at[0] < second.right()
        && second.at[0] < first.right()
        && first.at[1] < second.bottom()
        && second.at[1] < first.bottom()
}

fn passes_behind(card: &BoardCard, [start, end]: [[f32; 2]; 2]) -> bool {
    let is_clear = |axis: usize| {
        start[axis].max(end[axis]) <= card.at[axis]
            || start[axis].min(end[axis]) >= card.at[axis] + card.size[axis]
    };

    !is_clear(0) && !is_clear(1)
}

#[test]
fn every_card_sits_below_its_one_parent() {
    for name in fixtures::FILES {
        let board = draw_fixture(name);
        let mut parents = vec![0; board.cards.len()];

        for wire in tree_wires(&board) {
            let (from, to) = (&board.cards[wire.from], &board.cards[wire.to]);
            parents[wire.to] += 1;

            assert!(to.at[1] > from.bottom(), "{name}: {} is not below {}", to.title, from.title);
        }

        assert!(parents.iter().all(|&count| count <= 1), "{name}: {parents:?}");
        assert_eq!(board.order.len(), board.cards.len(), "{name}: every card is drawn once");
    }
}

#[test]
fn cards_never_overlap() {
    for name in fixtures::FILES {
        let board = draw_fixture(name);

        for (at, card) in board.cards.iter().enumerate() {
            for other in &board.cards[at + 1..] {
                assert!(!overlap(card, other), "{name}: {} overlaps {}", card.title, other.title);
            }
        }
    }
}

#[test]
fn lines_end_on_top_of_their_card_with_room_for_an_arrowhead() {
    for name in fixtures::FILES {
        let board = draw_fixture(name);

        for wire in &board.wires {
            let card = &board.cards[wire.to];
            let [.., before, end] = wire.path[..] else { panic!("{name}: a line has no length") };

            assert_eq!(end[1], card.at[1], "{name}: {} is missed", card.title);
            assert!(
                end[0] > card.at[0] && end[0] < card.right(),
                "{name}: {} is missed",
                card.title
            );
            assert!(before[0] == end[0] && before[1] <= end[1] - ROOM_FOR_ARROWHEAD, "{name}");
        }
    }
}

#[test]
fn lines_are_straight_and_never_pass_behind_a_card() {
    for name in fixtures::FILES {
        let board = draw_fixture(name);

        for part in board.wires.iter().flat_map(|wire| wire.path.windows(2)) {
            let [start, end] = [part[0], part[1]];

            assert!(start[0] == end[0] || start[1] == end[1], "{name}: a line is slanted");

            for card in &board.cards {
                assert!(!passes_behind(card, [start, end]), "{name}: behind {}", card.title);
            }
        }
    }
}

#[test]
fn the_bounds_include_every_line() {
    for name in fixtures::FILES {
        let board = draw_fixture(name);
        let [left, top, width, height] = board.bounds();

        for &[x, y] in board.wires.iter().flat_map(|wire| &wire.path) {
            assert!(x >= left && x <= left + width && y >= top && y <= top + height, "{name}");
        }
    }
}

#[test]
fn each_kind_of_call_to_the_same_function_has_a_distinct_arrow() {
    let board = draw(
        "calls.ts",
        "
        function log(n: number) {}
        export function run(xs: number[], enabled: boolean) {
            log(0)
            log(1)
            if (enabled) log(2)
            for (const x of xs) log(x)
            xs.map(log)
        }",
    );
    let kinds: Vec<LinkKind> = board.wires.iter().map(|wire| wire.kind).collect();
    let mut ends: Vec<f32> =
        board.wires.iter().map(|wire| wire.path[wire.path.len() - 1][0]).collect();
    ends.sort_by(f32::total_cmp);
    ends.dedup();

    assert_eq!(kinds, [LinkKind::Always, LinkKind::Branch, LinkKind::Loop, LinkKind::Callback]);
    assert_eq!(tree_wires(&board).count(), 1);
    assert_eq!(ends.len(), board.wires.len());
}

#[test]
fn type_only_files_have_no_run_numbers() {
    let board = draw("types.ts", "type Id = string; interface User { id: Id }");

    assert_eq!(board.cards.len(), 2);
    assert!(board.cards.iter().all(|card| card.run_number.is_none()));
    assert_eq!(board.wires.len(), 1);
    assert_eq!(board.wires[0].kind, LinkKind::Data);
}

#[test]
fn calls_from_one_card_read_left_to_right_in_running_order() {
    for name in fixtures::FILES {
        let board = draw_fixture(name);

        for wire in tree_wires(&board) {
            for sibling in tree_wires(&board).filter(|other| other.from == wire.from) {
                let (first, second) = (&board.cards[wire.to], &board.cards[sibling.to]);

                if first.run_number < second.run_number {
                    assert!(first.at[0] < second.at[0], "{name}: {} is not first", first.title);
                }
            }
        }
    }
}

#[test]
fn the_flow_to_a_card_is_its_callers_and_nothing_else() {
    let board = draw(
        "a.ts",
        "export function a() { b(); c() }
        function b() { d() }
        function c() {}
        function d() { d(); e(); a() }
        function e() {}
        export function f() {}",
    );
    let title = |card: usize| board.cards[card].title.as_str();
    let goal = board.cards.iter().position(|card| card.title == "d").unwrap();
    let flow = board.flow_to(goal);
    let cards: Vec<&str> =
        (0..board.cards.len()).filter(|&card| flow.cards[card]).map(title).collect();
    let lit_wires = board.wires.iter().zip(&flow.wires).filter(|(_, is_lit)| **is_lit);
    let wires: Vec<_> = lit_wires.map(|(wire, _)| (title(wire.from), title(wire.to))).collect();

    assert_eq!(cards, ["a", "b", "d"]);
    assert_eq!(wires, [("a", "b"), ("b", "d"), ("d", "d")]);
}
