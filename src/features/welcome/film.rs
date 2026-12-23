use std::cell::RefCell;

use rune::{Player, Waker};

use crate::shared::shipped::shipped;

const FOLDER: &str = "film";
const SOURCE: &str = "assets/film";
const FILE: &str = "film.mp4";

#[derive(Default)]
pub struct Film {
    player: RefCell<Option<Player>>,
}

impl Film {
    pub fn play(&self, waker: Option<&Waker>) -> Player {
        self.player.borrow_mut().get_or_insert_with(|| start(waker)).clone()
    }

    pub fn stop(&self) {
        self.player.take();
    }
}

fn start(waker: Option<&Waker>) -> Player {
    let player = Player::video_only(shipped(FOLDER, SOURCE).join(FILE));
    player.set_looping(true);

    if let Some(waker) = waker {
        player.set_waker(waker.clone());
    }

    player.play();

    player
}
