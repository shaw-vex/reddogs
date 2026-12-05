//! Port of DiscordFreeEmojis: converts custom emojis (`<:name:id>` and
//! `<a:name:id>`) in outgoing messages into Discord CDN image links so they
//! render even without Nitro.

use crate::{Cx, Plugin, PluginMeta, SettingDef};
use discord::model::{Id, OutgoingMessage};
use regex::Regex;
use std::sync::OnceLock;

pub struct FreeEmojis;

fn emoji_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"<(a?):[A-Za-z0-9_~]+:(\d{15,22})>").expect("valid emoji regex"))
}

fn rewrite(text: &str, size: &str, only_animated: bool) -> String {
    if !text.contains('<') {
        return text.to_string();
    }
    let re = emoji_re();
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    let mut in_code = false;
    for (idx, ch) in text.char_indices() {
        if ch == '`' {
            let chunk = &text[last..idx];
            if in_code {
                out.push_str(chunk);
            } else {
                out.push_str(&replace_emojis(chunk, re, size, only_animated));
            }
            out.push('`');
            last = idx + 1;
            in_code = !in_code;
        }
    }
    let tail = &text[last..];
    if in_code {
        out.push_str(tail);
    } else {
        out.push_str(&replace_emojis(tail, re, size, only_animated));
    }
    out
}

fn replace_emojis(chunk: &str, re: &Regex, size: &str, only_animated: bool) -> String {
    re.replace_all(chunk, |caps: &regex::Captures| {
        let animated = &caps[1] == "a";
        if only_animated && !animated {
            return caps[0].to_string();
        }
        let id = &caps[2];
        let ext = if animated { "gif" } else { "webp" };
        format!("https://cdn.discordapp.com/emojis/{id}.{ext}?size={size}&quality=lossless")
    })
    .into_owned()
}

impl Plugin for FreeEmojis {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "FreeEmojis",
            name: "FreeEmojis",
            description: "Converts custom Nitro/external emojis (<:name:id>) in sent messages into Discord CDN links.",
            authors: &["reddogs"],
            vencord_equivalent: Some("FakeNitro / FreeEmojis"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::select(
                "size",
                "Emoji size",
                "Size parameter used in the CDN emoji link.",
                "48",
                &[("48 px", "48"), ("64 px", "64"), ("96 px", "96"), ("128 px", "128")],
            ),
            SettingDef::bool(
                "onlyAnimated",
                "Only animated emojis",
                "Only convert animated (<a:...>) emojis and keep static custom emojis as text.",
                false,
            ),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        let size = cx.settings.text("size");
        let size = if size.is_empty() { "48" } else { &size };
        let only_animated = cx.settings.bool("onlyAnimated");
        msg.content = rewrite(&msg.content, size, only_animated);
        true
    }

    fn before_edit(&mut self, cx: &Cx, _channel: Id, content: &mut String) -> bool {
        let size = cx.settings.text("size");
        let size = if size.is_empty() { "48" } else { &size };
        let only_animated = cx.settings.bool("onlyAnimated");
        *content = rewrite(content, size, only_animated);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_custom_emojis_and_skips_code() {
        let out = rewrite("hi <a:wave:123456789012345678> `<:keep:123456789012345678>`", "48", false);
        assert_eq!(
            out,
            "hi https://cdn.discordapp.com/emojis/123456789012345678.gif?size=48&quality=lossless `<:keep:123456789012345678>`"
        );
    }
}
