//! Port of BetterDiscord's WriteUpperCase: automatically capitalizes the
//! first letter of outgoing messages (and optionally sentences) while leaving
//! URLs, mentions, slash commands, and code spans untouched.

use crate::{Cx, Plugin, PluginMeta, SettingDef};
use discord::model::{Id, OutgoingMessage};

pub struct WriteUpperCase;

fn should_skip_token(word: &str) -> bool {
    word.starts_with("http://")
        || word.starts_with("https://")
        || word.starts_with("<@")
        || word.starts_with("<#")
        || word.starts_with("<:")
        || word.starts_with("<a:")
        || word.starts_with('/')
}

fn transform(text: &str, sentences: bool) -> String {
    if text.is_empty() || text.trim_start().starts_with("```") {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut cap_next = true;
    let mut in_code = false;
    let mut chars = text.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        if ch == '`' {
            if in_code {
                cap_next = false;
            }
            in_code = !in_code;
            out.push(ch);
            continue;
        }
        if !in_code && cap_next {
            if ch.is_whitespace() {
                out.push(ch);
                continue;
            }
            if should_skip_token(&text[i..]) {
                out.push_str(&text[i..].split_whitespace().next().unwrap_or(""));
                let len = text[i..].split_whitespace().next().map_or(0, str::len);
                while chars.peek().is_some_and(|(idx, _)| *idx < i + len) {
                    chars.next();
                }
                cap_next = false;
                continue;
            }
            if ch.is_alphabetic() {
                for up in ch.to_uppercase() {
                    out.push(up);
                }
            } else {
                out.push(ch);
            }
            cap_next = false;
            continue;
        }
        out.push(ch);
        if !in_code && sentences && matches!(ch, '.' | '!' | '?') {
            if let Some((_, next_c)) = chars.peek() {
                if next_c.is_whitespace() {
                    cap_next = true;
                }
            }
        }
    }
    out
}

impl Plugin for WriteUpperCase {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "WriteUpperCase",
            name: "WriteUpperCase",
            description: "Automatically capitalizes the first letter of messages you send.",
            authors: &["reddogs"],
            vencord_equivalent: Some("WriteUpperCase"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "sentences",
            "Capitalize every sentence",
            "Also capitalize the first letter after '.', '!', or '?'.",
            true,
        )]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        let sentences = cx.settings.bool("sentences");
        msg.content = transform(&msg.content, sentences);
        true
    }

    fn before_edit(&mut self, cx: &Cx, _channel: Id, content: &mut String) -> bool {
        let sentences = cx.settings.bool("sentences");
        *content = transform(content, sentences);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitalizes_sentences_and_skips_urls_and_code() {
        assert_eq!(transform("hello world. how are you?", true), "Hello world. How are you?");
        assert_eq!(transform("https://example.com hello", true), "https://example.com hello");
        assert_eq!(transform("`code` stays. next line", true), "`code` stays. Next line");
    }
}
