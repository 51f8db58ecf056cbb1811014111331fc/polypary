use std::rc::Rc;

use rune::tok::TextStyle;
use rune::{Color, El, Link, Tx, el, icon, row, text};
use rune_kit::Kit;
use rune_theme_opencode::icons;

use super::code::code_view;
use super::colors::{link_color, meaning, number_color, other_file_color};
use super::state::Focus;
use crate::app::App;
use crate::features::board::{
    Board, BoardCard, CARD_EDGE, CODE, DOT, HEADER, HEADER_GAP, LINE_NUMBERS, Look, MAX_PARAM,
    MAX_RETURNS, OTHER_FILE_ROW, OtherFile, PADDING, Pin, ROW, SIGNATURE, SIGNATURE_PADDING,
    SIGNATURE_ROW, SMALL, TITLE, number_width,
};
use crate::shared::graph::LinkKind;

const NUMBER: TextStyle = TextStyle::new(11.0, 500.0).mono().lh(CHIP_HEIGHT);
const LINE_NUMBER: TextStyle = TextStyle::new(11.0, 400.0).mono().lh(ROW);
const CHIP_HEIGHT: f32 = 16.0;
const CHIP_RADIUS: f32 = 4.0;
const LINE_NUMBER_LEFT: f32 = 4.0;
const CHUNK_LINE_ABOVE: f32 = 5.0;
const SMALL_GAP: f32 = 6.0;
const OPEN_ICON: f32 = 16.0;

pub fn card_view(
    board: &Rc<Board>,
    id: usize,
    is_selected: bool,
    is_focused: bool,
    kit: &Kit,
) -> El {
    let card = &board.cards[id];
    let [width, height] = card.size;
    let mut parts = vec![header(card, kit), divider(width, HEADER - 1.0, kit)];
    parts.extend(card.other_file.as_ref().map(|file| other_file_row(card, file, kit)));

    if card.body_top > HEADER {
        parts.push(divider(width, card.body_top - 1.0, kit));
        parts.extend(signature(card, id, kit));
    }

    parts.extend(code_chunks(card, id, kit));
    parts.extend(card.pins.iter().map(|pin| pin_view(board, width, pin, kit)));

    let border = match (is_selected, is_focused) {
        (true, _) => kit.c.border_focus,
        (false, true) => kit.c.border_strong,
        (false, false) => kit.c.border_base,
    };
    let view = el()
        .size(width, height)
        .radius(kit.radius.lg)
        .clip_soft(0.0)
        .fill(kit.c.layer_01)
        .border(1.0, border)
        .on_hover_change(move |app: &mut App, is_inside: bool, _: &mut Tx| {
            if is_inside || app.canvas.focus.card == Some(id) {
                app.canvas.set_focus(Focus { card: is_inside.then_some(id), link: None });
            }
        })
        .children(parts);

    kit.elevate(view, &kit.elevation.raised)
}

pub fn number_chip(number: usize, fill: Color, ink: Color) -> El {
    el().size(number_width(number), CHIP_HEIGHT)
        .radius(CHIP_RADIUS)
        .fill(fill)
        .center()
        .child(text(number.to_string()).font(NUMBER).color(ink).nowrap())
}

fn divider(width: f32, y: f32, kit: &Kit) -> El {
    el().absolute(0.0, y).size(width, 1.0).fill(kit.c.border_muted).a11y_hidden()
}

fn dot(kit: &Kit) -> El {
    el().size(DOT, DOT).radius(DOT / 2.0).fill(link_color(LinkKind::Data, kit)).a11y_hidden()
}

fn header(card: &BoardCard, kit: &Kit) -> El {
    let title_color = if card.look == Look::Unused { kit.c.text_muted } else { kit.c.text_base };
    let mark = match (card.run_number, card.look) {
        (Some(number), Look::Entry) => number_chip(number, kit.c.bg_contrast, kit.c.text_contrast),
        (Some(number), _) => number_chip(number, kit.c.layer_03, kit.c.text_muted),
        (None, _) => dot(kit),
    };
    let tags = text(card.tags.clone()).font(SMALL).color(kit.c.text_faint).nowrap();
    let bar = row()
        .absolute(0.0, 0.0)
        .size(card.size[0], HEADER)
        .px(CARD_EDGE)
        .gap(HEADER_GAP)
        .center_y()
        .child(mark)
        .child(text(card.title.clone()).font(TITLE).color(title_color).nowrap())
        .child(tags);

    if card.other_file.is_some() {
        return bar;
    }

    bar.child(el().grow(1.0)).child(editor_link(card.line, kit))
}

