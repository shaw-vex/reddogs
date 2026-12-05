//! Port of Translator: adds a "Translate" action to the message right-click
//! menu and displays translated text inline under the message.

use crate::{Cx, MessageAction, Plugin, PluginMeta, SettingDef};
use discord::model::Message;

pub const ID: &str = "Translator";
pub const ACTION_TRANSLATE: &str = "translate";

pub struct Translator;

impl Plugin for Translator {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "Translator",
            description: "Adds a 'Translate' option to message context menus and shows the translation inline.",
            authors: &["reddogs"],
            vencord_equivalent: Some("Translate"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "targetLanguage",
            "Target language",
            "Language to translate messages into.",
            "en",
            &[
                ("English", "en"),
                ("Tamil", "ta"),
                ("Hindi", "hi"),
                ("Spanish", "es"),
                ("French", "fr"),
                ("German", "de"),
                ("Japanese", "ja"),
                ("Korean", "ko"),
                ("Chinese (Simplified)", "zh-CN"),
                ("Arabic", "ar"),
                ("Portuguese", "pt"),
                ("Russian", "ru"),
            ],
        )]
    }

    fn message_actions(&self, _cx: &Cx, msg: &Message) -> Vec<MessageAction> {
        if msg.content.trim().is_empty() {
            return Vec::new();
        }
        vec![MessageAction {
            id: ACTION_TRANSLATE,
            label: "Translate".into(),
            danger: false,
        }]
    }
}
