use std::path::Path;

use super::code_rows::CodeRows;
use super::model::{BoardCard, Look, OtherFile, Pin, Styled, Wire};
use super::painter::Painter;
use super::pins::pin_row;
use super::run_order::Order;
use super::style::{
    CARD_EDGE, HEADER, HEADER_GAP, LINE_NUMBERS, MAX_PARAM, MAX_RETURNS, OTHER_FILE_ROW, PADDING,
    SIGNATURE, SIGNATURE_PADDING, SIGNATURE_ROW, SMALL, TITLE, number_width, text_width,
};
use crate::features::reading::Analysis;
use crate::shared::graph::{Card, Link, LinkKind};
use crate::shared::language::Language;
use crate::shared::lines::{Span, line_of, line_starts};

const SIGNATURE_MIDDLE: f32 = HEADER + SIGNATURE_PADDING + SIGNATURE_ROW / 2.0;
const MIN_WIDTH: f32 = 230.0;
const CODE_EDGE: f32 = 24.0;
const TAGS_TO_LINE: f32 = 24.0;
const FILE_LABEL_TO_LINE: f32 = 32.0;
const FILE_LINE_TO_EDGE: f32 = 30.0;
const PARAMS_TO_RETURNS: f32 = 40.0;
const RETURNS_ARROW: f32 = 16.0;
const TAG_JOINER: &str = " · ";
const ASYNC: &str = "async";
const NOT_CALLED: &str = "not called here";
const NOT_USED: &str = "not used here";

pub struct CardMaker<'a> {
    pub analysis: &'a Analysis,
    pub painter: Painter<'a>,
    pub line_starts: Vec<usize>,
    pub run_numbers: Vec<Option<usize>>,
    calls: &'a Order,
    outgoing: Vec<Vec<&'a Link>>,
    is_linked: Vec<bool>,
}

struct Signature {
    params: Vec<Styled>,
    returns: Option<Styled>,
    pins: Vec<Pin>,
    width: f32,
    bottom: f32,
}

impl<'a> CardMaker<'a> {
    pub fn new(analysis: &'a Analysis, links: &'a [Link], calls: &'a Order) -> Self {
        let count = analysis.cards.len();
        let mut run_numbers = vec![None; count];
        let mut outgoing = vec![vec![]; count];
        let mut is_linked = vec![false; count];

        for (at, &card) in calls.order.iter().enumerate() {
            run_numbers[card] = Some(at + 1);
        }

        for link in links {
            outgoing[link.from].push(link);
            is_linked[link.to] = true;
        }

        Self {
            analysis,
            painter: Painter::new(analysis, links),
            line_starts: line_starts(&analysis.text),
            run_numbers,
            calls,
            outgoing,
            is_linked,
        }
    }

    pub fn line_span(&self, line: usize) -> Span {
        let end = self.line_starts.get(line + 1).map_or(self.analysis.text.len(), |next| next - 1);

        self.line_starts[line]..end
    }

    pub fn make(&self, id: usize) -> (BoardCard, Vec<Wire>) {
        let card = &self.analysis.cards[id];
        let pinned = self.pinned_links(id);
        let look = self.look(id);
        let tags = tags(card, look, self.analysis.language);
        let line_width = text_width(&line_label(card), SMALL);
        let other_file = self.other_file(card);
        let signature = self.signature(card, &pinned);
        let rows = CodeRows::new(self, &card.body, &pinned, signature.bottom);
        let width = [
            MIN_WIDTH,
            self.header_width(id, &tags, line_width),
            signature.width,
            LINE_NUMBERS + rows.width + CODE_EDGE,
            other_file.as_ref().map_or(0.0, |file| other_file_width(file, line_width)),
        ];
        let height = match &other_file {
            Some(_) => HEADER + OTHER_FILE_ROW,
            None if rows.chunks.is_empty() => signature.bottom,
            None => rows.bottom + PADDING,
        };
        let data_wires = self.data_wires(id, &rows);
        let pins: Vec<Pin> = signature.pins.into_iter().chain(rows.pins).collect();
        let pin_wires = pins.iter().map(|pin| Wire::unrouted(id, pin.to, pin.kind, pin.y));
        let wires = pin_wires.chain(data_wires).collect();

        let board_card = BoardCard {
            title: card.name.clone(),
            run_number: self.run_numbers[id],
            look,
            tags,
            line: card.line + 1,
            params: signature.params,
            returns: signature.returns,
            body_top: signature.bottom,
            chunks: rows.chunks,
            pins,
            other_file,
            size: [width.into_iter().fold(0.0, f32::max).ceil(), height],
            at: [0.0, 0.0],
        };

        (board_card, wires)
    }

