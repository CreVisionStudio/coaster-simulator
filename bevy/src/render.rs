//! Custom render-quality pipeline: frame-time driven tiers with hysteresis.
//!
//! The simulation keeps running at full rate; only the shadow pipeline
//! (map resolution, cascade count, shadow distance) scales. Degrade when
//! the smoothed frame time stays above 107% of the 60fps budget, recover
//! only after it stays below 84% for a long stretch, so the tier does not
//! oscillate. `COASTER_QUALITY=high|balanced|low` pins a tier, `auto`
//! (the default) adapts. Android starts at Balanced because mobile GPUs
//! pay much more for 2048px x 4-cascade shadow maps.
use bevy::{
    light::{CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    prelude::*,
};

const BUDGET: f32 = 1. / 60.;
const DEGRADE: f32 = 1.07;
const RECOVER: f32 = 0.84;
const DEGRADE_FRAMES: u32 = 45;
const RECOVER_FRAMES: u32 = 600;
const COOLDOWN_FRAMES: u32 = 240;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    High,
    Balanced,
    Low,
}
impl Tier {
    fn shadow_size(self) -> usize {
        match self {
            Tier::High => 2048,
            Tier::Balanced => 1024,
            Tier::Low => 512,
        }
    }
    fn cascades(self) -> CascadeShadowConfig {
        let (num_cascades, maximum_distance, first_cascade_far_bound) = match self {
            Tier::High => (4, 150., 10.),
            Tier::Balanced => (2, 100., 12.),
            Tier::Low => (1, 60., 60.),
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
            _ => Tier::Low,
        }
    }
    fn better(self) -> Self {
        match self {
            Tier::Low => Tier::Balanced,
            _ => Tier::High,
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
            Ok("low") => (Tier::Low, false),
            _ if cfg!(target_os = "android") => (Tier::Balanced, true),
            _ => (Tier::High, true),
        };
        Self {
            tier,
            auto,
            ema: BUDGET,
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
        if self.ema > BUDGET * DEGRADE {
            self.over += 1;
            self.under = 0;
        } else if self.ema < BUDGET * RECOVER {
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
        // 30fps frames: EMA crosses 107% of budget and the tier drops.
        for _ in 0..600 {
            q.tick(1. / 30.);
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
        for tier in [Tier::High, Tier::Balanced, Tier::Low] {
            assert!(tier.shadow_size().is_power_of_two());
        }
    }
}
