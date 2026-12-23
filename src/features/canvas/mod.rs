mod card;
mod code;
mod colors;
mod graph;
mod legend;
mod lines;
mod state;
#[cfg(test)]
mod tests;
mod view;

pub use state::{Canvas, Drawing};
pub use view::board_view;

const FIT_PADDING: f32 = 40.0;
const MIN_ZOOM: f32 = 0.02;
const MAX_ZOOM: f32 = 2.0;
