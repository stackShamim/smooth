//! How the dashboard fills a screen, whatever its size and shape.
use crate::{rect, Rect};

/// Between two panels, and between them and the edge.
pub const GAP: f32 = 14.0;

/// How high the batteries are, and how much the network above them needs.
const GEAR: f32 = 150.0;
const ABOVE: f32 = 200.0;

/// Too narrow for two panels with everything in them.
pub fn upright(w: f32, h: f32) -> bool {
    w <= h * 1.2
}

/// Where the processor, the graphics card, the memory, the disks and the network go, and the batteries of devices, if there are any and
/// there is room for them.
pub fn arrange(w: f32, h: f32, gear: bool) -> Vec<Rect> {
    let row = |y: f32, h: f32, parts: &[f32]| {
        let free = w - GAP * (parts.len() + 1) as f32;
        let mut x = GAP;
        parts
            .iter()
            .map(|p| {
                let r = rect(x.round(), y.round(), (x + free * p).round() - x.round(), (y + h).round() - y.round());
                x += free * p + GAP;
                r
            })
            .collect::<Vec<_>>()
    };
    let mut all = if !upright(w, h) {
        let free = h - GAP * 3.0;
        let top = row(GAP, free * 0.525, &[0.63, 0.37]);
        let low = row(GAP * 2.0 + free * 0.525, free * 0.475, &[0.235, 0.53, 0.235]);
        vec![top[0], top[1], low[0], low[1], low[2]]
    } else {
        // On a screen that stands upright they lie on top of each other.
        let free = h - GAP * 5.0;
        let (a, b, c, d) = (free * 0.27, free * 0.25, free * 0.24, free * 0.24);
        let low = row(GAP * 3.0 + a + b, c, &[0.5, 0.5]);
        vec![row(GAP, a, &[1.0])[0], row(GAP * 2.0 + a, b, &[1.0])[0], low[0], row(GAP * 4.0 + a + b + c, d, &[1.0])[0], low[1]]
    };
    if gear && all[4].h >= ABOVE + GAP + GEAR {
        let below = all[4].cut_bottom(GEAR);
        all[4].cut_bottom(GAP);
        all.push(below);
    }
    all
}

/// How `n` equal boxes, `ratio` times as wide as high, get as large as possible: columns and rows.
pub fn grid(n: usize, w: f32, h: f32, ratio: f32, gap: f32) -> (usize, usize) {
    let size = |cols: usize| {
        let rows = n.div_ceil(cols);
        ((w + gap) / cols as f32 - gap).min(((h + gap) / rows as f32 - gap) * ratio)
    };
    let cols = (1..=n.max(1)).max_by(|a, b| size(*a).total_cmp(&size(*b)).then(b.cmp(a))).unwrap_or(1);
    (cols, n.div_ceil(cols))
}

/// How large the dashboard is drawn, given the size of the rest and that of the screen in pixels. It gets smaller to have room for
/// everything, but not so small that it could not be read.
pub fn zoom(wanted: f32, screen: f32, w: f32, h: f32) -> f32 {
    let (long, short) = if !upright(w, h) { (w / 1888.0, h / 1110.0) } else { (w / 1040.0, h / 1700.0) };
    wanted.min(long).min(short).max(screen * 0.8)
}

/// The top of a scale for bytes: the next round number, so that it does not change with every look.
pub fn ceiling(peak: f64, least: f64) -> f64 {
    let v = peak.max(least).max(1.0);
    let unit = 1024f64.powf((v.ln() / 1024f64.ln()).floor());
    [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0].into_iter().map(|n| n * unit).find(|n| *n >= v).unwrap_or(unit * 1024.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panels_neither_meet_nor_leave_the_screen() {
        for (w, h) in [(1888.0, 1118.0), (1707.0, 890.0), (3440.0, 1360.0), (1350.0, 2330.0), (1200.0, 1200.0)] {
            let all = arrange(w, h, true);
            assert_eq!(all[..4], arrange(w, h, false)[..4], "a device that comes or goes only moves the network");
            assert_eq!(all.len(), if w == h { 5 } else { 6 });
            for (i, a) in all.iter().enumerate() {
                assert!(a.x >= GAP && a.y >= GAP && a.right() <= w - GAP + 1.0 && a.bottom() <= h - GAP + 1.0, "{a:?} on {w}x{h}");
                assert!(a.w > 300.0 && a.h >= if i == 5 { GEAR } else { ABOVE }, "{a:?} on {w}x{h}");
                for b in &all[i + 1..] {
                    let apart = a.right() + GAP - 2.0 <= b.x || b.right() + GAP - 2.0 <= a.x || a.bottom() + GAP - 2.0 <= b.y || b.bottom() + GAP - 2.0 <= a.y;
                    assert!(apart, "{a:?} {b:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn boxes_get_as_large_as_possible() {
        assert_eq!(grid(16, 850.0, 380.0, 2.2, 8.0), (4, 4));
        assert_eq!(grid(6, 850.0, 380.0, 2.2, 8.0), (3, 2));
        assert_eq!(grid(1, 850.0, 380.0, 2.2, 8.0), (1, 1));
        let (cols, rows) = grid(128, 850.0, 380.0, 2.2, 8.0);
        assert!(cols * rows >= 128 && (cols - 1) * rows < 128);
        assert_eq!(grid(0, 850.0, 380.0, 2.2, 8.0), (1, 0));
    }
    #[test]
    fn it_gets_smaller_only_as_far_as_it_can_be_read() {
        assert!((zoom(1.14, 1.0, 1920.0, 1135.0) - 1.0169).abs() < 0.001);
        assert_eq!(zoom(1.14, 1.0, 2560.0, 1375.0), 1.14, "never larger than the rest");
        assert_eq!(zoom(1.0, 1.0, 1366.0, 700.0), 0.8);
        assert_eq!(zoom(1.5, 1.5, 3840.0, 2070.0), 1.5);
    }
    #[test]
    fn scales_end_with_a_round_number() {
        const MB: f64 = 1024.0 * 1024.0;
        assert_eq!(ceiling(3.0 * MB, 0.0), 5.0 * MB);
        assert_eq!(ceiling(5.0 * MB, 0.0), 5.0 * MB);
        assert_eq!(ceiling(700.0 * MB, 0.0), 1024.0 * MB);
        assert_eq!(ceiling(0.0, MB), MB, "nothing at all does not fill the picture");
        assert_eq!(ceiling(0.0, 0.0), 1.0);
    }
}