    fn pinned_links(&self, id: usize) -> Vec<&'a Link> {
        let is_data = self.analysis.cards[id].is_data();
        let links = self.outgoing[id].iter().copied();

        links.filter(|link| is_data || link.kind != LinkKind::Data).collect()
    }

    fn other_file(&self, card: &Card) -> Option<OtherFile> {
        let path = card.other_file.clone()?;
        let label = path_from(&self.analysis.path, &path);

        Some(OtherFile { path, label })
    }

    fn look(&self, id: usize) -> Look {
        let card = &self.analysis.cards[id];
        let is_entry = self.calls.entries.contains(&id);
        let is_used = if card.is_data() { self.is_linked[id] } else { !is_entry || card.is_start };

        if !is_used && !card.is_exported {
            Look::Unused
        } else if card.is_data() {
            Look::Data
        } else if is_entry {
            Look::Entry
        } else {
            Look::Function
        }
    }

    fn signature(&self, card: &Card, pinned: &[&Link]) -> Signature {
        let params: Vec<Styled> =
            card.params.iter().map(|span| self.painter.joined(span)).collect();
        let returns = card.returns.as_ref().map(|span| self.painter.joined(span));
        let outside_body = pinned.iter().copied().filter(|link| !is_in_body(card, link));
        let row = pin_row(outside_body, &self.run_numbers, SIGNATURE_MIDDLE);

        if params.is_empty() && returns.is_none() && row.pins.is_empty() {
            return Signature { params, returns, pins: row.pins, width: 0.0, bottom: HEADER };
        }

        let width_of = |styled: &Styled| self.painter.width(&styled.text, SIGNATURE);
        let widest_param = params.iter().map(width_of).fold(0.0, f32::max).min(MAX_PARAM);
        let returns_width = returns
            .as_ref()
            .map_or(0.0, |styled| width_of(styled).min(MAX_RETURNS) + RETURNS_ARROW);
        let width =
            CARD_EDGE + widest_param + PARAMS_TO_RETURNS + returns_width + row.width + PADDING;
        let height = params.len().max(1) as f32 * SIGNATURE_ROW + 2.0 * SIGNATURE_PADDING;

        Signature { params, returns, pins: row.pins, width, bottom: HEADER + height }
    }

    fn header_width(&self, id: usize, tags: &str, line_width: f32) -> f32 {
        let number = self.run_numbers[id].map_or(0.0, |number| number_width(number) + HEADER_GAP);
        let title = text_width(&self.analysis.cards[id].name, TITLE);

        CARD_EDGE
            + number
            + title
            + HEADER_GAP
            + text_width(tags, SMALL)
            + TAGS_TO_LINE
            + line_width
            + CARD_EDGE
    }

    fn data_wires(&self, id: usize, rows: &CodeRows) -> Vec<Wire> {
        let card = &self.analysis.cards[id];
        let mut wires: Vec<Wire> = vec![];

        if card.is_data() {
            return wires;
        }

        for link in self.outgoing[id].iter().filter(|link| link.kind == LinkKind::Data) {
            if wires.iter().any(|wire| wire.to == link.to) {
                continue;
            }

            let line = line_of(&self.line_starts, link.at.start);
            let row = rows.middle_of(line).filter(|_| is_in_body(card, link));
            let start_y = row.unwrap_or(SIGNATURE_MIDDLE);
            wires.push(Wire::unrouted(id, link.to, link.kind, start_y));
        }

        wires
    }
}

fn tags(card: &Card, look: Look, language: Language) -> String {
    let unused = if card.is_data() { NOT_USED } else { NOT_CALLED };
    let tags = [
        card.data_word,
        card.is_exported.then(|| export_word(language)),
        card.is_async.then_some(ASYNC),
        (look == Look::Unused).then_some(unused),
    ];

    tags.into_iter().flatten().collect::<Vec<_>>().join(TAG_JOINER)
}

fn export_word(language: Language) -> &'static str {
    match language {
        Language::TypeScript => "export",
        Language::Go => "exported",
        Language::Rust => "pub",
        Language::Ruby => "public",
        Language::Bash => "",
    }
}

fn line_label(card: &Card) -> String {
    format!("line {}", card.line + 1)
}

fn other_file_width(file: &OtherFile, line_width: f32) -> f32 {
    let label = text_width(&file.label, SIGNATURE);

    CARD_EDGE + label + FILE_LABEL_TO_LINE + line_width + FILE_LINE_TO_EDGE
}

fn is_in_body(card: &Card, link: &Link) -> bool {
    card.body.iter().any(|span| span.contains(&link.at.start))
}

fn path_from(file: &Path, other: &Path) -> String {
    let shared_folder = file.ancestors().skip(1).find_map(|folder| other.strip_prefix(folder).ok());

    shared_folder.unwrap_or(other).to_string_lossy().into_owned()
}
