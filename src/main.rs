mod app;
mod features;
mod shared;

fn main() {
    rune_update::apply::run_if_asked(|| None);
    rune::handoff::init();
    app::run();
}
