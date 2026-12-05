//! Port of FakeDeafen: reports deafened & muted voice state to Discord while
//! keeping local voice audio (and optionally your microphone) active.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "FakeDeafen";

pub struct FakeDeafen;

impl Plugin for FakeDeafen {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "FakeDeafen",
            description: "Appear deafened & muted to others in voice channels while still hearing audio (toggle here or right-click Deafen).",
            authors: &["reddogs"],
            vencord_equivalent: Some("FakeDeafen"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "keepMic",
            "Keep microphone live",
            "Continue transmitting your mic (when not muted) while appearing deafened.",
            true,
        )]
    }
}
