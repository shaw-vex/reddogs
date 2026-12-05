//! Port of ReadAllNotificationsButton: adds a "Read All" button above your
//! server list to mark all unread servers and DMs as read at once.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "ReadAllNotificationsButton";

pub struct ReadAllNotificationsButton;

impl Plugin for ReadAllNotificationsButton {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "ReadAllNotificationsButton",
            description: "Adds a 'Read All' button to the server sidebar to clear all unread servers and DMs at once.",
            authors: &["reddogs"],
            vencord_equivalent: Some("ReadAllNotificationsButton"),
            default_enabled: false,
        }
    }
}
