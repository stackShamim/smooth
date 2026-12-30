//! Pure state machine, timing presets, and stacked layout geometry for the top notification island.
use crate::config::{Edge, IslandSize, IslandSpeed};
use crate::{rect, Rect};
use std::time::Duration;

/// Maximum number of notifications stacked simultaneously at the top of the screen.
pub const MAX_STACK: usize = 3;

/// Animation stages of a top notification island.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Circular app-icon orb drops down from above the top edge with a liquid stretch.
    DropIn,
    /// Orb expands horizontally into a pill; countdown ring animates around the icon.
    Expanded,
    /// Pill collapses horizontally back into the circular orb.
    Collapse,
    /// Orb pulls back up off the top edge and fades out.
    Exit,
}

/// Timing and spring parameters for a chosen animation speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeedProfile {
    pub drop_in: Duration,
    pub collapse: Duration,
    pub exit: Duration,
    pub ring_delay: Duration,
    pub drop_omega: f32,
    pub expand_omega: f32,
    pub collapse_omega: f32,
    pub exit_omega: f32,
    pub liquid_omega: f32,
    pub liquid_zeta: f32,
}

impl SpeedProfile {
    pub fn of(speed: IslandSpeed) -> Self {
        match speed {
            IslandSpeed::Fast => Self {
                drop_in: Duration::from_millis(240),
                collapse: Duration::from_millis(260),
                exit: Duration::from_millis(220),
                ring_delay: Duration::from_millis(260),
                drop_omega: 26.0,
                expand_omega: 25.0,
                collapse_omega: 28.0,
                exit_omega: 24.0,
                liquid_omega: 25.0,
                liquid_zeta: 0.68,
            },
            IslandSpeed::Smooth => Self {
                drop_in: Duration::from_millis(360),
                collapse: Duration::from_millis(400),
                exit: Duration::from_millis(320),
                ring_delay: Duration::from_millis(380),
                drop_omega: 19.0,
                expand_omega: 18.0,
                collapse_omega: 21.0,
                exit_omega: 17.5,
                liquid_omega: 18.5,
                liquid_zeta: 0.62,
            },
            IslandSpeed::UltraSmooth => Self {
                drop_in: Duration::from_millis(480),
                collapse: Duration::from_millis(520),
                exit: Duration::from_millis(420),
                ring_delay: Duration::from_millis(520),
                drop_omega: 14.0,
                expand_omega: 13.5,
                collapse_omega: 16.0,
                exit_omega: 13.5,
                liquid_omega: 14.0,
                liquid_zeta: 0.58,
            },
        }
    }
}

impl Phase {
    /// Next stage in the lifecycle, and how long that next stage runs.
    pub fn next(self, hold: Duration, speed: IslandSpeed) -> Option<(Phase, Duration)> {
        let p = SpeedProfile::of(speed);
        match self {
            Phase::DropIn => Some((Phase::Expanded, hold)),
            Phase::Expanded => Some((Phase::Collapse, p.collapse)),
            Phase::Collapse => Some((Phase::Exit, p.exit)),
            Phase::Exit => None,
        }
    }

    pub fn is_orb(self) -> bool {
        !matches!(self, Phase::Expanded)
    }
}

/// Scaled dimensions of the notification island in interface units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub factor: f32,
    pub orb: f32,
    pub pill_h: f32,
    pub stack_gap: f32,
    pub pill_min_w: f32,
    pub pill_max_w: f32,
    pub icon: f32,
    pub ring_pad: f32,
    pub top_margin: f32,
}

impl Metrics {
    /// `bar_top_offset` is the reserved strip height when the bar sits on the top edge and is visible.
    pub fn new(size: IslandSize, edge: Edge, bar_top_offset: f32) -> Self {
        let f = size.factor();
        let h = (58.0 * f).round();
        let top_margin = if edge == Edge::Top && bar_top_offset > 0.0 { bar_top_offset + 10.0 } else { 14.0 };
        Self {
            factor: f,
            orb: h,
            pill_h: h,
            stack_gap: (10.0 * f).round(),
            pill_min_w: (248.0 * f).round(),
            pill_max_w: (440.0 * f).round(),
            icon: (30.0 * f).round(),
            ring_pad: (5.0 * f).round(),
            top_margin,
        }
    }

    /// Expanded pill width clamped to `[pill_min_w, pill_max_w]` and the screen width.
    pub fn pill_width(&self, text_w: f32, screen_w: f32) -> f32 {
        let pad_left = (16.0 * self.factor).round();
        let gap = (13.0 * self.factor).round();
        let pad_right = (20.0 * self.factor).round();
        let icon_slot = self.icon + self.ring_pad * 2.0;
        let want = pad_left + icon_slot + gap + text_w.ceil() + pad_right;
        want.clamp(self.pill_min_w, self.pill_max_w.min((screen_w - 32.0).max(self.orb)))
    }

    /// Resting rect and corner radius for the given animation phase at stack position `slot` (`0` = top).
    pub fn shape_at(&self, phase: Phase, screen_w: f32, pill_w: f32, slot: usize) -> (Rect, f32) {
        let cx = screen_w / 2.0;
        let y = self.top_margin + slot as f32 * (self.pill_h + self.stack_gap);
        match phase {
            Phase::DropIn | Phase::Collapse => {
                let d = self.orb;
                (rect((cx - d / 2.0).round(), y, d, d), d / 2.0)
            }
            Phase::Expanded => {
                let w = pill_w.max(self.orb);
                let h = self.pill_h;
                (rect((cx - w / 2.0).round(), y, w, h), h / 2.0)
            }
            Phase::Exit => self.offscreen(screen_w),
        }
    }

