use super::model::BoardCard;
use super::style::{LEVEL_GAP, SIBLING_GAP, TREE_GAP};

const WIDTH_TO_HEIGHT: f32 = 1.6;

pub struct TreeRow {
    pub top: f32,
    pub crossings: Vec<f32>,
}

pub struct Layout {
    pub parents: Vec<Option<usize>>,
    pub tree_rights: Vec<f32>,
    pub row_of: Vec<usize>,
    pub rows: Vec<TreeRow>,
}

struct Trees {
    roots: Vec<usize>,
    children: Vec<Vec<usize>>,
    widths: Vec<f32>,
    children_widths: Vec<f32>,
}

struct RootRow {
    roots: Vec<usize>,
    width: f32,
}

impl Layout {
    pub fn new(parents: Vec<Option<usize>>) -> Self {
        let count = parents.len();

        Self { parents, tree_rights: vec![0.0; count], row_of: vec![0; count], rows: vec![] }
    }

    pub fn place(
        &mut self,
        cards: &mut [BoardCard],
        order: &[usize],
        top: f32,
        min_width: f32,
    ) -> f32 {
        let trees = Trees::new(cards, order, &self.parents);
        let mut bottom = top;

        for (at, row) in trees.rows(row_width(cards, order, min_width)).into_iter().enumerate() {
            let row_top = if at == 0 { top } else { bottom + TREE_GAP };
            bottom = bottom.max(self.place_row(cards, &trees, &row, row_top));
        }

        bottom
    }

    fn place_row(
        &mut self,
        cards: &mut [BoardCard],
        trees: &Trees,
        row: &RootRow,
        top: f32,
    ) -> f32 {
        let mut left = -row.width / 2.0;
        let mut crossings = vec![left - TREE_GAP / 2.0];
        let mut bottom = top;
        let id = self.rows.len();

        for &root in &row.roots {
            bottom = bottom.max(self.place_tree(cards, trees, root, id, [left, top]));
            left += trees.widths[root] + TREE_GAP;
            crossings.push(left - TREE_GAP / 2.0);
        }

        self.rows.push(TreeRow { top, crossings });

        bottom
    }

    fn place_tree(
        &mut self,
        cards: &mut [BoardCard],
        trees: &Trees,
        id: usize,
        row: usize,
        [left, top]: [f32; 2],
    ) -> f32 {
        let width = trees.widths[id];
        let card = &mut cards[id];
        card.at = [left + (width - card.size[0]) / 2.0, top];
        self.tree_rights[id] = left + width;
        self.row_of[id] = row;

        let own_bottom = card.bottom();
        let mut child_left = left + (width - trees.children_widths[id]) / 2.0;
        let mut bottom = own_bottom;

        for &child in &trees.children[id] {
            let corner = [child_left, own_bottom + LEVEL_GAP];
            bottom = bottom.max(self.place_tree(cards, trees, child, row, corner));
            child_left += trees.widths[child] + SIBLING_GAP;
        }

        bottom
    }
}

impl Trees {
    fn new(cards: &[BoardCard], order: &[usize], parents: &[Option<usize>]) -> Self {
        let mut trees = Self {
            roots: vec![],
            children: vec![vec![]; cards.len()],
            widths: vec![0.0; cards.len()],
            children_widths: vec![0.0; cards.len()],
        };

        for &card in order {
            match parents[card] {
                Some(parent) => trees.children[parent].push(card),
                None => trees.roots.push(card),
            }
        }

        for &card in order.iter().rev() {
            let children = trees.children[card].iter();
            let with_gaps: f32 = children.map(|&child| trees.widths[child] + SIBLING_GAP).sum();
            trees.children_widths[card] = with_gaps - SIBLING_GAP;
            trees.widths[card] = trees.children_widths[card].max(cards[card].size[0]);
        }

        trees
    }

    fn rows(&self, preferred_width: f32) -> Vec<RootRow> {
        let widest_tree = self.roots.iter().map(|&root| self.widths[root]).fold(0.0, f32::max);
        let max_width = preferred_width.max(widest_tree);
        let mut rows: Vec<RootRow> = vec![];

        for &root in &self.roots {
            let width = self.widths[root];

            match rows.last_mut() {
                Some(row) if row.width + TREE_GAP + width <= max_width => {
                    row.width += TREE_GAP + width;
                    row.roots.push(root);
                }
                _ => rows.push(RootRow { roots: vec![root], width }),
            }
        }

        rows
    }
}

fn row_width(cards: &[BoardCard], order: &[usize], min_width: f32) -> f32 {
    let spaces = order.iter().map(|&card| {
        let [width, height] = cards[card].size;

        (width + SIBLING_GAP) * (height + LEVEL_GAP)
    });
    let area: f32 = spaces.sum();

    (area * WIDTH_TO_HEIGHT).sqrt().max(min_width)
}
