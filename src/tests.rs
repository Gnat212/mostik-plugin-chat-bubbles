use mostik_plugin_api::guest;
use mostik_plugin_api::look::paint::{Color, contrast};
use mostik_plugin_api::look::{Align, At, Column, Content, Ink, Item, Mark, Message, Part, Row};
use mostik_plugin_api::scene::Inks;

use super::*;

/// The theme «Сумерки» of Mostik in its light mode and in its dark one.
fn themes() -> [Theme; 2] {
    let theme = |dark, colours: [u32; 6], inks: [u32; 6]| {
        let [ground, surface, accent, main, side, border] = colours.map(Color::rgb);
        Theme {
            dark,
            ground,
            surface,
            accent,
            main,
            side,
            border,
            inks: Inks::of(inks.map(Color::rgb)),
        }
    };
    [
        theme(
            false,
            [0xffffff, 0xf0f0f0, 0xdfe4ed, 0x3f5f96, 0x1f2634, 0xdddddd],
            [0x1d1c1d, 0x1d1c1d, 0x616061, 0x1264a3, 0xc01343, 0xa8123f],
        ),
        theme(
            true,
            [0x1b1f27, 0x2a2f39, 0x1f2e49, 0x3f5f96, 0x1f2634, 0x333a48],
            [0xd5dae3, 0xeff2f7, 0x95a1b5, 0x82b5ee, 0xe8b38a, 0xe8678a],
        ),
    ]
}

fn layout(left: bool) -> Look {
    bubbles::look(
        &Palette::new(&themes()[0], false),
        &Kind::all().collect::<Vec<_>>(),
        left,
    )
}

/// How a message of this kind is drawn in the light mode.
fn drawn(kind: Kind) -> Message {
    let look = layout(false);
    look.draws(kind).unwrap().1.clone()
}

/// A message alone in its group.
fn alone(own: bool, read: Option<bool>) -> Kind {
    Kind {
        own,
        read,
        first: true,
        last: true,
        ..Kind::default()
    }
}

#[test]
fn both_languages_describe_the_same_plugin() {
    let [ru, en] = [Lang::Ru, Lang::En].map(|lang| guest::in_lang(lang, ChatBubbles::manifest));
    assert_eq!((ru.validate(), en.validate()), (Ok(()), Ok(())));
    assert_ne!(ru.name, en.name);
    assert_eq!(ru.permissions, [Permission::Looks]);
    for id in [GRADIENT, ALIGN_LEFT] {
        assert!(ru.settings.iter().any(|s| s.id == id && !s.default));
    }
    assert!(ru.same_but_texts(&en));
    assert_eq!(ru.publisher.is_some(), !cfg!(feature = "unsigned"));
}

/// This is the same check the host applies to the complete set of layouts.
#[test]
fn mostik_takes_the_look() {
    let kinds: Vec<Kind> = Kind::all().collect();
    for theme in themes() {
        for gradient in [true, false] {
            let palette = Palette::new(&theme, gradient);
            for left in [false, true] {
                assert_eq!(bubbles::look(&palette, &kinds, left).problem(), None);
            }
            assert_eq!(palette.own.colors.len(), if gradient { 2 } else { 1 });
        }
    }
}

#[test]
fn the_accent_follows_the_theme_even_when_the_mode_stays_the_same() {
    for mut theme in themes() {
        let [flat, gradient] = [false, true].map(|g| Palette::new(&theme, g));
        theme.main = Color::rgb(0x2bac76);
        theme.accent = if theme.dark {
            Color::rgb(0x122f23)
        } else {
            theme.ground.mix(theme.main, 0.17)
        };
        for (g, old) in [(false, flat), (true, gradient)] {
            let new = Palette::new(&theme, g);
            assert_ne!(old.own, new.own);
            assert_eq!(old.theirs, new.theirs);
        }
    }
}