    /// Convenience for the top (`slot = 0`) island.
    pub fn shape(&self, phase: Phase, screen_w: f32, pill_w: f32) -> (Rect, f32) {
        self.shape_at(phase, screen_w, pill_w, 0)
    }

    /// Subtle depth scale for stacked notifications underneath the newest one.
    pub fn stack_scale(slot: usize) -> f32 {
        match slot {
            0 => 1.0,
            1 => 0.96,
            _ => 0.92,
        }
    }

    /// Initial / final off-screen orb position just above the top edge of the monitor.
    pub fn offscreen(&self, screen_w: f32) -> (Rect, f32) {
        let d = self.orb;
        (rect((screen_w / 2.0 - d / 2.0).round(), -d - 14.0, d, d), d / 2.0)
    }

    /// Center and radius of the circular countdown ring inside the expanded pill.
    pub fn ring_bounds(&self) -> (f32, f32, f32) {
        let pad_left = (16.0 * self.factor).round();
        let outer = self.icon + self.ring_pad * 2.0;
        let cx = pad_left + outer / 2.0;
        let cy = self.pill_h / 2.0;
        (cx, cy, outer / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phases_advance_in_order() {
        let hold = Duration::from_secs(6);
        let p = SpeedProfile::of(IslandSpeed::Smooth);
        assert_eq!(Phase::DropIn.next(hold, IslandSpeed::Smooth), Some((Phase::Expanded, hold)));
        assert_eq!(Phase::Expanded.next(hold, IslandSpeed::Smooth), Some((Phase::Collapse, p.collapse)));
        assert_eq!(Phase::Collapse.next(hold, IslandSpeed::Smooth), Some((Phase::Exit, p.exit)));
        assert_eq!(Phase::Exit.next(hold, IslandSpeed::Smooth), None);
    }

    #[test]
    fn speed_profiles_are_ordered_fast_to_ultra_smooth() {
        let fast = SpeedProfile::of(IslandSpeed::Fast);
        let smooth = SpeedProfile::of(IslandSpeed::Smooth);
        let ultra = SpeedProfile::of(IslandSpeed::UltraSmooth);
        assert!(fast.drop_in < smooth.drop_in && smooth.drop_in < ultra.drop_in);
        assert!(fast.expand_omega > smooth.expand_omega && smooth.expand_omega > ultra.expand_omega);
    }

    #[test]
    fn orb_and_pill_stay_horizontally_centered() {
        let m = Metrics::new(IslandSize::Normal, Edge::Bottom, 0.0);
        let sw = 1920.0;
        let pw = m.pill_width(200.0, sw);
        for phase in [Phase::DropIn, Phase::Expanded, Phase::Collapse, Phase::Exit] {
            let (r, radius) = m.shape(phase, sw, pw);
            assert!((r.cx() - sw / 2.0).abs() <= 1.0, "{phase:?} not centered: {r:?}");
            assert_eq!(radius, r.h / 2.0);
        }
        let (off, _) = m.offscreen(sw);
        assert!(off.bottom() < 0.0);
        let (exp, _) = m.shape(Phase::Expanded, sw, pw);
        let (orb, _) = m.shape(Phase::DropIn, sw, pw);
        assert!(exp.w > orb.w);
        assert_eq!(exp.y, orb.y);
        assert_eq!(exp.h, orb.h);
    }

    #[test]
    fn stacked_islands_sit_cleanly_underneath_each_other() {
        let m = Metrics::new(IslandSize::Normal, Edge::Bottom, 0.0);
        let (top, _) = m.shape_at(Phase::Expanded, 1920.0, 320.0, 0);
        let (second, _) = m.shape_at(Phase::Expanded, 1920.0, 320.0, 1);
        let (third, _) = m.shape_at(Phase::Expanded, 1920.0, 320.0, 2);
        assert_eq!(second.y, top.bottom() + m.stack_gap);
        assert_eq!(third.y, second.bottom() + m.stack_gap);
        assert!(Metrics::stack_scale(0) > Metrics::stack_scale(1) && Metrics::stack_scale(1) > Metrics::stack_scale(2));
    }

    #[test]
    fn top_bar_pushes_island_below_strip() {
        let bottom = Metrics::new(IslandSize::Auto, Edge::Bottom, 64.0);
        let top = Metrics::new(IslandSize::Auto, Edge::Top, 64.0);
        assert_eq!(bottom.top_margin, 14.0);
        assert_eq!(top.top_margin, 74.0);
    }

    #[test]
    fn size_presets_scale_orb_and_pill() {
        let s = Metrics::new(IslandSize::Small, Edge::Bottom, 0.0);
        let n = Metrics::new(IslandSize::Normal, Edge::Bottom, 0.0);
        let l = Metrics::new(IslandSize::Large, Edge::Bottom, 0.0);
        assert!(s.orb < n.orb && n.orb < l.orb);
        assert!(s.pill_h < n.pill_h && n.pill_h < l.pill_h);
    }
}
