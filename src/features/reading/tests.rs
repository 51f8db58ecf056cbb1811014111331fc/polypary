use std::path::Path;

use super::{Analysis, analyze};
use crate::features::board::board;
use crate::shared::graph::{Link, LinkKind};

struct Graph {
    analysis: Analysis,
    links: Vec<Link>,
}

fn graph(name: &str, code: &str) -> Graph {
    let analysis = analyze(Path::new(name), code.to_owned()).unwrap();
    let links = analysis.links_by_name();

    Graph { analysis, links }
}

impl Graph {
    fn name(&self, card: usize) -> &str {
        &self.analysis.cards[card].name
    }

    fn order(&self) -> Vec<String> {
        let board = board(&self.analysis, &self.links, "name");
        let running = board.order.iter().map(|&card| &board.cards[card]);

        running.filter(|card| card.run_number.is_some()).map(|card| card.title.clone()).collect()
    }

    fn calls(&self) -> Vec<String> {
        let calls = self.links.iter().filter(|link| link.kind != LinkKind::Data);
        let describe = |link: &Link| {
            let kind = format!("{:?}", link.kind).to_lowercase();

            format!("{} > {} {kind}", self.name(link.from), self.name(link.to))
        };

        calls.map(describe).collect()
    }

    fn uses(&self) -> Vec<String> {
        let mut uses: Vec<String> = vec![];

        for link in self.links.iter().filter(|link| link.kind == LinkKind::Data) {
            let line = format!("{} > {}", self.name(link.from), self.name(link.to));

            if !uses.contains(&line) {
                uses.push(line);
            }
        }

        uses
    }

    fn data(&self) -> Vec<String> {
        let cards = self.analysis.cards.iter();

        cards.filter_map(|card| Some(format!("{} {}", card.data_word?, card.name))).collect()
    }

    fn bodies(&self) -> Vec<String> {
        let body = |parts: &[std::ops::Range<usize>]| {
            let texts: Vec<&str> =
                parts.iter().map(|part| self.analysis.text[part.clone()].trim()).collect();

            texts.join("\n")
        };

        self.analysis.cards.iter().map(|card| body(&card.body)).collect()
    }
}

fn assert_same(mut actual: Vec<String>, expected: &[&str]) {
    let mut expected: Vec<String> = expected.iter().map(|line| line.to_string()).collect();
    actual.sort();
    expected.sort();

    assert_eq!(actual, expected);
}

#[test]
fn go_order_methods_defer_constants() {
    let graph = graph(
        "a.go",
        "package a
const limit = 3
type Box struct { size int }
func (b *Box) Fill() { for i := 0; i < limit; i++ { b.add(i) } }
func (b *Box) add(i int) {}
func save(n int) {}
func parse() int { return 1 }
func main() {
	save(parse())
	box := Box{}
	defer box.Fill()
	if parse() > 1 { each(save) }
}
func each(f func(int)) {}",
    );
    assert_eq!(graph.order(), ["main", "parse", "save", "Box.Fill", "Box.add", "each"]);
    assert_same(
        graph.calls(),
        &[
            "Box.Fill > Box.add loop",
            "main > parse always",
            "main > save always",
            "main > Box.Fill deferred",
            "main > parse always",
            "main > save callback",
            "main > each branch",
        ],
    );
    assert_same(graph.data(), &["struct Box", "const constants"]);
    assert_same(
        graph.uses(),
        &["Box.Fill > Box", "Box.Fill > constants", "Box.add > Box", "main > Box"],
    );
}

#[test]
fn go_schedules_the_call_but_evaluates_arguments_immediately() {
    let graph = graph(
        "scheduled.go",
        "package main
func next() int { return 1 }
func log(i int) {}
func each(f func(int)) {}
func main() {
    defer log(next())
    go log(next())
    each(log)
    go func() { log(3) }()
    defer func() { log(4) }()
    if true { go log(next()) }
}",
    );
    assert_eq!(
        graph.calls(),
        [
            "main > next always",
            "main > log deferred",
            "main > next always",
            "main > log goroutine",
            "main > log callback",
            "main > each always",
            "main > log goroutine",
            "main > log deferred",
            "main > next branch",
            "main > log goroutine",
        ]
    );
}

#[test]
fn rust_impl_methods_macros_match_and_a_foreign_method_of_the_same_name() {
    let graph = graph(
        "a.rs",
        r#"
use std::collections::HashMap;
struct Stock { map: HashMap<u8, u8> }
impl Stock {
    fn new() -> Self { Stock { map: HashMap::new() } }
    fn hold(&self) { self.check() }
    fn check(&self) {}
}
fn main() {
    let s = Stock::new();
    println!("{}", label(1));
    match 1 { 1 => s.hold(), _ => {} }
    [1].iter().map(label);
}
fn label(n: u8) -> u8 { n }"#,
    );
    assert_same(
        graph.calls(),
        &[
            "Stock::hold > Stock::check always",
            "main > Stock::new always",
            "main > label always",
            "main > Stock::hold branch",
            "main > label callback",
        ],
    );
}

#[test]
fn rust_calls_inside_a_macro_run_inside_out() {
    let graph = graph(
        "a.rs",
        r#"fn a(n: u8) -> u8 { n }
fn b(n: u8) -> u8 { n }
fn main() { println!("{} {}", a(b(1)), b(2)); }"#,
    );
    assert_eq!(graph.calls(), ["main > b always", "main > a always", "main > b always"]);
}

