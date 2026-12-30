use super::*;
use smooth_core::peripherals::rings;

type Chunk<'c> = &'c dyn Fn(&mut Flow, &str, String, Option<String>, Act, &mut dyn FnMut(&mut Flow));

pub fn show(f: &mut Flow, st: &State, chunk: Chunk) {
    let c = f.c;
    let rings = if st.cfg.status.devices { rings(&st.net.devices, &st.peripherals) } else { vec![] };
    if rings.is_empty() {
        return;
    }
    let words: Vec<_> = rings.iter().map(|d| format!("{} {}", d.name, d.says())).collect();
    chunk(f, tr("Batteries of devices"), words.join(comma()), Some(words.join(" · ")), Act::Toggle(What::Quick(Quick::Bluetooth)), &mut |f| {
        let numbers = st.cfg.status.device_percent;
        for (n, d) in rings.iter().enumerate() {
            f.gap(match n {
                0 => 0.0,
                _ if numbers => 10.0,
                _ => 7.0,
            });
            let col = crate::views::peripherals::color(d, &c);
            f.add(20.0, |ui, r| {
                ui.p.ring(r.cx(), r.cy(), 9.0, 2.0, d.percent as f32 / 100.0, col, c.track);
                ui.p.icon(device_glyph(d.kind), r, 9.0, col);
            });
            if numbers {
                f.step(4.0);
                f.text(&d.says(), if f.down { 11.0 } else { 12.5 }, 400, col);
            }
        }
    });
}
