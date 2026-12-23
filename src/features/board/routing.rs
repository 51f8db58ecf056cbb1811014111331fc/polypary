use super::layout::Layout;
use super::model::{BoardCard, Point, Wire};
use super::style::{LEVEL_GAP, SIBLING_GAP};

const LANES: [f32; 6] = [-26.0, -18.0, -10.0, 10.0, 18.0, 26.0];
const LANE_BESIDE_CARDS: f32 = 0.6;
const ROUNDED_CORNERS: f32 = 32.0;
const MAX_ARROW_GAP: f32 = 28.0;

pub fn route_all(wires: &mut [Wire], cards: &[BoardCard], layout: &Layout) {
    let mut incoming = vec![0; cards.len()];
    let mut next_slot = vec![0; cards.len()];

    for wire in wires.iter() {
        incoming[wire.to] += 1;
        next_slot[wire.to] |= usize::from(wire.is_in_tree);
    }

    for wire in wires {
        if wire.is_in_tree {
            wire.path = tree_path(&cards[wire.from], &cards[wire.to]);
            continue;
        }

        let slot = next_slot[wire.to];
        next_slot[wire.to] += 1;
        wire.path = Router::new(cards, layout, wire, slot).route(incoming[wire.to]);
    }
}

fn tree_path(from: &BoardCard, to: &BoardCard) -> Vec<Point> {
    let (start, end) = (from.middle(), to.middle());
    let turn = from.bottom() + LEVEL_GAP / 2.0;

    corners(vec![[start, from.bottom()], [start, turn], [end, turn], [end, to.at[1]]])
}

struct Router<'a> {
    cards: &'a [BoardCard],
    layout: &'a Layout,
    wire: &'a Wire,
    slot: usize,
    lane: f32,
    side: f32,
    path: Vec<Point>,
}

impl<'a> Router<'a> {
    fn new(cards: &'a [BoardCard], layout: &'a Layout, wire: &'a Wire, slot: usize) -> Self {
        let lane = LANES[(wire.to + slot) % LANES.len()];
        let from = &cards[wire.from];

        Self {
            cards,
            layout,
            wire,
            slot,
            lane,
            side: SIBLING_GAP / 2.0 + lane * LANE_BESIDE_CARDS,
            path: vec![[from.right(), from.at[1] + wire.start_y]],
        }
    }

    fn route(mut self, incoming: usize) -> Vec<Point> {
        let way_down = self.leave();
        let goal = self.wire.to;
        let goal_middle = self.cards[goal].middle();

        for &passed in &way_down[..way_down.len() - 1] {
            let card = &self.cards[passed];
            let is_left = goal_middle < card.middle();
            let x = if is_left { card.at[0] - self.side } else { card.right() + self.side };
            self.go(x, self.above(passed));
        }

        let end = self.landing(incoming);
        self.go(end, self.above(goal));
        self.path.push([end, self.cards[goal].at[1]]);

        corners(self.path)
    }

    fn leave(&mut self) -> Vec<usize> {
        let Wire { from, to, .. } = *self.wire;
        let way_to_goal = self.chain(to, None);
        let start_y = self.path[0][1];
        let beside_card = self.cards[from].right() + self.side;
        let above_goal = &way_to_goal[..way_to_goal.len() - 1];

        if let Some(at) = above_goal.iter().position(|&card| card == from) {
            self.go(beside_card, start_y);

            return way_to_goal[at + 1..].to_vec();
        }

        let (from_row, to_row) = (self.layout.row_of[from], self.layout.row_of[to]);

        if to_row > from_row {
            self.go(self.layout.tree_rights[from] + self.side, start_y);

            for row in from_row + 1..to_row {
                self.cross_row(row, row);
            }

            return way_to_goal;
        }

        self.go(beside_card, start_y);
        let top = self.climb(&way_to_goal);

        for row in (to_row + 1..=from_row).rev() {
            self.cross_row(row - 1, row);
        }

        if to_row < from_row { way_to_goal } else { self.chain(to, self.layout.parents[top]) }
    }

    fn climb(&mut self, way_to_goal: &[usize]) -> usize {
        let goal = self.wire.to;
        let mut at = self.wire.from;

        while let Some(parent) = self.layout.parents[at]
            .filter(|parent| goal == *parent || !way_to_goal.contains(parent))
        {
            self.go(self.cards[parent].right() + self.side, self.above(at));
            at = parent;
        }

        at
    }

    fn cross_row(&mut self, crossed: usize, below: usize) {
        let goal_middle = self.cards[self.wire.to].middle();
        let y = self.layout.rows[below].top - LEVEL_GAP / 2.0 + self.lane;

        self.go(self.crossing(crossed, goal_middle) + self.lane, y);
    }

    fn crossing(&self, row: usize, x: f32) -> f32 {
        let distance = |crossing: &f32| (crossing - x).abs();
        let crossings = self.layout.rows[row].crossings.iter().copied();

        crossings.min_by(|a, b| distance(a).total_cmp(&distance(b))).unwrap_or(x)
    }

    fn chain(&self, card: usize, above: Option<usize>) -> Vec<usize> {
        let upwards = std::iter::successors(Some(card), |&card| self.layout.parents[card]);
        let mut chain: Vec<usize> = upwards.take_while(|&card| Some(card) != above).collect();
        chain.reverse();

        chain
    }

    fn landing(&self, incoming: usize) -> f32 {
        let goal = &self.cards[self.wire.to];
        let spacing = ((goal.size[0] - ROUNDED_CORNERS) / incoming as f32).min(MAX_ARROW_GAP);
        let direction = if self.slot.is_multiple_of(2) { -1.0 } else { 1.0 };

        goal.middle() + direction * self.slot.div_ceil(2) as f32 * spacing
    }

    fn above(&self, card: usize) -> f32 {
        self.cards[card].at[1] - LEVEL_GAP / 2.0 + self.lane
    }

    fn go(&mut self, x: f32, y: f32) {
        let last_x = self.path[self.path.len() - 1][0];
        self.path.extend([[last_x, y], [x, y]]);
    }
}

fn corners(path: Vec<Point>) -> Vec<Point> {
    let mut turns: Vec<Point> = vec![];

    for point in path {
        if turns.last() == Some(&point) {
            continue;
        }

        if let [.., before, last] = turns[..]
            && is_straight(before, last, point)
        {
            turns.pop();
        }

        turns.push(point);
    }

    turns
}

fn is_straight(first: Point, second: Point, third: Point) -> bool {
    (0..2).any(|axis| first[axis] == second[axis] && second[axis] == third[axis])
}
