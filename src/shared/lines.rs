use std::ops::Range;

pub type Span = Range<usize>;

pub fn line_starts(text: &str) -> Vec<usize> {
    let after_breaks = text.match_indices('\n').map(|(at, _)| at + 1);

    std::iter::once(0).chain(after_breaks).collect()
}

pub fn line_of(starts: &[usize], at: usize) -> usize {
    starts.partition_point(|&start| start <= at) - 1
}
