//! Compact always-on-top translucent voice overlay for games and background work.
//! Shows the active voice channel, participant count, speaking rings, and mute/bot marks
//! via a click-through transparent egui viewport.

use super::{paint_avatar, paint_text_emoji};
use crate::app::RustCord;
use crate::style::{icon, icon_font};
use crate::voice_call::VOICE_GREEN;
use discord::model::Id;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Stroke};

const OVERLAY_W: f32 = 248.0;
const MAX_VISIBLE_USERS: usize = 8;
const MARGIN: f32 = 16.0;
const BOTTOM_MARGIN: f32 = 60.0;

#[derive(Clone)]
struct OverlayUser {
    id: Id,
    name: String,
    avatar: String,
    speaking: bool,
    muted: bool,
    deafened: bool,
    streaming: bool,
    bot: bool,
}

#[derive(Clone)]
struct OverlayData {
    channel_name: String,
    total_count: usize,
    users: Vec<OverlayUser>,
}

/// Top-left position for the overlay card on the primary monitor, given `corner` (0..=3).
pub fn overlay_position(monitor: egui::Vec2, card: egui::Vec2, corner: u8) -> egui::Pos2 {
    match corner {
        1 => pos2((monitor.x - card.x - MARGIN).max(MARGIN), MARGIN),
        2 => pos2(MARGIN, (monitor.y - card.y - BOTTOM_MARGIN).max(MARGIN)),
        3 => pos2((monitor.x - card.x - MARGIN).max(MARGIN), (monitor.y - card.y - BOTTOM_MARGIN).max(MARGIN)),
        _ => pos2(MARGIN, MARGIN),
    }
}

impl RustCord {
    /// True when the voice overlay should currently be drawn.
    pub fn voice_overlay_active(&self, ctx: &egui::Context) -> bool {
        if self.voice.is_none() || !self.voice_ui.prefs.overlay_enabled {
            return false;
        }
        if self.voice_ui.prefs.overlay_always {
            return true;
        }
        let main_focused = ctx.input(|i| i.focused && i.viewport().minimized != Some(true));
        !main_focused
    }

    pub fn voice_overlay_ui(&self, ctx: &egui::Context) {
        if !self.voice_overlay_active(ctx) {
            return;
        }
        let Some(v) = self.voice.as_ref() else { return };
        let ch_name = self.store.channels.get(&v.channel).map(crate::store::Store::channel_label).unwrap_or_else(|| "Voice Call".into());
        let gid = v.guild;
        let me = self.store.me_id();

        let mut ids = self.store.voice.get(&v.channel).cloned().unwrap_or_default();
        if let Some(me_id) = me {
            if !ids.contains(&me_id) {
                ids.insert(0, me_id);
            }
        }
        let total_count = ids.len();
        let mut users: Vec<OverlayUser> = ids
            .into_iter()
            .map(|uid| {
                let user = if Some(uid) == me { self.store.me.clone() } else { self.store.users.get(&uid).cloned() };
                let nick = self.store.nick_in(gid, Some(v.channel), uid);
                let name = nick.or_else(|| user.as_ref().map(|u| u.display_name().to_string())).unwrap_or_else(|| "Loading…".into());
                let avatar = user.as_ref().map(|u| u.avatar_or_default(64)).unwrap_or_default();
                let flags = self.store.voice_flags.get(&uid).copied().unwrap_or_default();
                let (muted, deafened) = if Some(uid) == me { (self.self_mute || self.self_deaf, self.self_deaf) } else { (flags.muted, flags.deafened) };
                let speaking = self.is_speaking(uid);
                let streaming = if Some(uid) == me { self.go_live.as_ref().is_some_and(|g| g.channel == v.channel) } else { flags.streaming };
                let bot = user.as_ref().is_some_and(|u| u.bot);
                OverlayUser { id: uid, name, avatar, speaking, muted, deafened, streaming, bot }
            })
            .collect();

        // Keep speakers, bots playing audio, and live streamers at the top.
        users.sort_by_key(|u| (!u.speaking, !u.streaming, Some(u.id) != me));

        let shown = users.len().min(MAX_VISIBLE_USERS);
        let extra = total_count.saturating_sub(shown);
        let h = 38.0 + (shown.max(1) as f32) * 28.0 + if extra > 0 { 22.0 } else { 8.0 };
        let monitor = ctx.input(|i| i.viewport().monitor_size).unwrap_or(vec2(1920.0, 1080.0));
        let pos = overlay_position(monitor, vec2(OVERLAY_W, h), self.voice_ui.prefs.overlay_corner);
        let data = OverlayData { channel_name: ch_name, total_count, users };

        let builder = egui::ViewportBuilder::default()
            .with_title("reddogs Voice Overlay")
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_mouse_passthrough(true)
            .with_taskbar(false)
            .with_resizable(false)
            .with_active(false)
            .with_inner_size([OVERLAY_W, h])
            .with_position(pos);

        ctx.show_viewport_deferred(egui::ViewportId::from_hash_of("reddogs_voice_overlay"), builder, move |ctx, _class| {
            egui::CentralPanel::default().frame(egui::Frame::none().fill(Color32::TRANSPARENT)).show(ctx, |ui| {
                let rect = ui.max_rect();
                let p = ui.painter();
                p.rect(rect, 10.0, Color32::from_rgba_unmultiplied(0x14, 0x15, 0x19, 215), Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 28)));

                // Header: signal icon + channel name + member count pill.
                let hdr = Rect::from_min_size(rect.min + vec2(10.0, 6.0), vec2(rect.width() - 20.0, 24.0));
                p.circle_filled(pos2(hdr.left() + 6.0, hdr.center().y), 4.0, VOICE_GREEN);
                let count_text = format!("{} in VC", data.total_count);
                let count_galley = p.layout_no_wrap(count_text, FontId::new(11.0, egui::FontFamily::Name(crate::style::BOLD.into())), Color32::from_rgb(0xb5, 0xba, 0xc1));
                let pill_w = count_galley.size().x + 12.0;
                let pill = Rect::from_min_size(pos2(hdr.right() - pill_w, hdr.center().y - 9.0), vec2(pill_w, 18.0));
                p.rect_filled(pill, 9.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18));
                p.galley(pill.center() - count_galley.size() / 2.0, count_galley, Color32::WHITE);

                let title_clip = ui.painter_at(Rect::from_min_max(pos2(hdr.left() + 14.0, hdr.top()), pos2(pill.left() - 6.0, hdr.bottom())));
                paint_text_emoji(ui, &title_clip, pos2(hdr.left() + 14.0, hdr.center().y), &data.channel_name, FontId::new(12.5, egui::FontFamily::Name(crate::style::BOLD.into())), Color32::WHITE);

                p.hline(egui::Rangef::new(rect.left() + 8.0, rect.right() - 8.0), hdr.bottom() + 3.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 18)));

