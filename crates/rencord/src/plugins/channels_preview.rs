//! Port of ChannelsPreview: hover any text channel in the server sidebar to
//! preview its most recent loaded messages.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "ChannelsPreview";

pub struct ChannelsPreview;

impl Plugin for ChannelsPreview {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "ChannelsPreview",
            description: "Shows a quick tooltip preview of recent messages when hovering text channels in the sidebar.",
            authors: &["reddogs"],
            vencord_equivalent: Some("ChannelsPreview"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "lines",
            "Preview lines",
            "Number of recent messages shown when hovering a channel.",
            "3",
            &[("1 message", "1"), ("2 messages", "2"), ("3 messages", "3")],
        )]
    }
}
