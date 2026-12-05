//! Built-in Rencord plugins. To add one: implement [`crate::Plugin`] in a new
//! module and register it in [`builtin`].

pub mod better_animations;
pub mod channels_preview;
mod clear_urls;
pub mod fake_deafen;
mod free_emojis;
mod message_logger;
pub mod message_select;
mod no_reply_mention;
pub mod permissions_viewer;
pub mod pin_dms;
pub mod read_all;
mod silent_typing;
mod text_replace;
pub mod translator;
mod write_upper_case;

pub use better_animations::BetterAnimations;
pub use channels_preview::ChannelsPreview;
pub use clear_urls::ClearUrls;
pub use fake_deafen::FakeDeafen;
pub use free_emojis::FreeEmojis;
pub use message_logger::MessageLogger;
pub use message_select::MessageSelect;
pub use no_reply_mention::NoReplyMention;
pub use permissions_viewer::PermissionsViewer;
pub use pin_dms::PinDMs;
pub use read_all::ReadAllNotificationsButton;
pub use silent_typing::SilentTyping;
pub use text_replace::TextReplace;
pub use translator::Translator;
pub use write_upper_case::WriteUpperCase;

use crate::Plugin;

pub fn builtin() -> Vec<Box<dyn Plugin>> {
    vec![
        Box::new(MessageLogger),
        Box::new(ClearUrls),
        Box::new(MessageSelect),
        Box::new(SilentTyping),
        Box::new(NoReplyMention),
        Box::new(TextReplace),
        Box::new(WriteUpperCase),
        Box::new(FreeEmojis),
        Box::new(FakeDeafen),
        Box::new(ReadAllNotificationsButton),
        Box::new(PinDMs),
        Box::new(Translator),
        Box::new(PermissionsViewer),
        Box::new(ChannelsPreview),
        Box::new(BetterAnimations),
    ]
}