/// Mostik's seven sidebar themes. Only Dusk also changes the chat's dark background and inks.
#[test]
fn incoming_bubbles_are_readable_and_distinct_from_themes_and_gradients() {
    let accents = [
        (0x3f5f96, 0x1f2e49),
        (0x5e7230, 0x252d13),
        (0x7750d3, 0x302054),
        (0x1164a3, 0x172c3c),
        (0x2bac76, 0x122f23),
        (0x2d8fd5, 0x172c3b),
        (0xe8912d, 0x372715),
    ];
    for (main, accent) in accents {
        for mut theme in themes() {
            theme.main = Color::rgb(main);
            theme.accent = if theme.dark {
                if main != 0x3f5f96 {
                    theme.ground = Color::rgb(0x202326);
                    theme.surface = Color::rgb(0x2a2d30);
                    theme.inks = Inks::of([0xd1d2d3, 0xf8f8f8, 0x9a9b9e, 0x4fb3e3, 0xe8912d, 0xf08aa6].map(Color::rgb));
                }
                Color::rgb(accent)
            } else {
                theme.ground.mix(theme.main, 0.17)
            };
            for gradient in [false, true] {
                let palette = Palette::new(&theme, gradient);
                let rendered = |g| theme.nearest_shape(g, &[theme.ground]).unwrap();
                let incoming = rendered(&palette.theirs).colors[0];
                let expected = Color::rgb(if theme.dark { 0x2a2d30 } else { 0xf5f5f5 });
                assert_eq!(palette.theirs.colors, [expected]);
                assert!(theme.reads(incoming));
                assert!(contrast(theme.inks.text.0, incoming.0) >= 9.0);
                assert!(contrast(incoming.0, theme.ground.0) >= 1.08);
                let outgoing = rendered(&palette.own);
                if gradient {
                    assert_eq!(outgoing.colors.len(), 2);
                    assert_ne!(outgoing.colors[0], outgoing.colors[1]);
                }
                for shade in outgoing.shades() {
                    if theme.dark {
                        // Graphite can have the same luminance as a shade of the gradient.
                        // Check the colour difference even where their brightness matches.
                        let difference = incoming.0.into_iter().zip(shade.0).map(|(a, b)| a.abs_diff(b));
                        assert!(difference.max().unwrap() >= 12, "{main:x} {incoming:?} {shade:?}");
                    } else {
                        assert!(contrast(incoming.0, shade.0) >= 1.14, "{main:x} {shade:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn incoming_messages_have_neither_a_border_nor_a_shadow() {
    let kinds: Vec<_> = Kind::all().collect();
    for theme in themes() {
        let palette = Palette::new(&theme, false);
        for left in [false, true] {
            let look = bubbles::look(&palette, &kinds, left);
            for k in kinds.iter().copied().filter(|k| !k.own) {
                let (_, m) = look.draws(k).unwrap();
                for panel in &m.panels {
                    assert!(panel.line.is_none() && panel.shadow.is_none(), "{k:?}");
                }
            }
        }
    }
}

#[test]
fn sides_names_faces_and_checks_follow_the_chat_and_receipt() {
    for left in [false, true] {
        let look = layout(left);
        assert_eq!(look.group, 15);
        assert_eq!(look.text.size, None);
        assert!(look.by_reads());
        assert!(look.names.len() > 1);
        for kind in Kind::all() {
            let (_, m) = look.draws(kind).unwrap();
            let name = m.lines.iter().find_map(|line| {
                line.items.iter().find_map(|i| match i {
                    Item::Name { ink } => Some((*ink, line.size)),
                    _ => None,
                })
            });
            assert_eq!(name, kind.first.then_some((Ink::Author, None)), "{kind:?}");
            let face = left || (!kind.own && !kind.direct);
            assert_eq!(m.face.is_some(), face && kind.last, "{kind:?}");
            if let Some(face) = &m.face {
                assert_eq!((face.size, face.round, face.y), (32, 25, Align::End));
            }
            let check = if kind.read == Some(true) { Mark::Two } else { Mark::One };
            assert_eq!(m.mark(), kind.own.then_some(check), "{kind:?}");
            let rest = m.columns.iter().position(|c| matches!(c, Column::Rest(_))).unwrap();
            let right = kind.own && !left;
            for part in [Part::Text, Part::Voice, Part::Files, Part::Reactions] {
                let [start, end] = m.place(part).unwrap().cell.across.map(usize::from);
                assert!(if right { rest < start } else { rest >= end }, "{kind:?} {part:?}");
            }
            if kind.last && kind.content != Content::Pictures {
                let tail = if right { "right" } else { "left" };
                assert!(m.panels[0].shape.as_ref().unwrap().starts_with(tail));
            }
        }
    }
}

#[test]
fn the_outer_edges_match_in_a_scrolling_feed() {
    // Measure to the avatar when present, otherwise to the tip of the tail.
    let fixed = |columns: &[Column]| -> u8 {
        columns
            .iter()
            .map(|c| match c {
                Column::Px(n) => *n,
                _ => panic!("a flexible outer margin"),
            })
            .sum()
    };
    for left in [false, true] {
        let look = layout(left);
        for k in Kind::all().filter(|k| k.last && k.content != Content::Pictures) {
            let (_, m) = look.draws(k).unwrap();
            let [from, to] = m.panels[0].cell.across.map(usize::from);
            let edge = if k.own && !left {
                fixed(&m.columns[to..]) + 20
            } else {
                let first = m.face.as_ref().map_or(from, |f| usize::from(f.cell.across[0]));
                fixed(&m.columns[..first])
            };
            let expected = match (left, k.direct) {
                (true, _) => 6,
                (false, true) => 28,
                (false, false) => 20,
            };
            assert_eq!(edge, expected, "{k:?}");
        }
    }
}

#[test]
fn the_thread_label_cannot_size_the_bubble() {
    for left in [false, true] {
        let look = layout(left);
        for kind in Kind::all() {
            let (_, m) = look.draws(kind).unwrap();
            let thread = m.place(Part::Thread).unwrap();
            let [from, to] = thread.cell.across.map(usize::from);
            assert!(m.columns[from..to].iter().any(|c| matches!(c, Column::Rest(_))));
            assert_eq!(m.rows[usize::from(thread.cell.down[0])], Row::Fit);
            assert!(m.place(Part::Reactions).unwrap().cell.down[1] <= thread.cell.down[0]);
            assert!(m.panels.iter().all(|panel| !panel.cell.meets(thread.cell)));
        }
    }
}

#[test]
fn the_thread_button_follows_the_message_edge_in_both_layouts() {
    for left in [false, true] {
        let look = layout(left);
        for kind in Kind::all() {
            let (_, m) = look.draws(kind).unwrap();
            let thread = m.place(Part::Thread).unwrap();
            let content = m.place(Part::Files).unwrap().cell.across;
            if kind.own && !left {
                assert_eq!(thread.x, Align::End, "{kind:?}");
                assert_eq!(thread.cell.across[1], content[1]);
            } else {
                assert_eq!(thread.x, Align::Fill, "{kind:?}");
                assert_eq!(thread.cell.across[0], content[0]);
            }
        }
    }
}

#[test]
fn consecutive_bubbles_share_an_edge_and_only_the_last_has_a_tail() {
    for own in [false, true] {
        let row = |first, last| {
            drawn(Kind {
                first,
                last,
                ..alone(own, None)
            })
        };
        let (first, middle, last, single) = (row(true, false), row(false, false), row(false, true), row(true, true));
        assert_eq!(first.space, [6, 2]);
        assert_eq!(middle.space, [0, 2]);
        assert_eq!(first.columns, middle.columns);
        assert_eq!(first.columns, last.columns);
        assert_eq!(
            first.place(Part::Text).unwrap().cell.across,
            last.place(Part::Text).unwrap().cell.across
        );
        assert!(first.panels[0].shape.is_none() && middle.panels[0].shape.is_none());
        assert_eq!(
            middle.panels[0].round,
            if own { [16, 6, 6, 16] } else { [6, 16, 16, 6] }
        );
        assert!(last.panels[0].shape.is_some() && single.panels[0].shape.is_some());
        assert_ne!(last.panels[0].shape, single.panels[0].shape);
    }
}

#[test]
fn pictures_and_stickers_are_unframed_with_a_separate_time_badge() {
    let look = layout(false);
    for kind in Kind::all().filter(|k| k.content == Content::Pictures) {
        let (_, m) = look.draws(kind).unwrap();
        let stamp = m
            .lines
            .iter()
            .find(|l| l.items.iter().any(|i| matches!(i, Item::Time { .. })))
            .unwrap();
        let At::Cell(cell) = stamp.at else {
            panic!("missing media time")
        };
        assert!(m.panels.iter().all(|p| p.cell.down[0] >= cell.down[0]));
        assert_eq!(m.panels[0].cell, cell);
        for part in [Part::Files, Part::Voice] {
            let item = m.place(part).unwrap();
            assert!(item.cell.down[1] <= cell.down[0]);
            assert_eq!(item.cell.across[1], cell.across[1]);
            assert_eq!(item.pad, [0; 4]);
        }
        assert_eq!(m.place(Part::Files).unwrap().x, Align::Fill);
        assert_eq!(m.place(Part::Voice).unwrap().x, Align::Fill);
    }
}

#[test]
fn short_text_sizes_one_column_and_the_name_can_use_the_whole_bubble() {
    for left in [false, true] {
        let look = layout(left);
        for kind in Kind::all().filter(|k| k.content == Content::Words) {
            let (_, m) = look.draws(kind).unwrap();
            let text = m.place(Part::Text).unwrap();
            let [start, end] = text.cell.across;
            assert_eq!(end, start + 1, "{kind:?}");
            let Column::UpTo(width) = m.columns[usize::from(start)] else {
                panic!("text must size its own column");
            };
            assert!(width >= 408 + u16::from(text.pad[1] + text.pad[3]), "{kind:?}");
            if kind.first {
                let name = m
                    .lines
                    .iter()
                    .find(|l| l.items.iter().any(|i| matches!(i, Item::Name { .. })))
                    .unwrap();
                let At::Cell(cell) = name.at else {
                    panic!("missing author cell")
                };
                assert_eq!(cell.across, m.place(Part::Files).unwrap().cell.across);
                assert_eq!(name.pad[3], text.pad[3]);
            }
        }
    }
}

#[test]
fn time_and_checks_stay_beside_the_last_line_of_text() {
    for left in [false, true] {
        let look = layout(left);
        for kind in Kind::all().filter(|k| k.content == Content::Words) {
            let (_, m) = look.draws(kind).unwrap();
            let text = m.place(Part::Text).unwrap().cell;
            let stamp = m
                .lines
                .iter()
                .find(|l| l.items.iter().any(|i| matches!(i, Item::Time { .. })))
                .unwrap();
            let At::Cell(clock) = stamp.at else {
                panic!("a floating clock can wrap on its own")
            };
            assert_eq!(clock.down, text.down);
            assert_eq!(clock.across[0], text.across[1]);
            assert_eq!(clock.across[1], m.place(Part::Files).unwrap().cell.across[1]);
            assert_eq!((stamp.x, stamp.y), (Align::End, Align::End));
            assert_eq!(stamp.items.iter().any(|i| matches!(i, Item::Check { .. })), kind.own);
            assert!(m.panels[0].cell.meets(clock));
            // Allow for "11:59 AM" in Mostik's font and its 14 px receipt icon.
            let [from, to] = clock.across.map(usize::from);
            let room: u16 = m.columns[from..to]
                .iter()
                .map(|column| match column {
                    Column::Px(n) => u16::from(*n),
                    Column::UpTo(n) => *n,
                    Column::Rest(_) => panic!("a clock cannot take the rest of the feed"),
                })
                .sum();
            let time = match stamp.size {
                Some(13) => 57,
                Some(11) => 48,
                _ => panic!("check the clock width for this font size"),
            };
            let receipt = if kind.own { 14 + stamp.gap } else { 0 };
            assert!(
                room >= u16::from(time + receipt + stamp.pad[1] + stamp.pad[3]),
                "{kind:?}"
            );
        }
    }
}

#[test]
fn a_caption_and_its_photo_share_a_bubble_and_keep_the_controls_below() {
    for own in [true, false] {
        let m = drawn(alone(own, None));
        let files = m.place(Part::Files).unwrap();
        let text = m.place(Part::Text).unwrap();
        assert_eq!(files.cell.across[0], text.cell.across[0]);
        assert_eq!((files.pad[3], files.pad[1]), (0, 0));
        assert_eq!((text.pad[3], text.pad[1]), (if own { 11 } else { 9 }, 0));
        assert!(m.panels[0].cell.meets(files.cell) && m.panels[0].cell.meets(text.cell));
        let order = [Part::Quote, Part::Files, Part::Text, Part::Reactions, Part::Thread];
        let rows = order.map(|part| m.place(part).unwrap().cell.down);
        assert!(rows.windows(2).all(|pair| pair[0][1] <= pair[1][0]));
    }
}

#[test]
fn albums_have_no_gaps_or_overlaps_and_keep_picture_order() {
    let look = layout(false);
    for n in 2..=mostik_plugin_api::limits::MAX_ALBUM {
        let album = look.albums.iter().find(|a| a.pictures.len() == n).unwrap();
        let pictures = &album.pictures;
        assert!(pictures.iter().map(|p| (p.down[0], p.across[0])).is_sorted());
        for x in 0..album.columns {
            for y in 0..album.rows() {
                let tile = mostik_plugin_api::look::Cell::at(x, y);
                assert_eq!(
                    pictures.iter().filter(|c| c.meets(tile)).count(),
                    1,
                    "{n} pictures, {x}/{y}"
                );
            }
        }
    }
}

#[test]
fn the_voice_player_fits_in_a_standard_thread() {
    for left in [false, true] {
        let look = layout(left);
        for kind in Kind::all().filter(|k| k.content == Content::Other) {
            let (_, m) = look.draws(kind).unwrap();
            let voice = m.place(Part::Voice).unwrap();
            let [start, end] = voice.cell.across.map(usize::from);
            let spare: u16 = m.columns[..start]
                .iter()
                .chain(&m.columns[end..])
                .map(|column| match column {
                    Column::Px(n) => u16::from(*n),
                    Column::Rest(n) => u16::from((*n).min(40)),
                    Column::UpTo(n) => *n,
                })
                .sum();
            assert!(spare + u16::from(voice.pad[1] + voice.pad[3]) + 301 <= 400, "{kind:?}");
        }
    }
}
