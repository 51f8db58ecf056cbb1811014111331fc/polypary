#[cfg(test)]
mod tests;
mod worker;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use rune::Waker;

use crate::features::board::Board;

const STACK_FOR_DEEP_CODE: usize = 64 << 20;

pub struct Loaded {
    pub path: PathBuf,
    pub result: Result<Board, String>,
    pub is_final: bool,
    ticket: usize,
}

pub struct Loader {
    ticket: Arc<AtomicUsize>,
    outbox: Sender<Loaded>,
    inbox: Receiver<Loaded>,
}

impl Default for Loader {
    fn default() -> Self {
        let (outbox, inbox) = channel();

        Self { ticket: Arc::default(), outbox, inbox }
    }
}

impl Loader {
    pub fn follow(&self, path: &Path, waker: Option<Waker>) -> Result<(), String> {
        let job = Job {
            path: path.to_owned(),
            ticket: self.stop(),
            latest_ticket: self.ticket.clone(),
            outbox: self.outbox.clone(),
            waker,
        };
        let thread = std::thread::Builder::new().stack_size(STACK_FOR_DEEP_CODE);
        let started = thread.spawn(move || worker::follow(&job));

        started.map(drop).map_err(|error| error.to_string())
    }

    pub fn stop(&self) -> usize {
        self.ticket.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn newest(&self) -> Option<Loaded> {
        let ticket = self.ticket.load(Ordering::Relaxed);

        self.inbox.try_iter().filter(|loaded| loaded.ticket == ticket).last()
    }
}

struct Job {
    path: PathBuf,
    ticket: usize,
    latest_ticket: Arc<AtomicUsize>,
    outbox: Sender<Loaded>,
    waker: Option<Waker>,
}

impl Job {
    fn is_wanted(&self) -> bool {
        self.latest_ticket.load(Ordering::Relaxed) == self.ticket
    }

    fn deliver(&self, result: Result<Board, String>, is_final: bool) {
        let path = self.path.clone();
        let _ = self.outbox.send(Loaded { path, result, is_final, ticket: self.ticket });

        if let Some(wake) = &self.waker {
            wake();
        }
    }
}
