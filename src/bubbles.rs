//! Layout in logical pixels, based on Telegram Desktop's regular bubble style.
//! Only the last message grows a tail. Its space is reserved along the whole group.

use mostik_plugin_api::Look;
use mostik_plugin_api::look::{
    Album, Align, At, Cell, Column, Content, Face, Ink, Item, Kind, Line, Mark, Message, Panel, Part, Row, ShapeDecl,
};

use crate::palette::Palette;

const WIDTH: u16 = 430;
// A scrolling feed also has 10 px of right padding and a 10 px scrollbar in Mostik.
const RIGHT: u8 = 8;
const LEFT: u8 = RIGHT + 20;
const TAIL: u8 = 8;
const FACE: u8 = 32;
const SIDE: u8 = 11;
const ROUND: u8 = 16;
const JOINED: u8 = 6;

pub fn look(palette: &Palette, kinds: &[Kind], left: bool) -> Look {
    Look {
        group: 15,
        names: palette.names.clone(),
        shapes: vec![
            tail(false, true),
            tail(false, false),
            tail(true, true),
            tail(true, false),
        ],
        albums: albums(),
        ..Look::new(kinds, |kind| message(palette, kind, left))
    }
}

/// The host supplies the count, not the aspect ratios. Give three or four pictures a lead image.
/// In larger albums a six-column grid fits rows of two and three without holes.
fn albums() -> Vec<Album> {
    let grid = |columns, high, tiles: &[[u8; 2]]| Album {
        width: WIDTH,
        columns,
        high,
        gap: 4,
        round: 5,
        pictures: Album::flow(columns, tiles),
    };
    let mut albums = vec![
        grid(2, 100, &[[1, 1]; 2]),
        grid(2, 95, &[[2, 1], [1, 1], [1, 1]]),
        grid(5, 165, &[[3, 3], [2, 1], [2, 1], [2, 1]]),
    ];
    let rows: &[&[u8]] = &[&[2, 3], &[3, 3], &[2, 2, 3], &[2, 3, 3], &[3, 3, 3], &[2, 2, 3, 3]];
    for counts in rows {
        let tiles: Vec<_> = counts
            .iter()
            .flat_map(|&n| std::iter::repeat_n([6 / n, 1], n.into()))
            .collect();
        albums.push(grid(6, 190, &tiles));
    }
    albums
}

/// A single grid for every message of an author, including uncaptioned media. The thread
/// uses the flexible column, so Mostik checks that continuations keep their exact alignment.
fn columns(right: bool, face: bool, own: bool) -> (Vec<Column>, [u8; 2]) {
    use Column::{Px, Rest, UpTo};

    let mut columns = if right {
        vec![Px(RIGHT + TAIL), Rest(24)]
    } else if face {
        vec![Px(LEFT), Px(FACE), Px(2), Px(TAIL)]
    } else {
        vec![Px(LEFT), Px(TAIL)]
    };
    let start = columns.len() as u8;
    // Keep the time legible and allow extra room for AM/PM and receipts. An avatar
    // leaves only 48 fixed pixels for the badge within Mostik's 128 px grid budget.
    let badge = if own { 72 } else { 56 };
    columns.extend([UpTo(WIDTH - badge), Px(48), UpTo(badge - 48)]);
    let end = columns.len() as u8;
    if right {
        columns.extend([Px(TAIL), Px(RIGHT)]);
    } else {
        columns.push(Rest(if face { 10 } else { 24 }));
    }
    (columns, [start, end])
}

/// Files above text share its width. Insets belong to the individual parts so the picture
/// reaches the top and sides of a captioned bubble even when no name or quote is present.
fn message(palette: &Palette, k: Kind, left: bool) -> Message {
    let right = k.own && !left;
    let face = left || (!k.own && !k.direct);
    let (columns, span) = columns(right, face, k.own);
    let mut m = Message::new(columns);
    m.space = [if k.first { 6 } else { 0 }, 2];
    let bare = k.content == Content::Pictures;
    // A row with a full-width thread has no single side in API 7. As in the left-aligned
    // mode, it needs an explicit author at the beginning of each group.
    let named = k.first;
    if named {
        let y = m.row(Row::Fit);
        // Both the author and the message inherit Mostik's font size.
        m.lines.push(Line {
            at: At::Cell(Cell::of(span, [y, y + 1])),
            items: vec![Item::Name { ink: Ink::Author }],
            pad: if bare { [0, 0, 2, 0] } else { [5, SIDE, 2, SIDE] },
            gap: 4,
            ..Line::default()
        });
    }

    m.stack(
        &[
            Part::Marks,
            Part::Quote,
            Part::Files,
            Part::Voice,
            Part::Forwarded,
            Part::Text,
        ],
        span,
        0,
    );
    let mut time = stamp(palette, k);
    if bare {
        media_badge(&mut m, palette, &mut time, span);
    }
    m.lines.push(time);
    m.stack(&[Part::Reactions], span, 0);

    if !bare {
        m.row(Row::Px(5));
        m.panels.push(bubble(palette, k, right, span, m.rows.len() as u8));
    }
    if face && k.last {
        m.face = Some(Face {
            cell: Cell::of([1, 2], [0, m.rows.len() as u8]),
            size: FACE,
            round: 25, // 8 px at 32 px, as in Mostik's sidebar.
            x: Align::Start,
            y: Align::End,
        });
    }
    // Include the flexible track so swapping the label on hover cannot resize the bubble.
    // Only the grid area spans the chat. The right-hand button hugs the message edge.
    let thread = if right { [1, span[1]] } else { [span[0], span[1] + 1] };
    m.stack(&[Part::Thread], thread, 0);

    // Empty parts take no space. Mostik uses the Voice slot for stickers. Files must stretch
    // to the grid so even a wide photo or album can shrink to the width of a thread.
    let top = if named || bare { 0 } else { 6 };
    let caption_gap = if named && k.content == Content::Words { 5 } else { 0 };
    for place in &mut m.parts {
        if right && place.part == Part::Thread {
            place.x = Align::End;
        }
        place.pad = match place.part {
            Part::Marks | Part::Quote => [top, SIDE, if named { 4 } else { 2 }, SIDE],
            Part::Files => [0, 0, caption_gap, 0],
            Part::Voice => [top, 0, caption_gap, 0],
            Part::Forwarded => [top, SIDE, caption_gap, SIDE],
            Part::Text => [if k.content == Content::Words { top } else { 0 }, SIDE, 0, SIDE],
            Part::Reactions => [4, SIDE, 0, SIDE],
            Part::Thread => [2, 0, 0, 0],
        };
    }

    m
}