                let mut y = hdr.bottom() + 6.0;
                for u in data.users.iter().take(MAX_VISIBLE_USERS) {
                    let row = Rect::from_min_size(pos2(rect.left() + 8.0, y), vec2(rect.width() - 16.0, 26.0));
                    if u.speaking {
                        p.rect_filled(row, 6.0, Color32::from_rgba_unmultiplied(0x23, 0xa5, 0x5a, 34));
                    }
                    let av = Rect::from_center_size(pos2(row.left() + 14.0, row.center().y), vec2(20.0, 20.0));
                    if !u.avatar.is_empty() {
                        paint_avatar(ui, av, Some(u.avatar.clone()), &u.name);
                    } else {
                        paint_avatar(ui, av, None, &u.name);
                    }
                    if u.speaking {
                        p.circle_stroke(av.center(), 11.0, Stroke::new(2.0_f32, VOICE_GREEN));
                    }
                    let mut right = row.right() - 4.0;
                    if u.deafened {
                        p.text(pos2(right - 7.0, row.center().y), Align2::CENTER_CENTER, icon::DEAFENED, icon_font(12.0), Color32::from_rgb(0xf2, 0x3f, 0x43));
                        right -= 18.0;
                    } else if u.muted {
                        p.text(pos2(right - 7.0, row.center().y), Align2::CENTER_CENTER, icon::MIC_OFF, icon_font(12.0), Color32::from_rgb(0xf2, 0x3f, 0x43));
                        right -= 18.0;
                    }
                    if u.streaming {
                        let g = p.layout_no_wrap("LIVE".into(), FontId::new(9.0, egui::FontFamily::Name(crate::style::BOLD.into())), Color32::WHITE);
                        let lp = Rect::from_min_max(pos2(right - g.size().x - 8.0, row.center().y - 7.0), pos2(right, row.center().y + 7.0));
                        p.rect_filled(lp, 6.0, Color32::from_rgb(0xda, 0x37, 0x3c));
                        p.galley(lp.center() - g.size() / 2.0, g, Color32::WHITE);
                        right = lp.left() - 4.0;
                    }
                    if u.bot {
                        let g = p.layout_no_wrap("APP".into(), FontId::new(9.0, egui::FontFamily::Name(crate::style::BOLD.into())), Color32::WHITE);
                        let ap = Rect::from_min_max(pos2(right - g.size().x - 6.0, row.center().y - 7.0), pos2(right, row.center().y + 7.0));
                        p.rect_filled(ap, 4.0, Color32::from_rgb(0x58, 0x65, 0xf2));
                        p.galley(ap.center() - g.size() / 2.0, g, Color32::WHITE);
                        right = ap.left() - 4.0;
                    }
                    let fg = if u.speaking { Color32::WHITE } else { Color32::from_rgb(0xdc, 0xde, 0xe2) };
                    let name_clip = ui.painter_at(Rect::from_min_max(pos2(av.right() + 7.0, row.top()), pos2(right, row.bottom())));
                    paint_text_emoji(ui, &name_clip, pos2(av.right() + 7.0, row.center().y), &u.name, FontId::proportional(13.0), fg);
                    y += 28.0;
                }
                if extra > 0 {
                    p.text(pos2(rect.left() + 12.0, y + 8.0), Align2::LEFT_CENTER, format!("+{extra} more in voice"), FontId::proportional(11.5), Color32::from_rgb(0x94, 0x9b, 0xa4));
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_anchors_in_four_corners() {
        let mon = vec2(1920.0, 1080.0);
        let card = vec2(248.0, 140.0);
        assert_eq!(overlay_position(mon, card, 0), pos2(16.0, 16.0));
        assert_eq!(overlay_position(mon, card, 1), pos2(1920.0 - 248.0 - 16.0, 16.0));
        assert_eq!(overlay_position(mon, card, 2), pos2(16.0, 1080.0 - 140.0 - 60.0));
        assert_eq!(overlay_position(mon, card, 3), pos2(1920.0 - 248.0 - 16.0, 1080.0 - 140.0 - 60.0));
    }
}
