use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use rune_update::machine::Target;
use rune_update::platform::{LastApplyFailure, Platform, Report};

const CANCELLED: &str = "Download cancelled";

#[derive(Default)]
pub struct Consent {
    is_given: AtomicBool,
    found: Mutex<Option<String>>,
}

impl Consent {
    pub fn give(&self) {
        self.is_given.store(true, Ordering::Release);
    }

    pub fn take_back(&self) {
        self.is_given.store(false, Ordering::Release);
    }

    pub fn is_given(&self) -> bool {
        self.is_given.load(Ordering::Acquire)
    }

    pub fn found(&self) -> Option<String> {
        self.found.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn remember(&self, found: Option<String>) {
        *self.found.lock().unwrap_or_else(PoisonError::into_inner) = found;
    }
}

pub struct AskFirst<P> {
    updater: P,
    consent: Arc<Consent>,
}

impl<P> AskFirst<P> {
    pub fn new(updater: P, consent: Arc<Consent>) -> Self {
        Self { updater, consent }
    }
}

impl<P: Platform> Platform for AskFirst<P> {
    fn check(&self) -> Result<Option<Target>, String> {
        let target = self.updater.check()?;
        let Some(Target::Restart(version)) = &target else {
            self.consent.remember(None);

            return Ok(target);
        };

        self.consent.remember(Some(version.clone()));

        Ok(target.filter(|_| self.consent.is_given()))
    }

    fn version(&self) -> &str {
        self.updater.version()
    }

    fn stage(&self, report: Report<'_>) -> Result<(), String> {
        if !self.consent.is_given() {
            return Err(CANCELLED.into());
        }

        self.updater.stage(report)
    }

    fn install(&self) -> Result<(), String> {
        self.updater.install()
    }

    fn install_with_click_epoch_us(&self, clicked_at: Option<u64>) -> Result<(), String> {
        self.updater.install_with_click_epoch_us(clicked_at)
    }

    fn relaunches(&self) -> bool {
        self.updater.relaunches()
    }

    fn supports_install_on_quit(&self) -> bool {
        self.updater.supports_install_on_quit()
    }

    fn installs_on_quit(&self) -> bool {
        self.updater.installs_on_quit()
    }

    fn install_on_quit(&self) {
        self.updater.install_on_quit();
    }

    fn external(&self) -> bool {
        self.updater.external()
    }

    fn external_install(&self, url: &str) -> Result<(), String> {
        self.updater.external_install(url)
    }

    fn external_install_system(&self, url: &str) -> Result<(), String> {
        self.updater.external_install_system(url)
    }

    fn fallback_download_url(&self) -> Option<String> {
        self.updater.fallback_download_url()
    }

    fn has_staged(&self) -> bool {
        self.updater.has_staged()
    }

    fn take_last_error(&self) -> Option<String> {
        self.updater.take_last_error()
    }

    fn peek_last_apply_failure(&self) -> Option<LastApplyFailure> {
        self.updater.peek_last_apply_failure()
    }

    fn clear_last_apply_failure(&self) {
        self.updater.clear_last_apply_failure();
    }

    fn take_last_apply_failure(&self) -> Option<LastApplyFailure> {
        self.updater.take_last_apply_failure()
    }

    fn pending_version_digest(&self) -> Option<(String, Option<String>)> {
        self.updater.pending_version_digest()
    }

    fn staged_digest(&self) -> Option<String> {
        self.updater.staged_digest()
    }

    fn is_install_intact(&self) -> bool {
        self.updater.is_install_intact()
    }

    fn stage_allows_external_fallback(&self) -> bool {
        self.consent.is_given() && self.updater.stage_allows_external_fallback()
    }

    fn cancel_in_flight(&self) {
        self.updater.cancel_in_flight();
    }
}
