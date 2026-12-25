mod consent;
mod dialog;
#[cfg(test)]
mod tests;
mod view;

use std::sync::Arc;
use std::time::Duration;

use rune::{Tx, Waker};
use rune_update::config::UpdaterConfig;
use rune_update::engine::UpdateEngine;
use rune_update::feed::GitHubReleasesFeed;
use rune_update::hooks::DefaultHooks;
use rune_update::machine::View;
use rune_update::macos::receipt::default_updates_dir;
use rune_update::macos::{MacPlatform, MacUpdateConfig};
use rune_update::platform::{Platform, StageStep};
use rune_update::service::{Answer, Progress, QuitDecision, Ticket, UpdaterService};
use rune_update::store::{FileUpdateStore, UpdateStore};
use rune_update::transport::UreqTransport;
use rune_update::trust::TrustPolicy;

use crate::app::NAME;

use consent::{AskFirst, Consent};

pub use dialog::restart_dialog;
pub use view::{Opens, update_button};

const BUNDLE_ID: &str = "dev.polypary.app";
const OWNER: &str = "sandcurl";
const REPOSITORY: &str = "polypary";
const STORE: &str = "updater-store.json";
/// The updater checks once after launch, and a pause of zero means it never checks again.
const PAUSE_BETWEEN_CHECKS: Duration = Duration::ZERO;
const RING_REDRAW_PAUSE: Duration = Duration::from_millis(200);
const PUBLIC_KEY: [u8; 32] = [
    0xce, 0x6a, 0x7e, 0xa4, 0xa3, 0xfd, 0x27, 0x79, 0x47, 0x0b, 0xc0, 0xd9, 0xf3, 0x6e, 0x3f, 0xac,
    0x2b, 0xa0, 0xb9, 0x8a, 0x67, 0x07, 0xda, 0x77, 0x32, 0x43, 0x08, 0x68, 0xcf, 0xde, 0x57, 0x83,
];

#[derive(Default)]
pub struct Updates {
    service: Option<UpdaterService>,
    engine: Option<Arc<UpdateEngine>>,
    consent: Arc<Consent>,
    download: Option<Ticket>,
    was_cancelled: bool,
    restart: Option<Ticket>,
    offered: Option<String>,
    is_pointed_at: bool,
}

impl Updates {
    pub fn start(&mut self, waker: Waker) {
        let config = config();
        let store = Arc::new(FileUpdateStore::new(default_updates_dir(BUNDLE_ID).join(STORE)));
        let engine = engine(config.clone(), store.clone());
        let platform = platform(config.clone(), engine.clone(), self.consent.clone());

        self.engine = Some(engine);

        self.service = Some(UpdaterService::start(
            &config,
            Box::new(platform),
            Some(store),
            None,
            Some(Arc::new(|_, reply| reply(QuitDecision::Approved))),
            Some(waker),
        ));
    }

    pub fn poll(&mut self, tx: &mut Tx) -> Result<bool, String> {
        let Some(service) = &mut self.service else { return Ok(false) };
        let downloaded = service.snapshot().progress;
        let has_news = service.poll() || service.snapshot().progress != downloaded;

        if matches!(service.snapshot().state, View::Downloading(_)) {
            tx.wake_after(RING_REDRAW_PAUSE);
        }

        if service.take_handoff_quit() {
            tx.quit();
        }

        let downloaded = self.download.and_then(|ticket| service.take_answer(ticket));

        if let Some(Answer::Checked(result)) = downloaded {
            self.download = None;
            let was_cancelled = std::mem::take(&mut self.was_cancelled);

            match result {
                View::Ready(_) => self.consent.give(),
                _ if was_cancelled && self.consent.is_given() => {
                    self.download = Some(service.check());
                }
                View::Error(error) if !was_cancelled => {
                    self.consent.take_back();

                    return Err(format!("Can't download the update: {error}"));
                }
                _ => {}
            }
        }

        let answer = self.restart.and_then(|ticket| service.take_answer(ticket));

        if let Some(Answer::Installed(result)) = answer {
            self.restart = None;

            if !matches!(service.snapshot().state, View::Ready(_)) {
                self.consent.take_back();
            }

            result.map_err(|error| format!("Can't install the update: {error}"))?;
        }

        Ok(has_news)
    }

