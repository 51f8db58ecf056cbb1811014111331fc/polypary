use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::{Loaded, Loader};
use crate::features::board::{Board, board};
use crate::features::reading::analyze;
use crate::features::resolving::{has_server, resolve};
use crate::shared::fixtures;
use crate::shared::graph::Link;

const EXAMPLE: &str = "demo-project";
const PATIENCE: Duration = Duration::from_secs(5);

fn draw(path: &Path) -> Board {
    let path = path.canonicalize().unwrap();
    let mut analysis = analyze(&path, std::fs::read_to_string(&path).unwrap()).unwrap();
    let questions = analysis.questions();
    let answers =
        resolve(analysis.language, &path, &analysis.text, &questions).unwrap().unwrap().answers;
    analysis.add_outside(&answers);

    board(&analysis, &analysis.links(&answers), "server")
}

fn draw_example(name: &str) -> Board {
    draw(&Path::new(EXAMPLE).join(name))
}

fn outside_calls(board: &Board) -> Vec<String> {
    let calls = board.wires.iter().filter_map(|wire| {
        let (from, to) = (&board.cards[wire.from], &board.cards[wire.to]);
        let file = &to.other_file.as_ref()?.label;

        Some(format!("{} > {}, {file}:{}, {:?}", from.title, to.title, to.line, wire.kind))
    });

    calls.collect()
}

fn wait_for(loader: &Loader) -> Option<Loaded> {
    let start = Instant::now();

    while start.elapsed() < PATIENCE {
        if let Some(loaded) = loader.newest() {
            return Some(loaded);
        }

        std::thread::sleep(Duration::from_millis(10));
    }

    None
}

fn write_project(folder: &Path, files: &[(&str, &str)]) {
    std::fs::create_dir_all(folder).unwrap();

    for (name, code) in files {
        std::fs::write(folder.join(name), code).unwrap();
    }
}

fn temporary_folder(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("polypary-{name}-{}", std::process::id()))
}

#[test]
fn a_missing_file_says_so() {
    let loader = Loader::default();

    loader.follow(Path::new("missing.ts"), None).unwrap();

    let error = wait_for(&loader).expect("nothing was reported").result.err().unwrap();
    assert!(error.starts_with("Can't read missing.ts"), "{error}");
}

#[test]
fn typescript_imports_get_a_card() {
    let expected = [
        "serve > parseOrder, orders.ts:21, Always",
        "serve > pay, payments.ts:10, Always",
        "serve > brew, barista.ts:3, Always",
        "serve > printReceipt, receipt.ts:4, Always",
    ];

    assert_eq!(outside_calls(&draw_example("src/main.ts")), expected);
}

#[test]
fn types_from_another_file_get_no_card() {
    assert_eq!(outside_calls(&draw_example("src/barista.ts")), [""; 0]);
}

#[test]
fn go_packages_of_the_same_module_get_a_card_and_others_do_not() {
    let expected = ["cook > Take, pantry/pantry.go:5, Always"];

    assert_eq!(outside_calls(&draw_example("kitchen/main.go")), expected);
}

#[test]
fn rust_modules_get_a_card() {
    let folder = temporary_folder("rust");
    write_project(
        &folder,
        &[
            ("main.rs", "mod shop;\nfn main() {\n    if shop::open() { println!(\"open\"); }\n}\n"),
            ("shop.rs", "pub fn open() -> bool { true }\n"),
        ],
    );

    let board = draw(&folder.join("main.rs"));
    std::fs::remove_dir_all(&folder).unwrap();

    assert_eq!(outside_calls(&board), ["main > open, shop.rs:1, Always"]);
}

#[test]
fn functions_that_are_handed_over_get_a_card() {
    let folder = temporary_folder("typescript");
    write_project(
        &folder,
        &[
            (
                "main.ts",
                "import { open, Till } from './shop'; import * as all from './shop';
                export function run(xs: number[]) {
                    xs.map(open); new Till(); all.open(1); console.log(xs)
                }",
            ),
            ("shop.ts", "export function open(x: number) {}\nexport class Till { size = 1 }\n"),
        ],
    );

    let board = draw(&folder.join("main.ts"));
    std::fs::remove_dir_all(&folder).unwrap();

    let expected = [
        "run > open, shop.ts:1, Callback",
        "run > new Till, shop.ts:2, Always",
        "run > open, shop.ts:1, Always",
    ];
    assert_eq!(outside_calls(&board), expected);
}

fn assert_server_agrees(name: &str) {
    let analysis = fixtures::analysis(name);
    let questions = analysis.questions();
    let resolved = resolve(analysis.language, &analysis.path, &analysis.text, &questions);

    if !has_server(analysis.language) || questions.is_empty() {
        assert!(resolved.is_none(), "{name}");

        return;
    }

    let answers = match resolved.unwrap() {
        Ok(resolved) => resolved.answers,
        Err(error) => panic!("{name}: {error}"),
    };
    let targets = |links: Vec<Link>| -> Vec<(usize, usize, usize)> {
        links.iter().map(|link| (link.from, link.to, link.at.start)).collect()
    };

    assert_eq!(targets(analysis.links(&answers)), targets(analysis.links_by_name()), "{name}");
}

#[test]
fn the_bundled_servers_answer_for_every_language() {
    std::thread::scope(|scope| {
        for name in fixtures::FILES {
            scope.spawn(move || assert_server_agrees(name));
        }
    });
}
