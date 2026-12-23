use std::path::Path;
use std::time::{Duration, SystemTime};

use super::Job;
use crate::features::board::board;
use crate::features::reading::{Analysis, analyze};
use crate::features::resolving::{has_server, resolve};

const SAVE_CHECK_PAUSE: Duration = Duration::from_millis(300);
const NO_CODE: &str = "There is no code in this file";
const BY_NAME: &str = "name";
const BY_NAME_FOR_NOW: &str = "name, checking types";

pub fn follow(job: &Job) {
    let mut drawn = saved_at(&job.path);
    draw(job);

    while job.is_wanted() {
        std::thread::sleep(SAVE_CHECK_PAUSE);
        let saved = saved_at(&job.path);

        if saved.is_some() && saved != drawn {
            drawn = saved;
            draw(job);
        }
    }
}

fn saved_at(path: &Path) -> Option<SystemTime> {
    path.metadata().and_then(|metadata| metadata.modified()).ok()
}

fn draw(job: &Job) {
    match read(&job.path) {
        Ok(analysis) => draw_analysis(job, analysis),
        Err(error) => job.deliver(Err(error), true),
    }
}

fn read(path: &Path) -> Result<Analysis, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("Can't read {}: {error}", path.display()))?;
    let analysis = analyze(path, text)?;

    if analysis.cards.is_empty() {
        return Err(NO_CODE.into());
    }

    Ok(analysis)
}

fn draw_analysis(job: &Job, mut analysis: Analysis) {
    let has_server = has_server(analysis.language);
    let questions = analysis.questions();
    let links_by_name = analysis.links_by_name();
    let matched_by = if has_server { BY_NAME_FOR_NOW } else { BY_NAME };
    let is_final = !has_server || questions.is_empty();
    job.deliver(Ok(board(&analysis, &links_by_name, matched_by)), is_final);

    let resolved = resolve(analysis.language, &job.path, &analysis.text, &questions);
    let Some(resolved) = resolved.filter(|_| job.is_wanted()) else { return };
    let (links, matched_by) = match resolved {
        Ok(resolved) => {
            analysis.add_outside(&resolved.answers);

            (analysis.links(&resolved.answers), resolved.server.to_owned())
        }
        Err(error) => (links_by_name, format!("name only ({error})")),
    };

    job.deliver(Ok(board(&analysis, &links, &matched_by)), true);
}