#[test]
fn ruby_new_bare_names_blocks_and_conditions() {
    let graph = graph(
        "a.rb",
        "
class Shop
  RATE = 2
  def initialize; end
  def total(items)
    size = 1
    items.each { |i| price(i) }
    size
  end
  private
  def price(i) = i * RATE
  def size = 0
end
def ready? = true
def run = Shop.new.total([1])
run if ready?",
    );
    assert_eq!(
        graph.order(),
        ["on load", "ready?", "run", "Shop#initialize", "Shop#total", "Shop#price", "Shop#size"]
    );
    assert_same(
        graph.calls(),
        &[
            "Shop#total > Shop#price loop",
            "run > Shop#initialize always",
            "run > Shop#total always",
            "on load > ready? always",
            "on load > run branch",
        ],
    );
    assert!(graph.uses().contains(&"Shop#price > Shop".to_owned()));
}

#[test]
fn bash_substitutions_run_first_and_traps_run_later() {
    let graph = graph(
        "a.sh",
        r#"#!/bin/bash
NAME=x
log() { echo "$NAME $1"; }
now() { date; }
clean() { rm -f x; }
ok() { true; }
trap 'clean; exit' EXIT
log "$(now)"
ok && log done
for i in 1 2; do ok; done"#,
    );
    assert_eq!(graph.order(), ["script", "clean", "now", "log", "ok"]);
    assert_same(
        graph.calls(),
        &[
            "script > clean callback",
            "script > now always",
            "script > log always",
            "script > ok always",
            "script > log branch",
            "script > ok loop",
        ],
    );
    assert_same(graph.uses(), &["log > script"]);
}

#[test]
fn bodies_lose_their_braces_but_nothing_else() {
    assert_eq!(
        graph("a.rb", "def cents(a)\n  (a * 100).round / (10)\nend").bodies(),
        ["(a * 100).round / (10)"]
    );
    assert_eq!(graph("a.go", "package a\nfunc f() { (g)() }").bodies(), ["(g)()"]);
    assert_eq!(graph("a.sh", "f() { (cd x); }").bodies(), ["(cd x);"]);
}

#[test]
fn ts_each_call_knows_how_it_is_reached() {
    let graph = graph("a.ts", "function a() { return 1 }
        export function run(xs: number[], b = a()) {
          a(); if (b) a(); for (const x of xs) a(); xs.map(a); xs.map(() => a()); const c = b || a();
        }");
    let kinds: Vec<LinkKind> = graph.links.iter().map(|l| l.kind).collect();
    use LinkKind::*;
    assert_eq!(kinds, [Always, Always, Branch, Loop, Callback, Callback, Branch]);
}

#[test]
fn ts_classes_export_lists_and_recursion() {
    let graph = graph(
        "a.ts",
        "
        class Box { items = [make()]; add() { this.#check() } #check() {} }
        function make() { return 1 }
        function run() { new Box().add(); run() }
        export { run }",
    );
    assert_eq!(graph.order(), ["run", "new Box", "make", "Box.add", "Box.#check"]);
    assert!(graph.calls().ends_with(
        &["run > new Box always", "run > Box.add always", "run > run always"].map(String::from)
    ));
}

#[test]
fn ts_data_cards() {
    let graph = graph(
        "a.ts",
        "
        interface Base { id: string } export interface Box<T> extends Base { item: T; size: Size }
        type Pair = { a: Base; b: Base }; enum Size { S, L } declare const env: Pair;
        const LIMIT = 3; function f(x: Box<string>) { return x.size === Size.L ? LIMIT : env }",
    );
    assert_same(
        graph.data(),
        &["interface Base", "interface Box<T>", "type Pair", "enum Size", "declare env"],
    );
    assert_same(
        graph.uses(),
        &[
            "Box<T> > Base",
            "Box<T> > Size",
            "Pair > Base",
            "env > Pair",
            "f > Box<T>",
            "f > Size",
            "f > on load",
            "f > env",
        ],
    );
}

#[test]
fn ts_super_runs_the_parent_constructor_but_naming_a_class_does_not() {
    let graph = graph(
        "a.ts",
        "class A { x = 1; static of() {} } class B extends A { constructor() { super() } }
        export function run(v: unknown) { A.of(); return v instanceof A ? new B() : null }",
    );
    assert_same(
        graph.calls(),
        &["new B > new A always", "run > A.of always", "run > new B branch"],
    );
    assert_same(graph.uses(), &["new B > new A", "run > new A"]);
}

#[test]
fn code_that_is_broken_or_not_supported_never_panics() {
    for name in ["a.ts", "a.go", "a.rs", "a.rb", "a.sh"] {
        for code in
            ["", "\n", "}}}}((", "func (", "é = \"日本", "class A {", "def x(", "if x; then"]
        {
            if let Ok(analysis) = analyze(Path::new(name), code.to_owned()) {
                analysis.links_by_name();
            }
        }
    }

    assert!(analyze(Path::new("a.txt"), "x".into()).is_err());
}

#[test]
fn comments_right_above_a_function_are_part_of_its_card() {
    let code = "// far away\n\n// what it does\n// and why\nfunction run() { go() }";

    assert_eq!(graph("a.ts", code).bodies(), ["// what it does\n// and why\ngo()"]);
}
