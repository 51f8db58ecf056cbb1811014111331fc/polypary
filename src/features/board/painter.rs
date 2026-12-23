use std::collections::HashMap;

use rune::tok::TextStyle;

use super::model::{Mark, Styled};
use super::style::{CODE, text_width};
use crate::features::reading::Analysis;
use crate::shared::graph::Link;
use crate::shared::lines::Span;

const TAB: &str = "  ";
const MEASURED_LETTERS: usize = 100;

#[derive(Clone, Copy, PartialEq)]
pub enum Breaks {
    Keep,
    Join,
}

pub struct Painter<'a> {
    text: &'a str,
    marks: Vec<(Span, Mark)>,
    letter_width: f32,
}

impl<'a> Painter<'a> {
    pub fn new(analysis: &'a Analysis, links: &[Link]) -> Self {
        let linked: HashMap<usize, &Link> =
            links.iter().map(|link| (link.at.start, link)).collect();
        let link_marks =
            linked.values().map(|link| (link.at.clone(), Mark::Link(link.kind, link.to)));
        let plain_tokens = analysis.tokens.iter().filter(|(at, _)| !linked.contains_key(&at.start));
        let token_marks = plain_tokens.map(|(at, class)| (at.clone(), Mark::Token(*class)));
        let mut marks: Vec<(Span, Mark)> = link_marks.chain(token_marks).collect();
        marks.sort_by_key(|(at, _)| at.start);

        let sample = "0".repeat(MEASURED_LETTERS);
        let letter_width = text_width(&sample, CODE) / MEASURED_LETTERS as f32;

        Self { text: &analysis.text, marks, letter_width }
    }

    pub fn joined(&self, span: &Span) -> Styled {
        let mut styled = Styled::default();
        self.paint(&mut styled, span.clone(), Breaks::Join);

        styled
    }

    pub fn paint(&self, styled: &mut Styled, span: Span, breaks: Breaks) {
        let first = self.marks.partition_point(|(place, _)| place.end <= span.start);
        let mut at = span.start;

        for (place, mark) in
            self.marks[first..].iter().take_while(|(place, _)| place.start < span.end)
        {
            let (from, to) = (place.start.max(at), place.end.min(span.end));

            if from >= to {
                continue;
            }

            self.copy(styled, at..from, breaks);
            let start = styled.text.len();
            self.copy(styled, from..to, breaks);
            styled.marks.push((start..styled.text.len(), *mark));
            at = to;
        }

        self.copy(styled, at..span.end, breaks);
    }

    fn copy(&self, styled: &mut Styled, span: Span, breaks: Breaks) {
        let joins = breaks == Breaks::Join;

        for letter in self.text[span].chars() {
            match letter {
                '\t' => styled.text.push_str(TAB),
                '\r' => {}
                '\n' if joins => styled.text.push(' '),
                space if joins && space.is_whitespace() && styled.text.ends_with(' ') => {}
                letter => styled.text.push(letter),
            }
        }
    }

    pub fn width(&self, line: &str, style: TextStyle) -> f32 {
        if line.is_ascii() {
            return line.len() as f32 * self.letter_width * style.size / CODE.size;
        }

        text_width(line, style)
    }
}