/// API 7 forbids overlaying a line on a picture. Put it immediately below the lower right
/// corner instead, with a background just under the time and checks.
fn media_badge(m: &mut Message, palette: &Palette, time: &mut Line, [start, end]: [u8; 2]) {
    m.row(Row::Px(1));
    let y = m.row(Row::Fit);
    let cell = Cell::of([start + 1, end], [y, y + 1]);
    time.at = At::Cell(cell);
    time.pad = [1, 3, 1, 3];
    time.x = Align::Middle;
    time.size = Some(11);
    m.panels.push(Panel {
        cell,
        fill: Some(palette.badge.into()),
        round: [10; 4],
        ..Panel::default()
    });
}

fn bubble(palette: &Palette, k: Kind, right: bool, [start, end]: [u8; 2], height: u8) -> Panel {
    let across = match (k.last, right) {
        (false, _) => [start, end],
        (true, false) => [start - 1, end],
        (true, true) => [start, end + 1],
    };
    Panel {
        cell: Cell::of(across, [0, height]),
        fill: Some(if k.own { &palette.own } else { &palette.theirs }.clone()),
        line: None,
        round: corners(k, right),
        shape: k.last.then(|| tail_id(right, k.first).into()),
        shadow: if k.own { palette.shadow } else { None },
    }
}

fn corners(k: Kind, right: bool) -> [u8; 4] {
    let top = if k.first { ROUND } else { JOINED };
    let bottom = if k.last { ROUND } else { JOINED };
    if right {
        [ROUND, top, bottom, ROUND]
    } else {
        [top, ROUND, ROUND, bottom]
    }
}

fn tail_id(right: bool, first: bool) -> &'static str {
    match (right, first) {
        (false, true) => "left",
        (false, false) => "left-joined",
        (true, true) => "right",
        (true, false) => "right-joined",
    }
}

/// A nine-slice outline. The bottom curve stays entirely inside its corner as the caption grows.
fn tail(right: bool, first: bool) -> ShapeDecl {
    let r = if first { ROUND } else { JOINED };
    let (slice, path) = if right {
        (
            [17, 25, 17, 17],
            format!(
                "M16 0 H{} A{r} {r} 0 0 1 48 {r} V28 C48 34 51 38 55.5 39.5 Q56 40 54 40 H16 \
                 A16 16 0 0 1 0 24 V16 A16 16 0 0 1 16 0 Z",
                48 - r
            ),
        )
    } else {
        (
            [17, 17, 17, 25],
            format!(
                "M40 0 H{} A{r} {r} 0 0 0 8 {r} V28 C8 34 5 38 0.5 39.5 Q0 40 2 40 H40 \
                 A16 16 0 0 0 56 24 V16 A16 16 0 0 0 40 0 Z",
                8 + r
            ),
        )
    };
    ShapeDecl {
        id: tail_id(right, first).into(),
        size: [56, 40],
        slice,
        path,
        ..ShapeDecl::default()
    }
}

/// The time floats on the last line, including on captions. A receipt never changes its width.
fn stamp(palette: &Palette, k: Kind) -> Line {
    let mut items = vec![Item::Time {
        ink: Ink::Of(if k.own {
            palette.outgoing_time
        } else {
            palette.incoming_time
        }),
        hover: false,
    }];
    if k.own {
        items.push(Item::Check {
            mark: if k.read == Some(true) { Mark::Two } else { Mark::One },
            ink: Ink::Of(palette.tick),
        });
    }
    Line {
        items,
        at: At::Tail,
        gap: 3,
        pad: [3, 0, 0, 10],
        size: Some(13),
        ..Line::default()
    }
}
