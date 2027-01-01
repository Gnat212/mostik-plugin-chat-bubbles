//! «Пузыри сообщений» / Message bubbles: a Telegram Desktop style for Mostik.
//!
//! Mostik asks the plugin for a look once: as the user turns it on, and again as the theme or the plugin's settings change.
//! The answer tells how each kind of message is drawn, and Mostik draws all messages by it without asking anew. The plugin
//! never sees a message, so it needs one permission only, and has no way to the chats or to the network.
//!
//! - `lib.rs`: what the plugin is, and its answers to Mostik;
//! - `palette.rs`: the colours, by the theme;
//! - `bubbles.rs`: the layout, by the kind of a message.

use mostik_plugin_api::guest::{self, Plugin, export_plugin};
use mostik_plugin_api::look::Kind;
use mostik_plugin_api::scene::Theme;
use mostik_plugin_api::{Lang, Look, Manifest, Permission, SettingDecl};

mod bubbles;
mod palette;

use palette::Palette;

/// The ID of the setting: whether the user's own bubbles have a gradient.
const GRADIENT: &str = "gradient";
/// API 7 does not disclose the window width. The user picks Telegram's wide layout manually.
const ALIGN_LEFT: &str = "align-left";

struct ChatBubbles;

impl Plugin for ChatBubbles {
    /// What the user sees in Preferences, and what the plugin may do.
    fn manifest() -> Manifest {
        let (name, description, gradient, about_gradient, left, about_left) = match guest::lang() {
            Lang::Ru => (
                "Пузыри сообщений",
                "Пузыри в стиле Telegram Desktop. Цвет ваших сообщений зависит от темы Мостика.",
                "Градиент",
                "Плавный переход цвета в ваших сообщениях.",
                "Свои сообщения слева",
                "Как в широком окне Telegram. Сообщения всех участников идут слева при любой ширине окна.",
            ),
            Lang::En => (
                "Message bubbles",
                "Telegram Desktop style bubbles. Your messages use the accent colour of your Mostik theme.",
                "Gradient",
                "Blend two colours in your outgoing messages.",
                "Show my messages on the left",
                "Align all messages on the left at any window width, like Telegram’s wide layout.",
            ),
        };
        Manifest {
            id: "chats.bubbles".into(),
            name: name.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            description: description.into(),
            icon: Some(guest::icon(include_bytes!("../icon.png"))),
            publisher: publisher().map(Into::into),
            permissions: vec![Permission::Looks],
            settings: vec![
                SettingDecl {
                    id: GRADIENT.into(),
                    title: gradient.into(),
                    description: about_gradient.into(),
                    default: false,
                },
                SettingDecl {
                    id: ALIGN_LEFT.into(),
                    title: left.into(),
                    description: about_left.into(),
                    default: false,
                },
            ],
            ..Manifest::default()
        }
    }

    /// How messages of each of `kinds` are drawn in `theme`.
    fn look(theme: &Theme, kinds: &[Kind]) -> Result<Look, String> {
        let settings = guest::settings()?;
        let on = |key| settings.get(key).copied().unwrap_or(false);
        let palette = Palette::new(theme, on(GRADIENT));
        Ok(bubbles::look(&palette, kinds, on(ALIGN_LEFT)))
    }
}

export_plugin!(ChatBubbles);

/// The publisher's key, the second line of `minisign.pub`: Mostik installs the module only with its signature by this
/// key, which every release has. None in a build with the feature `unsigned`, which installs with no signature.
fn publisher() -> Option<&'static str> {
    if cfg!(feature = "unsigned") {
        return None;
    }
    include_str!("../minisign.pub").lines().nth(1).map(str::trim)
}

#[cfg(test)]
mod tests;
