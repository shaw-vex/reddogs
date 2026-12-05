//! Port of PinDMs: locally pin extra Direct Message conversations to the top
//! of your DM list via right-click.

use crate::{Plugin, PluginMeta, SettingDef};
use discord::model::Id;

pub const ID: &str = "PinDMs";

pub struct PinDMs;

/// Parse locally pinned DM channel IDs stored in plugin settings.
pub fn pinned_ids(list: &[String]) -> Vec<Id> {
    list.iter().filter_map(|s| s.trim().parse::<u64>().ok().map(Id)).collect()
}

impl Plugin for PinDMs {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "PinDMs",
            description: "Pin extra Direct Messages to the top of your DM sidebar locally (persisted even across sessions).",
            authors: &["reddogs"],
            vencord_equivalent: Some("PinDMs"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::text(
            "pinned",
            "Pinned DM channel IDs",
            "Comma-separated DM channel IDs pinned locally.",
            "123456789012345678, …",
            false,
        )]
    }
}
