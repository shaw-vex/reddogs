//! Compact always-on-top transparent Discord-style voice overlay for games.
//! Renders only floating participant pills (avatar with green speaking ring + name + mute/APP marks)
//! over a transparent click-through viewport.

use super::{paint_avatar, paint_text_emoji};
use crate::app::RustCord;
use crate::style::{icon, icon_font};
use crate::voice_call::VOICE_GREEN;
use discord::model::Id;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Stroke};

const OVERLAY_W: f32 = 228.0;
const MAX_VISIBLE_USERS: usize = 8;
const MARGIN: f32 = 16.0;
const BOTTOM_MARGIN: f32 = 60.0;

#[derive(Clone)]
pub struct OverlayUser {
    pub id: Id,
    pub name: String,
    pub avatar: String,
    pub speaking: bool,
    pub muted: bool,
    pub deafened: bool,
    pub streaming: bool,
    pub bot: bool,
}

#[derive(Clone)]
struct OverlayData {
    users: Vec<OverlayUser>,
    large_avatars: bool,
    show_names: bool,
    opacity: f32,
}

/// Top-left position for the overlay stack on the primary monitor, given `corner` (0..=3).
pub fn overlay_position(monitor: egui::Vec2, card: egui::Vec2, corner: u8) -> egui::Pos2 {
    match corner {
        1 => pos2((monitor.x - card.x - MARGIN).max(MARGIN), MARGIN),
        2 => pos2(MARGIN, (monitor.y - card.y - BOTTOM_MARGIN).max(MARGIN)),
        3 => pos2((monitor.x - card.x - MARGIN).max(MARGIN), (monitor.y - card.y - BOTTOM_MARGIN).max(MARGIN)),
        _ => pos2(MARGIN, MARGIN),
    }
}

/// Draw the floating Discord-style transparent participant rows inside `origin..`.
pub fn paint_overlay_rows(ui: &egui::Ui, origin: egui::Pos2, max_w: f32, users: &[OverlayUser], large_avatars: bool, show_names: bool, opacity: f32) {
    let p = ui.painter();
    let av_size = if large_avatars { 30.0 } else { 22.0 };
    let row_h = if large_avatars { 36.0 } else { 28.0 };
    let gap = 4.0;
    let alpha = (opacity.clamp(0.0, 0.85) * 255.0).round() as u8;

    let mut y = origin.y;
    for u in users.iter().take(MAX_VISIBLE_USERS) {
        let show_name = show_names || u.speaking;
        let mut right = origin.x + max_w - 6.0;
        let row = Rect::from_min_size(pos2(origin.x, y), vec2(max_w, row_h));

        // Transparent floating pill background (only visible if opacity > 0 or speaking).
        if alpha > 0 || u.speaking {
            let pill_fill = if u.speaking {
                Color32::from_rgba_unmultiplied(0x18, 0x26, 0x1e, alpha.max(95))
            } else {
                Color32::from_rgba_unmultiplied(0x11, 0x12, 0x14, alpha)
            };
            let pill_w = if show_name { max_w } else { av_size + 10.0 };
            let pill = Rect::from_min_size(row.min, vec2(pill_w, row_h));
            p.rect_filled(pill, row_h / 2.0, pill_fill);
        }

        let av = Rect::from_center_size(pos2(row.left() + 5.0 + av_size / 2.0, row.center().y), vec2(av_size, av_size));
        if !u.avatar.is_empty() {
            paint_avatar(ui, av, Some(u.avatar.clone()), &u.name);
        } else {
            paint_avatar(ui, av, None, &u.name);
        }
        if u.speaking {
            p.circle_stroke(av.center(), av_size / 2.0 + 1.5, Stroke::new(2.0_f32, VOICE_GREEN));
        }

        if show_name {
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
            let text_left = av.right() + 8.0;
            let name_clip = ui.painter_at(Rect::from_min_max(pos2(text_left, row.top()), pos2(right, row.bottom())));
            let fg = if u.speaking { Color32::WHITE } else { Color32::from_rgb(0xe8, 0xea, 0xed) };
            // Subtle shadow keeps names legible over any game scene even at 0% opacity.
            paint_text_emoji(ui, &name_clip, pos2(text_left + 1.0, row.center().y + 1.0), &u.name, FontId::new(13.5, egui::FontFamily::Name(crate::style::BOLD.into())), Color32::from_black_alpha(180));
            paint_text_emoji(ui, &name_clip, pos2(text_left, row.center().y), &u.name, FontId::new(13.5, egui::FontFamily::Name(crate::style::BOLD.into())), fg);
        }
        y += row_h + gap;
    }
}