    pub fn click(&mut self, tx: &mut Tx) {
        match self.view() {
            Some(View::Ready(version)) => self.ask_to_restart(version),
            Some(View::DownloadRequired(_)) => {
                tx.instant();
                self.download();
            }
            Some(View::Downloading(_)) => {
                tx.instant();
                self.cancel();
            }
            _ => {}
        }
    }

    fn download(&mut self) {
        let Some(service) = &mut self.service else { return };

        if let View::DownloadRequired(_) = service.snapshot().state {
            return self.install();
        }

        self.is_pointed_at = false;
        self.consent.give();
        self.download = Some(service.check());
    }

    fn cancel(&mut self) {
        self.is_pointed_at = false;
        self.was_cancelled = true;
        self.consent.take_back();

        if let Some(engine) = &self.engine {
            engine.cancel_in_flight();
        }
    }

    pub fn point_at(&mut self, is_inside: bool) {
        self.is_pointed_at = is_inside;
    }

    pub fn ask_to_restart(&mut self, version: String) {
        self.offered = Some(version);
    }

    pub fn keep_running(&mut self) {
        self.offered = None;
    }

    pub fn install(&mut self) {
        self.offered = None;
        self.is_pointed_at = false;
        self.restart = self.service.as_mut().map(UpdaterService::install);
    }

    pub fn install_on_quit(&mut self) {
        if let Some(service) = &mut self.service {
            service.quitting();
            service.finish_quit();
        }
    }

    fn view(&self) -> Option<View> {
        let state = &self.service.as_ref()?.snapshot().state;

        let is_downloading = self.download.is_some() && self.consent.is_given();

        Some(shown_view(state, self.consent.found(), is_downloading))
    }

    fn downloaded(&self) -> f32 {
        downloaded_part(self.service.as_ref().and_then(|service| service.snapshot().progress))
    }
}

fn shown_view(state: &View, found: Option<String>, is_downloading: bool) -> View {
    let (View::Checking | View::UpToDate | View::Error(_) | View::Downloading(_), Some(version)) =
        (state, found)
    else {
        return state.clone();
    };

    if is_downloading { View::Downloading(version) } else { View::DownloadRequired(version) }
}

fn downloaded_part(progress: Option<Progress>) -> f32 {
    match progress {
        None => 0.0,
        Some(progress) if matches!(progress.step, StageStep::Downloading { .. }) => {
            progress.fraction().unwrap_or_default() as f32
        }
        Some(_) => 1.0,
    }
}

fn config() -> UpdaterConfig {
    UpdaterConfig {
        bundle_id: BUNDLE_ID.into(),
        check_interval: PAUSE_BETWEEN_CHECKS,
        install_on_quit: true,
        trust: TrustPolicy { ed25519_public_keys: vec![PUBLIC_KEY], ..TrustPolicy::default() },
        ..UpdaterConfig::new(NAME, env!("CARGO_PKG_VERSION"))
    }
}

fn engine(config: UpdaterConfig, store: Arc<dyn UpdateStore>) -> Arc<UpdateEngine> {
    let feed = Arc::new(GitHubReleasesFeed::latest_download(OWNER, REPOSITORY));

    Arc::new(UpdateEngine::new(config, feed, Arc::new(UreqTransport::new()), store))
}

fn platform(
    config: UpdaterConfig,
    engine: Arc<UpdateEngine>,
    consent: Arc<Consent>,
) -> impl FnOnce() -> Option<Arc<dyn Platform>> {
    move || {
        let program = std::env::current_exe().ok()?;
        let mac = MacUpdateConfig::default();
        let platform =
            MacPlatform::with_engine(&program, config, mac, engine, Arc::new(DefaultHooks))?;

        Some(Arc::new(AskFirst::new(platform, consent)))
    }
}
