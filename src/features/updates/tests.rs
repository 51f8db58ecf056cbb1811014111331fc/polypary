use std::sync::Arc;

use rune_update::machine::{Target, View};
use rune_update::platform::{Platform, Report, StageStep};
use rune_update::service::Progress;

use super::Updates;
use super::consent::{AskFirst, Consent};
use super::dialog::restart_dialog;
use super::view::{Opens, button_or_status, label};
use super::{config, downloaded_part, shown_view};
use crate::app::App;

const VERSION: &str = "0.2.0";
const DOWNLOADING: StageStep = StageStep::Downloading { delta: false };

#[test]
fn updates_are_checked_once_per_launch() {
    let config = config();

    assert!(config.auto_check);
    assert!(!config.initial_delay.is_zero());
    assert!(config.check_interval.is_zero());
}

#[test]
fn the_button_says_what_a_click_does() {
    assert_eq!(
        label(&View::Ready(VERSION.into()), 1.0).unwrap(),
        "Update 0.2.0 downloaded. Click to restart and install."
    );
    assert_eq!(
        label(&View::DownloadRequired(VERSION.into()), 0.0).unwrap(),
        "Update 0.2.0 is available. Click to download."
    );
}

#[test]
fn the_button_says_how_much_is_downloaded() {
    let label = label(&View::Downloading(VERSION.into()), 0.426);

    assert_eq!(label.unwrap(), "Downloading update (43%). Click to cancel.");
}

#[test]
fn restarting_keeps_the_place_of_the_version() {
    assert!(shows_something(&View::Installing(VERSION.into())));
}

#[test]
fn an_install_closes_the_button_again() {
    let mut app = App::default();
    app.updates.point_at(true);

    app.updates.install();

    assert!(!app.updates.is_pointed_at);
}

#[test]
fn without_an_update_there_is_no_button() {
    for view in [View::Idle, View::Checking, View::UpToDate, View::Error("offline".into())] {
        assert!(!shows_something(&view));
    }
}

#[test]
fn the_ring_shows_the_downloaded_part() {
    assert_eq!(downloaded_part(None), 0.0);
    assert_eq!(downloaded_part(Some(progress(DOWNLOADING, 25, 100))), 0.25);
}

#[test]
fn the_ring_stays_full_while_the_update_is_unpacked() {
    assert_eq!(downloaded_part(Some(progress(StageStep::Unpacking, 0, 100))), 1.0);
}

#[test]
fn a_restart_is_asked_about_until_it_is_answered() {
    let mut app = App::default();
    assert!(!shows_dialog(&app));

    app.updates.ask_to_restart(VERSION.into());
    assert!(shows_dialog(&app));

    app.updates.keep_running();
    assert!(!shows_dialog(&app));
}

#[test]
fn the_dialog_closes_when_the_update_is_installed() {
    let mut app = App::default();
    app.updates.ask_to_restart(VERSION.into());

    app.updates.install();

    assert!(!shows_dialog(&app));
}

#[test]
fn nothing_is_downloaded_before_the_user_agrees() {
    let consent = Arc::new(Consent::default());
    let updater = AskFirst::new(Release(Some(Target::Restart(VERSION.into()))), consent.clone());

    assert_eq!(updater.check(), Ok(None));
    assert_eq!(consent.found().as_deref(), Some(VERSION));

    consent.give();
    assert_eq!(updater.check(), Ok(Some(Target::Restart(VERSION.into()))));
}

#[test]
fn an_update_that_is_gone_is_no_longer_offered() {
    let consent = Arc::new(Consent::default());
    let _ = AskFirst::new(Release(Some(Target::Restart(VERSION.into()))), consent.clone()).check();
    let _ = AskFirst::new(Release(None), consent.clone()).check();

    assert_eq!(consent.found(), None);
}

#[test]
fn a_cancelled_download_stays_cancelled() {
    let consent = Arc::new(Consent::default());
    let updater = AskFirst::new(Release(Some(Target::Restart(VERSION.into()))), consent.clone());
    consent.give();
    assert!(updater.stage(&|_, _, _| {}).is_ok());
    assert!(updater.stage_allows_external_fallback());

    consent.take_back();

    assert!(updater.stage(&|_, _, _| {}).is_err());
    assert!(!updater.stage_allows_external_fallback());
}

#[test]
fn a_cancelled_download_is_offered_again_at_once() {
    let state = View::Downloading(VERSION.into());
    let found = || Some(VERSION.to_owned());

    assert_eq!(shown_view(&state, found(), true), state);
    assert_eq!(shown_view(&state, found(), false), View::DownloadRequired(VERSION.into()));
}

#[test]
fn a_download_in_the_browser_needs_no_second_question() {
    let manual = Target::External { version: VERSION.into(), url: String::new() };
    let updater = AskFirst::new(Release(Some(manual.clone())), Arc::default());

    assert_eq!(updater.check(), Ok(Some(manual)));
}

#[test]
fn a_found_update_is_offered_until_the_user_agrees() {
    let found = || Some(VERSION.to_owned());

    for state in [View::UpToDate, View::Checking, View::Error("offline".into())] {
        assert_eq!(shown_view(&state, found(), false), View::DownloadRequired(VERSION.into()));
    }

    for state in [View::UpToDate, View::Checking, View::Error("cancelled".into())] {
        assert_eq!(shown_view(&state, found(), true), View::Downloading(VERSION.into()));
    }

    assert_eq!(
        shown_view(&View::Ready(VERSION.into()), found(), true),
        View::Ready(VERSION.into())
    );
    assert_eq!(shown_view(&View::UpToDate, None, false), View::UpToDate);
}

struct Release(Option<Target>);

impl Platform for Release {
    fn version(&self) -> &str {
        "0.1.0"
    }

    fn check(&self) -> Result<Option<Target>, String> {
        Ok(self.0.clone())
    }

    fn stage(&self, _: Report<'_>) -> Result<(), String> {
        Ok(())
    }

    fn install(&self) -> Result<(), String> {
        Ok(())
    }
}

fn shows_something(view: &View) -> bool {
    button_or_status(view, &Updates::default(), Opens::Right, rune_theme_opencode::kit(true))
        .is_some()
}

fn shows_dialog(app: &App) -> bool {
    let mut overlays = Vec::new();
    restart_dialog(app, rune_theme_opencode::kit(true), &mut overlays);

    !overlays.is_empty()
}

fn progress(step: StageStep, downloaded: u64, total: u64) -> Progress {
    Progress { step, downloaded, total }
}