fn editor_link(line: usize, kit: &Kit) -> El {
    let label = format!("line {line}");
    let link = Link::new(0..label.len(), "editor");

    text(label)
        .font(SMALL)
        .color(kit.c.text_faint)
        .nowrap()
        .link(link)
        .on_link(move |app: &mut App, _, _| app.edit(line))
        .help("Open in your editor")
}

fn other_file_row(card: &BoardCard, file: &OtherFile, kit: &Kit) -> El {
    let (path, line) = (file.path.clone(), card.line);
    let color = other_file_color(kit);

    row()
        .absolute(0.0, HEADER)
        .size(card.size[0], OTHER_FILE_ROW)
        .px(CARD_EDGE)
        .gap(SMALL_GAP)
        .center_y()
        .child(text(file.label.clone()).font(SIGNATURE).color(color).nowrap())
        .child(el().grow(1.0))
        .child(text(format!("line {line}")).font(SMALL).color(color).nowrap())
        .child(icon(&icons::ARROW_UP_RIGHT, OPEN_ICON).color(color).a11y_hidden())
        .role("button")
        .label(format!("Open {} at line {line}", file.label))
        .hover_fill(kit.c.layer_03)
        .on_press(move |app: &mut App, tx: &mut Tx| app.jump(&path, line, tx))
}

fn signature(card: &BoardCard, id: usize, kit: &Kit) -> Vec<El> {
    let top = HEADER + SIGNATURE_PADDING;
    let params = card.params.iter().enumerate().map(|(at, param)| {
        code_view(param, id, kit)
            .font(SIGNATURE)
            .max_w(MAX_PARAM)
            .truncate()
            .absolute(CARD_EDGE, top + at as f32 * SIGNATURE_ROW)
    });
    let returns = card.returns.as_ref().map(|returns| {
        let arrow = text("→").font(SIGNATURE).color(kit.c.text_faint);
        let code = code_view(returns, id, kit).font(SIGNATURE).max_w(MAX_RETURNS).truncate();

        row()
            .absolute(0.0, top)
            .w(card.size[0] - signature_pins_width(card))
            .h(SIGNATURE_ROW)
            .justify_end()
            .gap(SMALL_GAP)
            .children([arrow, code])
    });

    params.chain(returns).collect()
}

fn signature_pins_width(card: &BoardCard) -> f32 {
    let pins = card.pins.iter().filter(|pin| pin.y < card.body_top);

    pins.map(|pin| pin.right + SMALL_GAP).fold(CARD_EDGE, f32::max)
}

fn code_chunks(card: &BoardCard, id: usize, kit: &Kit) -> Vec<El> {
    let mut parts = vec![];

    for chunk in &card.chunks {
        if chunk.y > card.body_top + PADDING {
            parts.push(divider(card.size[0], chunk.y - CHUNK_LINE_ABOVE, kit));
        }

        let numbers = text(chunk.numbers.clone())
            .font(LINE_NUMBER)
            .color(kit.c.text_faint)
            .nowrap()
            .absolute(LINE_NUMBER_LEFT, chunk.y)
            .a11y_hidden();
        let code = code_view(&chunk.code, id, kit).font(CODE).absolute(LINE_NUMBERS, chunk.y);
        parts.extend([numbers, code]);
    }

    parts
}

fn pin_view(board: &Board, card_width: f32, pin: &Pin, kit: &Kit) -> El {
    let (mark, height) = match board.cards[pin.to].run_number {
        Some(number) if pin.kind != LinkKind::Data => {
            (number_chip(number, kit.c.layer_03, number_color(pin.kind, kit)), CHIP_HEIGHT)
        }
        _ => (dot(kit), DOT),
    };

    mark.absolute(card_width - pin.right, pin.y - height / 2.0)
        .help(meaning(pin.kind))
        .a11y_hidden()
}
