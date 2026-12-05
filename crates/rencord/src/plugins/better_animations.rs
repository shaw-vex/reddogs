//! Native motion controls inspired by BetterAnimations: tunes reddogs's
//! popout, modal, and transition animation pacing.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "BetterAnimations";

pub struct BetterAnimations;

impl Plugin for BetterAnimations {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "BetterAnimations",
            description: "Controls smooth native egui popout/modal transition speed (CSS/DOM animations are not used natively).",
            authors: &["reddogs"],
            vencord_equivalent: Some("BetterAnimations"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "speed",
            "Transition speed",
            "Animation speed multiplier for floating menus, popouts, and modals.",
            "1.0",
            &[("Fast (0.6x)", "0.6"), ("Normal (1.0x)", "1.0"), ("Smooth (1.5x)", "1.5")],
        )]
    }
}
