use std::ops::Range;
use std::path::PathBuf;

use crate::shared::graph::{LinkKind, TokenClass};

const EMPTY_BOUNDS: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

pub type Point = [f32; 2];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    Function,
    Entry,
    Data,
    Unused,
}

#[derive(Clone, Copy)]
pub enum Mark {
    Token(TokenClass),
    Link(LinkKind, usize),
}

#[derive(Default)]
pub struct Styled {
    pub text: String,
    pub marks: Vec<(Range<usize>, Mark)>,
}

pub struct Chunk {
    pub y: f32,
    pub numbers: String,
    pub code: Styled,
}

pub struct Pin {
    pub right: f32,
    pub y: f32,
    pub kind: LinkKind,
    pub to: usize,
}

pub struct OtherFile {
    pub path: PathBuf,
    pub label: String,
}

pub struct BoardCard {
    pub title: String,
    pub run_number: Option<usize>,
    pub look: Look,
    pub tags: String,
    pub line: usize,
    pub params: Vec<Styled>,
    pub returns: Option<Styled>,
    pub body_top: f32,
    pub chunks: Vec<Chunk>,
    pub pins: Vec<Pin>,
    pub other_file: Option<OtherFile>,
    pub size: Point,
    pub at: Point,
}

impl BoardCard {
    pub fn right(&self) -> f32 {
        self.at[0] + self.size[0]
    }

    pub fn bottom(&self) -> f32 {
        self.at[1] + self.size[1]
    }

    pub fn middle(&self) -> f32 {
        self.at[0] + self.size[0] / 2.0
    }
}

pub struct Wire {
    pub from: usize,
    pub to: usize,
    pub kind: LinkKind,
    pub start_y: f32,
    pub is_in_tree: bool,
    pub path: Vec<Point>,
}

#[derive(Default)]
pub struct Board {
    pub cards: Vec<BoardCard>,
    pub order: Vec<usize>,
    pub wires: Vec<Wire>,
    pub note: String,
}

impl Board {
    pub fn bounds(&self) -> [f32; 4] {
        let corners = self.cards.iter().flat_map(|card| [card.at, [card.right(), card.bottom()]]);
        let bends = self.wires.iter().flat_map(|wire| wire.path.iter().copied());
        let mut points = corners.chain(bends);
        let Some(first) = points.next() else { return EMPTY_BOUNDS };
        let ([left, top], [right, bottom]) = points.fold((first, first), |(low, high), point| {
            (
                [low[0].min(point[0]), low[1].min(point[1])],
                [high[0].max(point[0]), high[1].max(point[1])],
            )
        });

        [left, top, right - left, bottom - top]
    }
}
