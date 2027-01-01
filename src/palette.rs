//! Use the theme accent for outgoing messages. Mostik adjusts contrast against the chat and its text.

use mostik_plugin_api::look::Shadow;
use mostik_plugin_api::look::paint::{Color, Ground};
use mostik_plugin_api::scene::Theme;

pub struct Palette {
    pub own: Ground,
    pub theirs: Ground,
    pub names: Vec<Color>,
    pub incoming_time: Color,
    pub outgoing_time: Color,
    pub tick: Color,
    pub badge: Color,
    pub shadow: Option<Shadow>,
}

impl Palette {
    pub fn new(theme: &Theme, gradient: bool) -> Self {
        let pair = |day, night| Color::rgb(if theme.dark { night } else { day });
        // The host supplies the selected theme in both modes. Keep the hue in the read
        // marks as well, even when the bubble itself has to be toned down for contrast.
        let own = theme.accent;
        let tick = if theme.dark {
            theme.main.mix(Color::rgb(0xffffff), 0.48)
        } else {
            theme.main
        };
        let names = if theme.dark {
            [
                0xfb6169, 0x85de85, 0xf3bc5c, 0x65bdf3, 0xb48bf2, 0xff5694, 0x62d4e3, 0xfaa357,
            ]
        } else {
            [
                0xc03d33, 0x4fad2d, 0xd09306, 0x168acd, 0x8544d6, 0xcd4073, 0x2996ad, 0xce671b,
            ]
        };
        Self {
            own: if gradient {
                Ground::new([own.mix(theme.ground, 0.3), own.mix(theme.main, 0.24)], 180)
            } else {
                own.into()
            },
            theirs: if theme.dark {
                Color::rgb(0x182533)
            } else {
                theme.surface
            }
            .into(),
            names: names.map(Color::rgb).into(),
            incoming_time: pair(0xa0acb6, 0x6d7f8f),
            outgoing_time: tick.mix(theme.inks.muted, 0.42),
            tick,
            badge: pair(0xeaf0f4, 0x294158),
            shadow: (!theme.dark).then_some(Shadow {
                down: 1,
                blur: 1,
                color: Color::rgb(0x748ea2),
                part: 16,
            }),
        }
    }
}
