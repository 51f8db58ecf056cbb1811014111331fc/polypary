use std::cell::Cell;
use std::rc::Rc;

use rune::Tx;
use rune_kit::NodeGraphState;

use super::colors::link_color;
use super::graph::{graph_of, node_id};
use super::lines::{highlight_id, line_id, router, stroke};
use super::{FIT_PADDING, MAX_ZOOM, MIN_ZOOM};
use crate::features::board::{Board, BoardCard, Flow, Wire};
use crate::shared::graph::LinkKind;

const NOT_MEASURED: [f32; 2] = [1.0, 1.0];
const START_ZOOM: (f32, f32) = (0.7, 1.0);
const VISIBLE_SHARE_OF_TALL_CARDS: f32 = 0.6;

#[derive(Clone, Copy, PartialEq, Default)]
pub struct Focus {
    pub card: Option<usize>,
    pub link: Option<(usize, LinkKind)>,
}

impl Focus {
    fn lights(self, wire: &Wire) -> bool {
        let Some(card) = self.card else { return false };

        match self.link {
            Some((to, kind)) => wire.from == card && wire.to == to && wire.kind == kind,
            None => wire.from == card || wire.to == card,
        }
    }
}

struct Selection {
    card: usize,
    flow: Rc<Flow>,
}

pub struct Drawing {
    board: Rc<Board>,
    graph: NodeGraphState,
}

pub struct Canvas {
    pub board: Rc<Board>,
    pub graph: NodeGraphState,
    pub focus: Focus,
    pub is_dark: Cell<bool>,
    pub viewport: [f32; 2],
    selection: Option<Selection>,
}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            board: Rc::default(),
            graph: NodeGraphState::new(),
            focus: Focus::default(),
            is_dark: Cell::default(),
            viewport: NOT_MEASURED,
            selection: None,
        }
    }
}

impl Canvas {
    pub fn draw(&mut self, board: Board, tx: &mut Tx) {
        self.load(board);
        self.show_top(tx);
    }

    pub fn redraw(&mut self, board: Board, tx: &mut Tx) {
        let view = self.graph.viewport_snapshot();
        let anchor = self.card_at_the_top();
        let selected =
            self.selection.as_ref().map(|selection| self.title(selection.card).to_owned());
        self.load(board);
        self.graph.restore_viewport(view, tx);

        if let Some((title, place)) = anchor
            && let Some(card) = self.card_titled(&title)
        {
            self.move_to(self.board.cards[card].at, place, tx);
        }

        if let Some(card) = selected.and_then(|title| self.card_titled(&title)) {
            self.select(card);
        }
    }

    pub(super) fn load(&mut self, board: Board) {
        self.graph = graph_of(&board);
        self.board = Rc::new(board);
        self.focus = Focus::default();
        self.selection = None;
        self.measure();
    }

    pub fn put_away(&mut self) -> Drawing {
        self.set_focus(Focus::default());

        Drawing { board: self.board.clone(), graph: std::mem::take(&mut self.graph) }
    }

    pub fn bring_back(&mut self, drawing: Drawing) {
        self.board = drawing.board;
        self.graph = drawing.graph;
        self.selection = None;
        self.measure();
        self.follow_selection();
    }

    pub fn clear_selection(&mut self) {
        self.selection = None;
    }

    pub fn fit(&mut self, tx: &mut Tx) {
        self.graph.camera_mut().fit_rect(self.board.bounds(), tx);
        self.graph.sync_live_shapes();
    }

    pub fn zoom_by(&mut self, factor: f32, tx: &mut Tx) {
        self.graph.camera_mut().zoom_by(factor, tx);
    }

    pub fn resized(&mut self, size: [f32; 2], tx: &mut Tx) {
        let before = std::mem::replace(&mut self.viewport, size);
        self.measure();

        if before == NOT_MEASURED {
            return self.show_top(tx);
        }

        self.graph.camera_mut().pan_by([0.0, (before[1] - size[1]) / 2.0], tx);
    }

    pub fn go_to(&mut self, card: usize, tx: &mut Tx) {
        self.graph.select_node(&node_id(card), false);
        self.centre(card, tx);
        self.follow_selection();
    }

    pub fn go_to_line(&mut self, line: usize, tx: &mut Tx) {
        let is_goal = |card: &BoardCard| card.other_file.is_none() && card.line == line;

        if let Some(card) = self.board.cards.iter().position(is_goal) {
            self.centre(card, tx);
        }
    }

