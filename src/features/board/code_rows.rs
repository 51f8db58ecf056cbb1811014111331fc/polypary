use super::card::CardMaker;
use super::model::{Chunk, Pin, Styled};
use super::painter::Breaks;
use super::pins::pin_row;
use super::style::{CHUNK_GAP, CODE, PADDING, ROW};
use crate::shared::graph::Link;
use crate::shared::lines::{Span, line_of};

const INDENT: [char; 2] = [' ', '\t'];

pub struct CodeRows {
    pub chunks: Vec<Chunk>,
    pub pins: Vec<Pin>,
    pub width: f32,
    pub bottom: f32,
    middles: Vec<(usize, f32)>,
}

impl CodeRows {
    pub fn new(maker: &CardMaker, body: &[Span], links: &[&Link], top: f32) -> Self {
        let mut rows = Self {
            chunks: vec![],
            pins: vec![],
            width: 0.0,
            bottom: top + PADDING,
            middles: vec![],
        };

        for span in body {
            rows.add_span(maker, span, links);
        }

        rows
    }

    pub fn middle_of(&self, line: usize) -> Option<f32> {
        self.middles.iter().find(|(shown, _)| *shown == line).map(|(_, middle)| *middle)
    }

    fn add_span(&mut self, maker: &CardMaker, span: &Span, links: &[&Link]) {
        let raw = &maker.analysis.text[span.clone()];

        if raw.trim().is_empty() {
            return;
        }

        let start = span.end - raw.trim_start().len();
        let end = span.start + raw.trim_end().len();
        let first = line_of(&maker.line_starts, start);
        let last = line_of(&maker.line_starts, end - 1);
        let indent = indent_of(&maker.analysis.text[maker.line_starts[first]..]);

        for line in first..=last {
            let whole = maker.line_span(line);
            let line_end = whole.end.min(end);
            let own_indent = indent_of(&maker.analysis.text[whole.start..line_end]);
            let from = if line == first { start } else { whole.start + indent.min(own_indent) };

            self.add_line(maker, line, from..line_end, links);
        }
    }

    fn add_line(&mut self, maker: &CardMaker, line: usize, span: Span, links: &[&Link]) {
        let middle = self.start_line(line) + ROW / 2.0;
        let chunk = self.chunks.last_mut().unwrap();
        let text_start = chunk.code.text.len();
        maker.painter.paint(&mut chunk.code, span.clone(), Breaks::Keep);

        let code_width = maker.painter.width(&chunk.code.text[text_start..], CODE);
        let here = links.iter().copied().filter(|link| span.contains(&link.at.start));
        let row = pin_row(here, &maker.run_numbers, middle);
        self.pins.extend(row.pins);
        self.width = self.width.max(code_width + row.width);
        self.middles.push((line, middle));
        self.bottom += ROW;
    }

    fn start_line(&mut self, line: usize) -> f32 {
        let skips_lines = self.middles.last().is_some_and(|(last, _)| line > last + 1);

        if skips_lines {
            self.bottom += CHUNK_GAP;
        }

        if skips_lines || self.chunks.is_empty() {
            self.chunks.push(Chunk {
                y: self.bottom,
                numbers: String::new(),
                code: Styled::default(),
            });
        }

        let chunk = self.chunks.last_mut().unwrap();

        if !chunk.numbers.is_empty() {
            chunk.numbers.push('\n');
            chunk.code.text.push('\n');
        }

        chunk.numbers += &format!("{:>4}", line + 1);

        self.bottom
    }
}

fn indent_of(text: &str) -> usize {
    text.len() - text.trim_start_matches(INDENT).len()
}
