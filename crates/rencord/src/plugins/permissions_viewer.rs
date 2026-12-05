//! Port of PermissionsViewer: displays a member's resolved server permissions
//! on their server profile popout.

use crate::{Plugin, PluginMeta};
use discord::model::permissions;

pub const ID: &str = "PermissionsViewer";

pub struct PermissionsViewer;

const LABELS: &[(u64, &str)] = &[
    (permissions::ADMINISTRATOR, "Administrator"),
    (permissions::MANAGE_GUILD, "Manage Server"),
    (permissions::MANAGE_ROLES, "Manage Roles"),
    (permissions::MANAGE_CHANNELS, "Manage Channels"),
    (permissions::MUTE_MEMBERS, "Mute Members"),
    (permissions::DEAFEN_MEMBERS, "Deafen Members"),
    (permissions::MOVE_MEMBERS, "Move Members"),
    (permissions::CHANGE_NICKNAME, "Change Nickname"),
    (permissions::CREATE_INSTANT_INVITE, "Create Invite"),
    (permissions::VIEW_CHANNEL, "View Channels"),
    (permissions::SEND_MESSAGES, "Send Messages"),
    (permissions::ATTACH_FILES, "Attach Files"),
    (permissions::USE_EXTERNAL_EMOJIS, "External Emojis"),
];

/// Return human-readable permission labels for a resolved guild bitmask.
pub fn labels_for(mask: u64) -> Vec<&'static str> {
    if mask & permissions::ADMINISTRATOR != 0 {
        return vec!["Administrator (All Permissions)"];
    }
    LABELS
        .iter()
        .filter_map(|(bit, name)| ((mask & bit) != 0).then_some(*name))
        .collect()
}

impl Plugin for PermissionsViewer {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "PermissionsViewer",
            description: "Shows a member's resolved server permissions inside their server profile card.",
            authors: &["reddogs"],
            vencord_equivalent: Some("PermissionsViewer"),
            default_enabled: false,
        }
    }
}
