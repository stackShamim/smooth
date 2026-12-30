//! Where the batteries that Windows does not know are shown: beside those it knows on the bar, and in the panel that opens there.
use super::bar::{device_color, device_glyph};
use crate::state::*;
use crate::ui::*;
use smooth_core::color::{Color, Palette};
use smooth_core::i18n::tr;
use smooth_core::peripherals::{own, Reading};
use smooth_core::{rect, Rect};

/// With some air above it.
const TITLE: f32 = 36.0;
const ROW: f32 = 48.0;
/// What is left to the list of Bluetooth devices, however many there are of ours.
const OTHERS: f32 = 110.0;

pub fn color(r: &Reading, c: &Palette) -> Color {
    if r.charging {
        c.good
    } else {
        device_color(r.percent, c)
    }
}

fn shown(st: &State) -> Vec<&Reading> {
    if st.cfg.status.devices {
        own(&st.net.devices, &st.peripherals).collect()
    } else {
        vec![]
    }
}
pub fn panel(st: &State) -> f32 {
    const AROUND: f32 = 2.0 * 16.0 + 48.0 + 46.0;
    const HIGHEST: f32 = 440.0;
    const EMPTY: f32 = 150.0;
    let list = match st.net.devices.len() {
        n if n > 0 && st.net.bluetooth == Some(true) => n as f32 * ROW,
        _ => EMPTY,
    };
    (AROUND + list).min(HIGHEST) + height(st)
}
fn height(st: &State) -> f32 {
    match shown(st).len() {
        0 => 0.0,
        n => TITLE + n as f32 * ROW,
    }
}
/// Below the list of Bluetooth devices, also while there is none because that is off.
pub fn section(ui: &mut Ui, a: &mut Rect) {
    let c = ui.c;
    let mut all = shown(ui.st);
    all.truncate(((a.h - OTHERS - TITLE) / ROW).max(0.0) as usize);
    if all.is_empty() {
        return;
    }
    let mut a = a.cut_bottom(TITLE + all.len() as f32 * ROW);
    ui.text(tr("Batteries of devices"), a.cut_top(TITLE).cut_bottom(28.0).inset(4.0, 0.0), 12.5, 600, c.dim);
    for d in all {
        let mut r = a.cut_top(ROW).inset(12.0, 2.0);
        ui.p.icon(device_glyph(d.kind), r.cut_left(20.0), 15.0, c.accent);
        r.cut_left(12.0);
        ui.right(&d.says(), r.cut_right(52.0), 12.5, 600, color(d, &c));
        r.cut_right(8.0);
        ui.text(&d.name, rect(r.x, r.y + 4.0, r.w, 20.0), 13.0, 600, c.text);
        ui.text(if d.charging { tr("Charging") } else { tr("Connected") }, rect(r.x, r.y + 22.0, r.w, 16.0), 11.5, 400, c.dim);
    }
}

pub fn without_bluetooth(st: &mut State) -> What {
    (st.net.bluetooth, st.net.devices) = (Some(false), vec![]);
    What::Quick(Quick::Bluetooth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::bar;
    use smooth_core::config::Island;

    fn state() -> State {
        let mut st = crate::ui::tests::state();
        st.cfg.status.devices = true;
        // Without Bluetooth, which they do not need.
        st.net.bluetooth = Some(false);
        st
    }
    #[test]
    fn the_bar_has_a_ring_and_a_number_for_each() {
        let sh = smooth_compose::Gfx::fonts().unwrap();
        let wide = |st: &State| bar::size(st, &sh, crate::ui::tests::screen(1080.0), Island::Status).0;
        let mut st = state();
        let none = wide(&st);
        st.peripherals = smooth_core::peripherals::demo();
        let numbers = wide(&st);
        st.cfg.status.device_percent = false;
        let rings = wide(&st);
        assert!(none + 4.0 * 20.0 < rings && rings + 4.0 * 20.0 < numbers, "{none} {rings} {numbers}");
        st.cfg.status.devices = false;
        assert_eq!(wide(&st), none);
    }
    #[test]
    fn the_panel_is_as_high_as_what_is_in_it() {
        let mut st = state();
        let off = panel(&st);
        st.peripherals = smooth_core::peripherals::demo();
        let ours = TITLE + 4.0 * ROW;
        assert_eq!(panel(&st), off + ours);
        st.net.bluetooth = Some(true);
        assert_eq!(panel(&st), off + ours, "on, and nothing is paired");
        let mut paired = |n: usize| {
            st.net.devices = vec![Default::default(); n];
            panel(&st) - ours
        };
        assert_eq!(paired(5) - paired(4), ROW);
        assert_eq!([paired(20), paired(21)], [440.0; 2], "then it scrolls");
    }
    #[test]
    fn only_a_charging_battery_is_green() {
        let c = state().pal;
        let of = |percent, charging| color(&Reading { percent, charging, ..Default::default() }, &c);
        assert_eq!([of(5, true), of(5, false), of(20, false), of(80, false)], [c.good, c.bad, c.warn, c.dim]);
    }
}