    pub fn set_focus(&mut self, focus: Focus) {
        if focus != self.focus {
            self.focus = focus;
            self.restroke();
        }
    }

    pub fn flow(&self) -> Option<Rc<Flow>> {
        self.selection.as_ref().map(|selection| selection.flow.clone())
    }

    pub fn selection_changed(&mut self) {
        self.set_focus(Focus { card: self.selected_card(), link: None });
        self.follow_selection();
    }

    pub(super) fn select(&mut self, card: usize) {
        self.graph.select_node(&node_id(card), false);
        self.follow_selection();
    }

    pub(super) fn follow_selection(&mut self) {
        let selected = self.selected_card();

        if selected == self.selection.as_ref().map(|selection| selection.card) {
            return;
        }

        self.selection =
            selected.map(|card| Selection { card, flow: Rc::new(self.board.flow_to(card)) });
        self.graph.set_edge_router(router(&self.board, self.flow()));
        self.color_flow();
        self.restroke();
    }

    fn color_flow(&mut self) {
        let Some(flow) = self.flow() else { return };
        let kit = rune_theme_opencode::kit(self.is_dark.get());

        for (id, wire) in self.board.wires.iter().enumerate().filter(|(id, _)| flow.wires[*id]) {
            if let Some(edge) = self.graph.edge_mut(&highlight_id(id, &self.board)) {
                edge.color = Some(link_color(wire.kind, kit));
            }
        }
    }

    fn restroke(&mut self) {
        let board = self.board.clone();
        let nothing_selected = self.selection.is_none();

        for (id, wire) in board.wires.iter().enumerate() {
            let is_hot = self.focus.lights(wire);
            let highlight = highlight_id(id, &board);

            for (edge, is_hot) in [(line_id(id), is_hot && nothing_selected), (highlight, is_hot)] {
                let stroke = stroke(wire, is_hot);

                if self.graph.edge_stroke(&edge) != Some(&stroke) {
                    self.graph.set_edge_stroke(edge, stroke);
                }
            }
        }
    }

    fn selected_card(&self) -> Option<usize> {
        self.graph.selected_nodes().iter().next()?.as_str().parse().ok()
    }

    fn title(&self, card: usize) -> &str {
        &self.board.cards[card].title
    }

    fn card_titled(&self, title: &str) -> Option<usize> {
        self.board.cards.iter().position(|card| card.title == title)
    }

    fn card_at_the_top(&self) -> Option<(String, [f32; 2])> {
        let distance = |card: &BoardCard| {
            let [x, y] = self.graph.world_to_screen([card.middle(), card.at[1]]);

            (x - self.viewport[0] / 2.0).hypot(y)
        };
        let cards = self.board.cards.iter();
        let closest = cards.min_by(|a, b| distance(a).total_cmp(&distance(b)))?;

        Some((closest.title.clone(), self.graph.world_to_screen(closest.at)))
    }

    fn show_top(&mut self, tx: &mut Tx) {
        let Some(&first) = self.board.order.first() else { return };
        let [_, top, width, _] = self.board.bounds();
        let start = [self.board.cards[first].middle(), top - FIT_PADDING];
        let zoom = (self.viewport[0] / width).clamp(START_ZOOM.0, START_ZOOM.1);
        self.graph.camera_mut().zoom_at(zoom, [0.0, 0.0], tx);
        self.move_to(start, [self.viewport[0] / 2.0, 0.0], tx);
    }

    fn centre(&mut self, id: usize, tx: &mut Tx) {
        let card = &self.board.cards[id];
        let [width, height] = self.viewport;
        let visible_height = height / self.graph.scale() * VISIBLE_SHARE_OF_TALL_CARDS;
        let middle = [card.middle(), card.at[1] + card.size[1].min(visible_height) / 2.0];
        self.move_to(middle, [width / 2.0, height / 2.0], tx);
        self.set_focus(Focus { card: Some(id), link: None });
    }

    fn move_to(&mut self, point: [f32; 2], place: [f32; 2], tx: &mut Tx) {
        let now = self.graph.world_to_screen(point);
        self.graph.camera_mut().pan_by([place[0] - now[0], place[1] - now[1]], tx);
    }

    fn measure(&mut self) {
        self.graph.measure_viewport(self.viewport, FIT_PADDING, MIN_ZOOM, MAX_ZOOM);
    }
}
