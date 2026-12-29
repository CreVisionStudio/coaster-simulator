//! Custom render-quality pipeline: frame-time driven tiers with hysteresis.
//!
//! The simulation keeps running at full rate; only the shadow pipeline
//! (map resolution, cascade count, shadow distance) scales. Each tier has
//! its own frame-time thresholds with a wide hysteresis gap, tuned so a
//! device running at 10-20fps settles in the middle tiers instead of being
//! pinned to the roughest one: Low is only for sustained sub-15fps, and
//! even Low keeps two cascades so near shadows stay readable. Degrading
//! sheds far cascades/distance before map resolution, which is the least
//! noticeable order. `COASTER_QUALITY=high|balanced|eco|low` pins a tier,
//! `auto` (the default) adapts. Android starts at Balanced because mobile
//! GPUs pay much more for 2048px x 4-cascade shadow maps.
use bevy::{
    light::{CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    prelude::*,
};

const DEGRADE_FRAMES: u32 = 90;
const RECOVER_FRAMES: u32 = 600;
const COOLDOWN_FRAMES: u32 = 240;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    High,
    Balanced,
    Eco,
    Low,
}
impl Tier {
    fn shadow_size(self) -> usize {
        match self {
            Tier::High => 2048,
            Tier::Balanced | Tier::Eco => 1024,
            Tier::Low => 512,
        }
    }
    fn cascades(self) -> CascadeShadowConfig {
        let (num_cascades, maximum_distance, first_cascade_far_bound) = match self {
            Tier::High => (4, 150., 10.),
            Tier::Balanced => (3, 120., 10.),
            Tier::Eco => (2, 90., 12.),
            // Two cascades even at Low: a single 60m cascade made near
            // shadows ~12cm/texel; 512px over a 10m first cascade is ~2cm.
            Tier::Low => (2, 70., 10.),
        };
        CascadeShadowConfigBuilder {
            num_cascades,
            maximum_distance,
            first_cascade_far_bound,
            ..default()
        }
        .build()
    }
    fn worse(self) -> Self {
        match self {
            Tier::High => Tier::Balanced,
            Tier::Balanced => Tier::Eco,
            _ => Tier::Low,
        }
    }
    fn better(self) -> Self {
        match self {
            Tier::Low => Tier::Eco,
            Tier::Eco => Tier::Balanced,
            _ => Tier::High,
        }
    }
    /// Smoothed frame time above which this tier steps down (~45/25/15fps).
    fn degrade_above(self) -> f32 {
        match self {
            Tier::High => 0.022,
            Tier::Balanced => 0.040,
            Tier::Eco => 0.066,
            Tier::Low => f32::INFINITY,
        }
    }
    /// Smoothed frame time below which this tier steps back up. The gap to
    /// the next tier's degrade threshold is the hysteresis band.
    fn recover_below(self) -> f32 {
        match self {
            Tier::High => 0.,
            Tier::Balanced => 0.018,
            Tier::Eco => 0.033,
            Tier::Low => 0.050,
        }
    }
}

#[derive(Resource)]
pub struct Quality {
    tier: Tier,
    auto: bool,
    ema: f32,
    over: u32,
    under: u32,
    cooldown: u32,
    applied: Option<Tier>,
}
impl Default for Quality {
    fn default() -> Self {
        let (tier, auto) = match std::env::var("COASTER_QUALITY").as_deref() {
            Ok("high") => (Tier::High, false),
            Ok("balanced") => (Tier::Balanced, false),
            Ok("eco") => (Tier::Eco, false),
            Ok("low") => (Tier::Low, false),
            _ if cfg!(target_os = "android") => (Tier::Balanced, true),
            _ => (Tier::High, true),
        };
        Self {
            tier,
            auto,
            ema: 1. / 30.,
            over: 0,
            under: 0,
            cooldown: 0,
            applied: None,
        }
    }
}
impl Quality {
    /// Feed one frame time; returns true when the tier changed.
    fn tick(&mut self, dt: f32) -> bool {
        if !self.auto || dt <= 0. || dt > 0.25 {
            return false;
        }
        self.ema += (dt - self.ema) * 0.05;
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return false;
        }
        if self.ema > self.tier.degrade_above() {
            self.over += 1;
            self.under = 0;
        } else if self.ema < self.tier.recover_below() {
            self.under += 1;
            self.over = 0;
        } else {
            self.over = 0;
            self.under = 0;
        }
        let next = if self.over >= DEGRADE_FRAMES && self.tier != Tier::Low {
            Some(self.tier.worse())
        } else if self.under >= RECOVER_FRAMES && self.tier != Tier::High {
            Some(self.tier.better())
        } else {
            None
        };
        match next {
            Some(tier) => {
                self.tier = tier;
                self.over = 0;
                self.under = 0;
                self.cooldown = COOLDOWN_FRAMES;
                true
            }
            None => false,
        }
    }
}

pub fn update(
    time: Res<Time>,
    mut quality: ResMut<Quality>,
    mut shadow_map: ResMut<DirectionalLightShadowMap>,
    mut sun: Single<&mut CascadeShadowConfig>,
) {
    quality.tick(time.delta_secs());
    if quality.applied != Some(quality.tier) {
        quality.applied = Some(quality.tier);
        shadow_map.size = quality.tier.shadow_size();
        **sun = quality.tier.cascades();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn auto(tier: Tier) -> Quality {
        Quality {
            tier,
            auto: true,
            ..Quality::default()
        }
    }
    #[test]
    fn degrades_under_sustained_load_and_recovers_slowly() {
        let mut q = auto(Tier::High);
        // 30fps: drops out of High but is not bad enough for Eco/Low.
        for _ in 0..600 {
            q.tick(1. / 30.);
        }
        assert_eq!(q.tier, Tier::Balanced);
        // Sustained 10fps eventually reaches Low.
        for _ in 0..2000 {
            q.tick(1. / 10.);
        }
        assert_eq!(q.tier, Tier::Low);
        // Fast frames alone do not bounce it straight back up.
        for _ in 0..300 {
            q.tick(1. / 240.);
        }
        assert_eq!(q.tier, Tier::Low);
        // Sustained headroom eventually recovers one tier at a time.
        for _ in 0..4000 {
            q.tick(1. / 240.);
        }
        assert_eq!(q.tier, Tier::High);
    }
    #[test]
    fn handheld_fps_settles_above_low() {
        // A phone/tablet at a steady 18fps should sit in Eco, not Low.
        let mut q = auto(Tier::Balanced);
        for _ in 0..3000 {
            q.tick(1. / 18.);
        }
        assert_eq!(q.tier, Tier::Eco);
    }
    #[test]
    fn pinned_tier_never_changes() {
        let mut q = Quality {
            tier: Tier::High,
            auto: false,
            ..Quality::default()
        };
        for _ in 0..5000 {
            assert!(!q.tick(1. / 10.));
        }
        assert_eq!(q.tier, Tier::High);
    }
    #[test]
    fn shadow_sizes_are_powers_of_two() {
        for tier in [Tier::High, Tier::Balanced, Tier::Eco, Tier::Low] {
            assert!(tier.shadow_size().is_power_of_two());
        }
    }
}