impl RustCord {
    /// True when the voice overlay should currently be drawn.
    pub fn voice_overlay_active(&self, ctx: &egui::Context) -> bool {
        if self.voice.is_none() || !self.voice_ui.prefs.overlay_enabled {
            return false;
        }
        let main_focused = ctx.input(|i| i.focused && i.viewport().minimized != Some(true));
        match self.voice_ui.prefs.overlay_mode {
            // Only while playing a game (RPC activity while unfocused OR fullscreen/borderless game window).
            0 => (!self.rpc_activities.is_empty() && !main_focused) || crate::tray::foreground_looks_like_game(self.hwnd),
            // Whenever reddogs itself is not focused.
            1 => !main_focused,
            // Always while in voice.
            _ => true,
        }
    }

    pub fn voice_overlay_ui(&self, ctx: &egui::Context) {
        if !self.voice_overlay_active(ctx) {
            return;
        }
        let Some(v) = self.voice.as_ref() else { return };
        let gid = v.guild;
        let me = self.store.me_id();

        let mut ids = self.store.voice.get(&v.channel).cloned().unwrap_or_default();
        if let Some(me_id) = me {
            if !ids.contains(&me_id) {
                ids.insert(0, me_id);
            }
        }
        let mut users: Vec<OverlayUser> = ids
            .into_iter()
            .filter_map(|uid| {
                let speaking = self.is_speaking(uid);
                if self.voice_ui.prefs.overlay_only_speaking && !speaking {
                    return None;
                }
                let user = if Some(uid) == me { self.store.me.clone() } else { self.store.users.get(&uid).cloned() };
                let nick = self.store.nick_in(gid, Some(v.channel), uid);
                let name = nick.or_else(|| user.as_ref().map(|u| u.display_name().to_string())).unwrap_or_else(|| "Loading…".into());
                let avatar = user.as_ref().map(|u| u.avatar_or_default(64)).unwrap_or_default();
                let flags = self.store.voice_flags.get(&uid).copied().unwrap_or_default();
                let (muted, deafened) = if Some(uid) == me { (self.self_mute || self.self_deaf, self.self_deaf) } else { (flags.muted, flags.deafened) };
                let streaming = if Some(uid) == me { self.go_live.as_ref().is_some_and(|g| g.channel == v.channel) } else { flags.streaming };
                let bot = user.as_ref().is_some_and(|u| u.bot);
                Some(OverlayUser { id: uid, name, avatar, speaking, muted, deafened, streaming, bot })
            })
            .collect();

        if users.is_empty() {
            return;
        }

        // Keep active speakers first.
        users.sort_by_key(|u| (!u.speaking, !u.streaming, Some(u.id) != me));

        let large = self.voice_ui.prefs.overlay_large_avatars;
        let row_h = if large { 36.0 } else { 28.0 };
        let shown = users.len().min(MAX_VISIBLE_USERS);
        let h = (shown as f32) * (row_h + 4.0) + 4.0;
        let monitor = ctx.input(|i| i.viewport().monitor_size).unwrap_or(vec2(1920.0, 1080.0));
        let pos = overlay_position(monitor, vec2(OVERLAY_W, h), self.voice_ui.prefs.overlay_corner);
        let data = OverlayData {
            users,
            large_avatars: large,
            show_names: self.voice_ui.prefs.overlay_show_names,
            opacity: self.voice_ui.prefs.overlay_opacity,
        };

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
                paint_overlay_rows(ui, pos2(rect.left() + 4.0, rect.top() + 2.0), OVERLAY_W - 8.0, &data.users, data.large_avatars, data.show_names, data.opacity);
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
        let card = vec2(228.0, 140.0);
        assert_eq!(overlay_position(mon, card, 0), pos2(16.0, 16.0));
        assert_eq!(overlay_position(mon, card, 1), pos2(1920.0 - 228.0 - 16.0, 16.0));
        assert_eq!(overlay_position(mon, card, 2), pos2(16.0, 1080.0 - 140.0 - 60.0));
        assert_eq!(overlay_position(mon, card, 3), pos2(1920.0 - 228.0 - 16.0, 1080.0 - 140.0 - 60.0));
    }
}
