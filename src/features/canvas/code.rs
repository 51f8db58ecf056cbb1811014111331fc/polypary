use rune::{Color, El, Link, Span, rich};
use rune_kit::Kit;
use rune_theme_opencode::theme;

use super::colors::link_color;
use super::state::Focus;
use crate::app::App;
use crate::features::board::{Mark, Styled};
use crate::shared::graph::{LinkKind, TokenClass};

pub fn code_view(code: &Styled, card: usize, kit: &Kit) -> El {
    let spans = code.marks.iter().map(|(at, mark)| {
        let span = Span::new(at.start, at.end);

        match mark {
            Mark::Token(class) => span.color(token_color(*class, kit)),
            Mark::Link(kind, _) => span.color(kit.c.text_base).underline(link_color(*kind, kit)),
        }
    });
    let mut line = rich(code.text.clone(), spans.collect()).color(kit.c.text_base).nowrap();
    let mut links = vec![];

    for (at, mark) in &code.marks {
        if let Mark::Link(kind, to) = mark {
            line = line.link(Link::new(at.clone(), links.len().to_string()));
            links.push((*to, *kind));
        }
    }

    if links.is_empty() {
        return line;
    }

    with_link_actions(line, card, links)
}

fn with_link_actions(line: El, card: usize, links: Vec<(usize, LinkKind)>) -> El {
    let link_at = move |id: &str| links.get(id.parse::<usize>().ok()?).copied();
    let clicked = link_at.clone();

    line.on_link(move |app: &mut App, id, tx| {
        if let Some((to, _)) = clicked(id) {
            app.follow_link(to, tx);
        }
    })
    .on_link_hover(move |app: &mut App, id, _, _| {
        if app.canvas.focus.card == Some(card) || id.is_some() {
            let link = id.and_then(&link_at);
            app.canvas.set_focus(Focus { card: Some(card), link });
        }
    })
}

fn token_color(class: TokenClass, kit: &Kit) -> Color {
    let name = match class {
        TokenClass::Keyword => "syntax-keyword",
        TokenClass::Text => "syntax-string",
        TokenClass::Number => "syntax-constant",
        TokenClass::Comment => "syntax-comment",
    };

    theme(kit.dark).color(name)
}
