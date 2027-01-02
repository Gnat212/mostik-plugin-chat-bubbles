//! Layout in logical pixels, based on Telegram Desktop's regular bubble style.
//! Only the last message grows a tail. Its space is reserved along the whole group.

use mostik_plugin_api::Look;
use mostik_plugin_api::look::{
    Album, Align, At, Cell, Column, Content, Face, Ink, Item, Kind, Line, Mark, Message, Panel, Part, Row, ShapeDecl,
};

use crate::palette::Palette;

const ALBUM_WIDTH: u16 = 430;
const TEXT_WIDTH: u16 = 408;
const TAIL: u8 = 8;
const FACE: u8 = 32;
const SIDE: u8 = 11;
// A scrolling feed also has 10 px of right padding and a 10 px scrollbar in Mostik.
const SCROLL: u8 = 20;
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
        width: ALBUM_WIDTH,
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
fn columns(k: Kind, left: bool, side: u8) -> (Vec<Column>, [u8; 2]) {
    use Column::{Px, Rest, UpTo};

    // Keep both outer edges level. The avatar, clock, margins and text padding
    // together can take at most 128 px, even with checks in the all-left layout.
    let edge = if k.direct { 8 } else { 0 };
    let (mut columns, fixed, extra) = if left {
        (vec![Px(6), Px(FACE), Px(TAIL)], if k.own { 59 } else { 43 }, 14)
    } else if k.own {
        (vec![Rest(10)], 68, 23)
    } else if k.direct {
        (vec![Px(SCROLL + edge), Px(TAIL)], 56, 19)
    } else {
        (vec![Px(SCROLL), Px(FACE), Px(2), Px(TAIL)], 43, 14)
    };
    let start = columns.len() as u8;
    // Spanning multiple fit-content tracks can make WebKit wrap text well before
    // its natural width. Give it one track, keeping its old limit before the clock.
    // Split the clock minimum (48 px per fixed track at most) and let it grow for AM/PM.
    let half = fixed / 2;
    columns.extend([
        UpTo(TEXT_WIDTH + u16::from(side)),
        Px(half),
        Px(fixed - half),
        UpTo(extra),
    ]);
    let end = columns.len() as u8;
    if k.own && !left {
        columns.extend([Px(TAIL), Px(edge)]);
    } else {
        columns.push(Rest(if k.direct && !left { 6 } else { 0 }));
    }
    (columns, [start, end])
}

/// The name and files span both the text and the clock. Insets belong to individual parts
/// so a picture can reach the edges of a captioned bubble.
fn message(palette: &Palette, k: Kind, left: bool) -> Message {
    let right = k.own && !left;
    let face = left || (!k.own && !k.direct);
    let side = if face { 9 } else { SIDE };
    let (columns, span @ [start, end]) = columns(k, left, side);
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
            pad: if bare { [0, 0, 2, 0] } else { [5, side, 2, side] },
            gap: 4,
            ..Line::default()
        });
    }

    m.stack(
        &[Part::Marks, Part::Quote, Part::Files, Part::Voice, Part::Forwarded],
        span,
        0,
    );
    // Unlike At::Tail, a clock in the same grid row cannot wrap below the last word.
    let y = m.rows.len() as u8;
    m.stack(&[Part::Text], [start, start + 1], 0);
    let clock = [start + 1, end];
    let cell = if bare {
        media_badge(&mut m, palette, clock)
    } else {
        Cell::of(clock, [y, y + 1])
    };
    m.lines.push(stamp(palette, k, face, cell));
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
    let thread = if right { [0, end] } else { [start, end + 1] };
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
            Part::Marks | Part::Quote => [top, side, if named { 4 } else { 2 }, side],
            Part::Files => [0, 0, caption_gap, 0],
            Part::Voice => [top, 0, caption_gap, 0],
            Part::Forwarded => [top, side, caption_gap, side],
            Part::Text => [if k.content == Content::Words { top } else { 0 }, 0, 0, side],
            Part::Reactions => [4, side, 0, side],
            Part::Thread => [2, 0, 0, 0],
        };
    }

    m
}

/// API 7 forbids overlaying a line on a picture. Put it immediately below the lower right
/// corner instead, with a background just under the time and checks.
fn media_badge(m: &mut Message, palette: &Palette, clock: [u8; 2]) -> Cell {
    m.row(Row::Px(1));
    let y = m.row(Row::Fit);
    let cell = Cell::of(clock, [y, y + 1]);
    m.panels.push(Panel {
        cell,
        fill: Some(palette.badge.into()),
        round: [10; 4],
        ..Panel::default()
    });
    cell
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

/// The clock sits beside the last line, including on captions. Both marks take the same width.
fn stamp(palette: &Palette, k: Kind, face: bool, cell: Cell) -> Line {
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
    let (x, pad, size) = if k.content == Content::Pictures {
        (Align::Middle, [1, 3, 1, 3], 11)
    } else if face {
        (Align::End, [0, 6, 0, 3], 11)
    } else {
        (Align::End, [0, 9, 0, 8], 13)
    };
    Line {
        items,
        at: At::Cell(cell),
        x,
        y: Align::End,
        gap: if face { 2 } else { 3 },
        pad,
        size: Some(size),
    }
}
