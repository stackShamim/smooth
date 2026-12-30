//! The dashboard: everything that is measured, side by side, with its last five minutes.
use super::bar::*;
use super::widgets::{level, meter_title, part_color, title, PAD};
use crate::state::*;
use crate::ui::*;
use smooth_core::color::Color;
use smooth_core::config::Island;
use smooth_core::dash::{ceiling, grid};
use smooth_core::i18n::tr;
use smooth_core::parts;
use smooth_core::{rect, Rect};
use smooth_platform::stats::{By, Core, Disk, Gpu, Process, Stats};

/// The parts, in the order of `smooth_core::dash::arrange`.
pub const PARTS: [Island; 5] = [Island::Cpu, Island::Gpu, Island::Memory, Island::Disk, Island::Network];
pub const LISTS: [By; 5] = [By::Cpu, By::Gpu, By::Memory, By::Disk, By::Network];
/// The line below a curve that says how far back it goes.
const AXIS: f32 = 17.0;
const LISTED: usize = 10;

/// The values of the last minutes; those that are not known are left out.
fn past(st: &State, of: impl Fn(&Stats) -> Option<f32>) -> Vec<f32> {
    st.past.iter().filter_map(|m| of(&m.stats)).collect()
}
/// A curve that ends now. While there are few moments it begins further to the right.
fn curve(ui: &Ui, r: Rect, v: &[f32], width: f32, col: Color, fill: bool) {
    let w = r.w * (v.len().saturating_sub(1) as f32 / (MOMENTS - 1) as f32).min(1.0);
    ui.p.chart(rect(r.right() - w, r.y, w, r.h), v, width, col, fill);
}
fn lines(ui: &Ui, r: Rect) {
    for k in [0.25, 0.5, 0.75] {
        ui.p.fill(rect(r.x, (r.y + r.h * k).round(), r.w, 1.0), 0.0, ui.c.track.alpha(ui.c.track.a * 0.5));
    }
}
/// Curves over all of `r`, with the time below them if there is room.
fn curves(ui: &Ui, mut r: Rect, axis: bool, all: &[(Vec<f32>, Color)]) {
    if axis {
        let t = r.cut_bottom(AXIS);
        let t = rect(t.x, t.y + 3.0, t.w, t.h - 3.0);
        ui.text(&tr("{} min ago").replace("{}", &(MOMENTS / 60).to_string()), t, 11.0, 400, ui.c.dim);
        ui.right(tr("now"), t, 11.0, 400, ui.c.dim);
    }
    lines(ui, r);
    for (n, (v, col)) in all.iter().enumerate() {
        curve(ui, r, v, 1.8, *col, n == 0);
    }
}
/// A large number with its name, next to its curve.
fn main(ui: &mut Ui, r: Rect, says: &str, v: f32, all: Vec<f32>) {
    let c = ui.c;
    ui.card(r);
    let mut q = r.inset(14.0, 11.0);
    let left = q.cut_left((q.w * 0.17).clamp(92.0, 120.0));
    ui.text(&percent(v), rect(left.x, left.y, left.w, 38.0), 30.0, 600, if v > 0.92 { load_color(&c, v) } else { c.text });
    ui.text(says, rect(left.x, left.y + 38.0, left.w - 6.0, 18.0), 12.0, 400, c.dim);
    curves(ui, q, true, &[(all, c.accent)]);
}
/// A name and a value above their curve.
fn small(ui: &mut Ui, r: Rect, name: &str, value: &str, all: Vec<f32>) {
    let c = ui.c;
    ui.card(r);
    let mut q = r.inset(12.0, 9.0);
    let t = q.cut_top(20.0);
    ui.text(name, t, 12.5, 400, c.dim);
    ui.right(value, t, 14.0, 600, c.text);
    q.cut_top(4.0);
    if q.h > 10.0 {
        curves(ui, q, q.h > 60.0, &[(all, c.accent)]);
    }
}
/// Two directions in one picture, on one scale that is written above it.
fn both(ui: &Ui, mut r: Rect, axis: bool, least: f64, of: impl Fn(&Stats) -> Option<(f64, f64)>) {
    let v: Vec<_> = ui.st.past.iter().filter_map(|m| of(&m.stats)).collect();
    let most = ceiling(v.iter().flat_map(|v| [v.0, v.1]).fold(0.0, f64::max), least);
    ui.right(&speed(&ui.st.cfg.bar, most), r.cut_top(15.0), 11.0, 400, ui.c.dim);
    let part = |f: fn(&(f64, f64)) -> f64| v.iter().map(|v| (f(v) / most) as f32).collect();
    curves(ui, r, axis, &[(part(|v| v.0), ui.c.accent), (part(|v| v.1), ui.c.second())]);
}
fn flow(ui: &Ui, r: Rect, label: &str, v: f64, col: Color) {
    ui.p.circle(r.x + 5.0, r.cy(), 3.5, col);
    let mut t = rect(r.x + 14.0, r.y, r.w - 14.0, r.h);
    let w = ui.p.measure(label, 12.0, 400) + 6.0;
    ui.text(label, t.cut_left(w), 12.0, 400, ui.c.dim);
    ui.text(&speed(&ui.st.cfg.bar, v), t, 12.5, 600, ui.c.text);
}
/// The way out, in the panel at the top right.
fn close(ui: &mut Ui, a: Rect) -> Rect {
    let mut t = a;
    t.cut_right(32.0);
    let name = tr("Close the dashboard");
    ui.icon_button(rect(a.right() - 26.0, a.y - 2.0, 28.0, 28.0), g::CLOSE, name, Act::Dash(false));
    t
}
fn share(v: f32) -> String {
    let p = v * 100.0;
    smooth_core::i18n::percent(if p < 9.95 { tenths(p as f64) } else { format!("{p:.0}") })
}
fn ghz(v: f32) -> String {
    let s = format!("{v:.2} GHz");
    if smooth_core::i18n::decimal_comma() {
        s.replace('.', ",")
    } else {
        s
    }
}
fn room(h: f32, by: By, most: usize) -> usize {
    let rows = ((h - 34.0) / 38.0).max(0.0) as usize;
    let extra = usize::from(matches!(by, By::Memory | By::Network));
    rows.saturating_sub(extra).min(most)
}
fn top_list(ui: &mut Ui, mut a: Rect, by: By, n: usize) {
    let (st, c) = (ui.st, ui.c);
    let head = match by {
        By::Memory => tr("Takes the most memory"),
        By::Cpu => tr("Works the hardest"),
        By::Gpu => tr("Uses it the most"),
        By::Disk => "Reads and writes the most",
        By::Network => "Moves the most data",
    };
    ui.text(head, a.cut_top(26.0), 12.5, 600, c.dim);
    a.cut_top(4.0);
    let list: &[Process] = st.lists.get(&by).map_or(&[], Vec::as_slice);
    let bar = &st.cfg.bar;
    for p in list.iter().take(n) {
        let mut r = a.cut_top(38.0);
        let name = st.app_name(&p.exe);
        let act = super::menu::program(p);
        if by == By::Memory {
            ui.p.circle(r.x + 4.0, r.cy(), 4.0, part_color(st, &c, &p.exe));
            r.cut_left(17.0);
        }
        ui.picture(&IconRef::App(p.exe.clone()), r.cut_left(26.0).center(24.0, 24.0));
        let all = rect(a.x - 8.0, r.y, a.w + 16.0, r.h);
        r.cut_left(10.0);
        let says = match by {
            By::Memory => bytes(p.memory),
            By::Cpu => share(p.cpu),
            By::Gpu => share(p.gpu),
            By::Disk => speed(bar, (p.read + p.written) as f64),
            By::Network => speed(bar, p.traffic as f64),
        };
        if let Some(act) = act {
            let s = ui.spot(all, &name, 11.0, act.clone());
            (s.alt, s.detail) = (act, says.clone());
        }
        let w = ui.p.measure(&says, 12.5, 600) + 6.0;
        ui.right(&says, r.cut_right(w.max(66.0)), 12.5, 600, c.text);
        if by == By::Disk {
            let sub = format!("{} read · {} written", speed(bar, p.read as f64), speed(bar, p.written as f64));
            ui.text(&name, rect(r.x, r.y + 3.0, r.w, 17.0), 12.5, 400, c.text);
            ui.text(&sub, rect(r.x, r.y + 20.0, r.w, 15.0), 10.5, 400, c.dim);
        } else {
            ui.text(&name, r, 13.0, 400, c.text);
        }
    }
    if by == By::Memory && !list.is_empty() && a.h >= 38.0 {
        let mut r = a.cut_top(38.0);
        let rest = parts::rest(st.stats.mem_used, list.iter().take(n).map(|p| p.memory));
        ui.p.circle(r.x + 4.0, r.cy(), 4.0, c.parts().1);
        r.cut_left(17.0 + 36.0);
        ui.right(&bytes(rest), r.cut_right(74.0), 12.5, 600, c.dim);
        ui.text("Everything else", r, 13.0, 400, c.dim);
    }
    if by == By::Network && !list.is_empty() && a.h >= 38.0 {
        let mut r = a.cut_top(38.0);
        let sum: f64 = list.iter().take(n).map(|p| p.traffic as f64).sum();
        let rest = (st.stats.down + st.stats.up - sum).max(0.0);
        r.cut_left(36.0);
        let says = speed(bar, rest);
        let w = ui.p.measure(&says, 12.5, 600) + 6.0;
        ui.right(&says, r.cut_right(w.max(66.0)), 12.5, 600, c.dim);
        ui.text("Everything else", r, 13.0, 400, c.dim);
    }
}
fn parts_bar(ui: &Ui, b: Rect, used: u64, total: u64, n: usize) {
    let (st, c) = (ui.st, ui.c);
    let list = st.lists.get(&By::Memory).map_or(&[][..], Vec::as_slice);
    ui.p.fill(b, 4.0, c.track);
    let rest = parts::rest(used, list.iter().take(n).map(|p| p.memory));
    let programs = list.iter().take(n).map(|p| (p.memory, part_color(st, &c, &p.exe)));
    let mut x = b.x;
    for (v, col) in programs.chain([(rest, c.parts().1)]) {
        let w = b.w * v as f32 / total.max(1) as f32;
        let p = rect(x, b.y, (w - 1.0).max(1.0).min(b.right() - x), b.h);
        if x == b.x {
            ui.p.fill(p, 4.0, col);
            ui.p.fill(rect(p.x + p.w / 2.0, p.y, p.w / 2.0, p.h), 0.0, col);
        } else {
            ui.p.fill(p, 0.0, col);
        }
        x += w;
    }
}
fn drive_head(ui: &mut Ui, q: &mut Rect, d: &Disk) {
    let c = ui.c;
    let name = d.name();
    let mut t = q.cut_top(20.0);
    let right = format!("{} · {}", tr("{} active").replace("{}", &percent(d.busy)), tr("{} free").replace("{}", &bytes(d.free)));
    let w = ui.p.measure(&right, 12.0, 400) + 6.0;
    ui.right(&right, t.cut_right(w), 12.0, 400, c.dim);
    ui.text(&name, t, 13.0, 600, c.text);
    level(ui, rect(q.x, q.y + 3.0, q.w, 7.0), 1.0 - part(d.free, d.total));
    q.cut_top(12.0);
    ui.spot(rect(q.x, q.y - 32.0, q.w, 32.0), &name, 10.0, Act::Url(format!("{}:\\", d.letter)));
}
fn drive(ui: &mut Ui, r: Rect, d: &Disk) {
    let c = ui.c;
    ui.card(r);
    let mut q = r.inset(14.0, 10.0);
    drive_head(ui, &mut q, d);
    for (r, (l, v, col)) in q.cut_top(20.0).columns(2, 10.0).into_iter().zip([(tr("Read"), d.read, c.accent), (tr("Write"), d.written, c.second())]) {
        flow(ui, r, l, v, col);
    }
    let letter = d.letter;
    if q.h > 36.0 {
        both(ui, q, q.h > 90.0, 1048576.0, |s| s.disks.iter().find(|d| d.letter == letter).map(|d| (d.read, d.written)));
    }
}

/// A box for each core, with a curve for each of its threads.
fn cores(ui: &mut Ui, a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let all = &st.stats.cores;
    let two = all.iter().any(|c| c.second.is_some());
    let gap = if all.len() > 40 { 5.0 } else { 8.0 };
    let (cols, rows) = grid(all.len(), a.w, a.h, if two { 2.4 } else { 1.6 }, gap);
    if rows == 0 {
        return;
    }
    let h = ((a.h + gap) / rows as f32 - gap).min(150.0);
    let mut a = a;
    let mut thread = 1;
    for (n, row) in all.chunks(cols).enumerate() {
        let places = a.cut_top(h).columns(cols, gap);
        a.cut_top(gap);
        for (i, (r, core)) in places.into_iter().zip(row).enumerate() {
            let k = n * cols + i;
            ui.p.fill(r, 11.0f32.min(h / 4.0), c.card);
            let mut q = r.inset(if r.w > 120.0 { 9.0 } else { 5.0 }, if h > 60.0 { 6.0 } else { 4.0 });
            if h > 74.0 {
                ui.text(&tr("Core {}").replace("{}", &(k + 1).to_string()), q.cut_top(15.0), 11.0, 400, c.dim);
            }
            let of: [fn(&Core) -> Option<f32>; 2] = [|c| Some(c.first), |c| c.second];
            let threads: Vec<_> = of.into_iter().zip([c.accent, c.second()]).filter_map(|(f, col)| Some((f, col, f(core)?))).collect();
            for (mut r, (f, col, v)) in q.columns(threads.len(), 9.0).into_iter().zip(threads) {
                if h > 44.0 {
                    let mut t = r.cut_top(15.0);
                    let says = percent(v);
                    let w = ui.p.measure(&says, 11.5, 600) + 1.0;
                    if t.w > w + 26.0 {
                        ui.text(&format!("T{thread}"), t, 11.0, 400, c.dim);
                    }
                    ui.right(&says, t.cut_right(w), 11.5, 600, if v > 0.92 { load_color(&c, v) } else { c.text });
                    r.cut_top(3.0);
                }
                lines(ui, r);
                curve(ui, r, &past(st, |s| s.cores.get(k).and_then(f)), 1.4, col, true);
                thread += 1;
            }
        }
    }
}

pub fn draw(ui: &mut Ui, i: Island) {
    let (st, c) = (ui.st, ui.c);
    let s = &st.stats;
    let upright = smooth_core::dash::upright(ui.ctx.w, ui.ctx.h);
    let mut a = ui.p.area().inset(PAD, 15.0);
    match i {
        Island::Cpu => {
            let about = tr("{} cores, {} threads").replacen("{}", &s.cores.len().to_string(), 1).replacen("{}", &s.threads.to_string(), 1);
            let mut t = if upright { close(ui, a) } else { a };
            a.cut_top(30.0);
            title(ui, &mut t, tr("Processor"), &if st.processor.is_empty() { about } else { format!("{} · {about}", st.processor) });
            let mut side = if a.w > 760.0 { a.cut_right(276.0) } else { a.cut_bottom((a.h * 0.42).min(270.0)) };
            if side.h == a.h {
                a.cut_right(16.0);
                if let Some(v) = s.clock {
                    let r = side.cut_bottom((side.h * 0.25).clamp(70.0, 130.0));
                    side.cut_bottom(8.0);
                    let all = past(st, |s| s.clock);
                    let most = all.iter().fold(v, |a, b| a.max(*b)) * 1.15;
                    small(ui, r, "Clock speed", &ghz(v), all.iter().map(|v| v / most).collect());
                }
            }
            main(ui, a.cut_top((a.h * 0.25).clamp(92.0, 126.0)), tr("Total load"), s.cpu, past(st, |s| Some(s.cpu)));
            a.cut_top(10.0);
            cores(ui, a);
            top_list(ui, side, By::Cpu, room(side.h, By::Cpu, LISTED));
        }
        Island::Gpu => {
            let mut t = if upright { a } else { close(ui, a) };
            a.cut_top(30.0);
            let Some(g) = s.gpus.first() else {
                title(ui, &mut t, tr("Graphics card"), "");
                ui.text(tr("No graphics card found"), a.cut_top(20.0), 13.0, 400, c.dim);
                return;
            };
            title(ui, &mut t, tr("Graphics card"), &g.name);
            let of = |f: fn(&Gpu) -> Option<f32>| past(st, |s| s.gpus.iter().find(|x| x.id == g.id).and_then(f));
            main(ui, a.cut_top((a.h * 0.25).clamp(92.0, 126.0)), tr("Load"), g.load, of(|g| Some(g.load)));
            a.cut_top(10.0);
            let mut all = vec![(tr("Video memory"), format!("{} / {}", bytes(g.used), bytes(g.total)), of(|g| Some(part(g.used, g.total))))];
            all.extend(g.celsius.map(|t| (tr("Temperature"), temperature(st, t), of(|g| g.celsius.map(|t| t / 100.0)))));
            if let Some(n) = g.fan {
                let v = of(|g| g.fan.map(|n| n as f32));
                let most = v.iter().fold(2000.0f32, |a, b| a.max(*b * 1.1));
                all.push(("Fan", format!("{n} rpm"), v.iter().map(|v| v / most).collect()));
            }
            all.extend(g.power.map(|p| ("Power draw", percent(p), of(|g| g.power))));
            let side = a.cut_right((a.w * 0.42).clamp(230.0, 300.0));
            a.cut_right(14.0);
            let h = ((a.h + 8.0) / all.len() as f32 - 8.0).min(150.0);
            for (name, value, v) in all {
                small(ui, a.cut_top(h), name, &value, v);
                a.cut_top(8.0);
            }
            top_list(ui, side, By::Gpu, room(side.h, By::Gpu, LISTED));
        }
        Island::Memory => {
            title(ui, &mut a, tr("Memory"), &format!("{} / {}", bytes(s.mem_used), bytes(s.mem_total)));
            let share_mem = |s: &Stats| s.mem_used as f32 / s.mem_total.max(1) as f32;
            main(ui, a.cut_top((a.h * 0.25).clamp(92.0, 126.0)), tr("Load"), share_mem(s), past(st, |s| Some(share_mem(s))));
            a.cut_top(12.0);
            let n = room(a.h - 18.0, By::Memory, LISTED);
            parts_bar(ui, a.cut_top(12.0), s.mem_used, s.mem_total, n);
            a.cut_top(6.0);
            top_list(ui, a, By::Memory, n);
        }
        Island::Disk => {
            title(ui, &mut a, tr("Disks"), "");
            let mut side = a.cut_right((a.w * 0.34).clamp(250.0, 330.0));
            a.cut_right(16.0);
            let n = s.disks.len().max(1);
            let cols = if n > 3 { 2 } else { 1 };
            let h = ((a.h + 10.0) / n.div_ceil(cols) as f32 - 10.0).min(260.0);
            for row in s.disks.chunks(cols) {
                let places = a.cut_top(h).columns(cols, 10.0);
                a.cut_top(10.0);
                for (r, d) in places.into_iter().zip(row) {
                    drive(ui, r, d);
                }
            }
            let note = side.cut_bottom(38.0);
            top_list(ui, side, By::Disk, room(side.h, By::Disk, LISTED));
            ui.text("Includes the cache and what programs exchange with each other", note, 11.0, 400, c.faint);
        }
        Island::Network => {
            title(ui, &mut a, tr("Network"), if st.net.name.is_empty() { tr("Not connected") } else { &st.net.name });
            let r = a.cut_top((a.h * 0.4).clamp(120.0, 200.0));
            a.cut_top(10.0);
            ui.card(r);
            let mut q = r.inset(14.0, 10.0);
            let t = q.cut_top(20.0);
            for (r, (l, v, col)) in t.columns(2, 8.0).into_iter().zip([(tr("Download"), s.down, c.accent), (tr("Upload"), s.up, c.second())]) {
                flow(ui, r, l, v, col);
            }
            both(ui, q, true, 65536.0, |s| Some((s.down, s.up)));
            if s.net_programs {
                top_list(ui, a, By::Network, room(a.h, By::Network, LISTED));
            }
        }
        _ => {}
    }
}

/// Width of the portrait detailed meter popover panel.
const DETAIL_W: f32 = 460.0;
const DETAIL_W_WIDE: f32 = 520.0;

/// Compute size for the portrait detailed view of a single metric popover panel.
pub fn detail_size(st: &State, ctx: Ctx, i: Island) -> (f32, f32) {
    let max = ctx.h - 90.0;
    let s = &st.stats;
    let h = match i {
        Island::Cpu => {
            let n = s.cores.len().max(1);
            let cols = if n <= 4 { 2 } else if n <= 16 { 2 } else { 4 };
            let rows = n.div_ceil(cols);
            let core_h = if cols == 2 { 76.0 } else { 54.0 };
            let clock_h = if s.clock.is_some() { 82.0 } else { 0.0 };
            PAD * 2.0 + 30.0 + 18.0 + 102.0 + 10.0 + rows as f32 * (core_h + 8.0) + clock_h + 30.0 + 6.0 * 38.0
        }
        Island::Gpu => {
            let cards = if let Some(g) = s.gpus.first() {
                1 + usize::from(g.celsius.is_some()) + usize::from(g.fan.is_some()) + usize::from(g.power.is_some())
            } else {
                0
            };
            PAD * 2.0 + 30.0 + 18.0 + 102.0 + 10.0 + cards as f32 * (78.0 + 8.0) + 30.0 + 6.0 * 38.0
        }
        Island::Memory => PAD * 2.0 + 30.0 + 102.0 + 12.0 + 12.0 + 8.0 + 30.0 + 7.0 * 38.0,
        Island::Disk => {
            let n = s.disks.len().max(1);
            PAD * 2.0 + 30.0 + n as f32 * (126.0 + 10.0) + 30.0 + 5.0 * 38.0 + 28.0
        }
        Island::Network => {
            let net_list = if s.net_programs { 30.0 + 6.0 * 38.0 } else { 0.0 };
            PAD * 2.0 + 30.0 + 180.0 + 12.0 + net_list
        }
        _ => 400.0,
    };
    let w = match i {
        Island::Cpu | Island::Disk => DETAIL_W_WIDE,
        _ => DETAIL_W,
    };
    (w.min(ctx.w - 24.0), h.min(max))
}

/// Portrait layout for a single metric's detailed popover panel — same telemetry as the dashboard card.
pub fn draw_detail(ui: &mut Ui, i: Island) {
    let (st, c) = (ui.st, ui.c);
    let s = &st.stats;
    let mut a = ui.p.area().inset(PAD, 15.0);
    match i {
        Island::Cpu => {
            let about = tr("{} cores, {} threads").replacen("{}", &s.cores.len().to_string(), 1).replacen("{}", &s.threads.to_string(), 1);
            meter_title(ui, &mut a, tr("Processor"), "");
            ui.text(&if st.processor.is_empty() { about } else { format!("{} · {about}", st.processor) }, a.cut_top(18.0), 11.5, 400, c.dim);
            a.cut_top(6.0);
            main(ui, a.cut_top(98.0), tr("Total load"), s.cpu, past(st, |s| Some(s.cpu)));
            a.cut_top(10.0);
            // Reserve space below for clock card + top programs list.
            let reserve_list = (a.h * 0.34).clamp(150.0, 260.0);
            let clock_h = if s.clock.is_some() { 78.0 } else { 0.0 };
            let cores_h = (a.h - reserve_list - clock_h - if s.clock.is_some() { 18.0 } else { 10.0 }).max(90.0);
            detail_cores(ui, a.cut_top(cores_h));
            a.cut_top(8.0);
            if let Some(v) = s.clock {
                let all = past(st, |s| s.clock);
                let most = all.iter().fold(v, |acc, b| acc.max(*b)) * 1.15;
                small(ui, a.cut_top(74.0), "Clock speed", &ghz(v), all.iter().map(|v| v / most).collect());
                a.cut_top(8.0);
            }
            top_list(ui, a, By::Cpu, room(a.h, By::Cpu, LISTED));
        }
        Island::Gpu => {
            meter_title(ui, &mut a, tr("Graphics card"), "");
            let Some(g) = s.gpus.first() else {
                ui.text(tr("No graphics card found"), a.cut_top(20.0), 13.0, 400, c.dim);
                return;
            };
            ui.text(&g.name, a.cut_top(18.0), 11.5, 400, c.dim);
            a.cut_top(6.0);
            let of = |f: fn(&Gpu) -> Option<f32>| past(st, |s| s.gpus.iter().find(|x| x.id == g.id).and_then(f));
            main(ui, a.cut_top(96.0), tr("Load"), g.load, of(|g| Some(g.load)));
            a.cut_top(10.0);
            let mut all = vec![(tr("Video memory"), format!("{} / {}", bytes(g.used), bytes(g.total)), of(|g| Some(part(g.used, g.total))))];
            all.extend(g.celsius.map(|t| (tr("Temperature"), temperature(st, t), of(|g| g.celsius.map(|t| t / 100.0)))));
            if let Some(n) = g.fan {
                let v = of(|g| g.fan.map(|n| n as f32));
                let most = v.iter().fold(2000.0f32, |acc, b| acc.max(*b * 1.1));
                all.push(("Fan", format!("{n} rpm"), v.iter().map(|v| v / most).collect()));
            }
            all.extend(g.power.map(|p| ("Power draw", percent(p), of(|g| g.power))));
            let card_h = ((a.h * 0.46) / all.len().max(1) as f32 - 6.0).clamp(58.0, 82.0);
            for (name, value, v) in all {
                small(ui, a.cut_top(card_h), name, &value, v);
                a.cut_top(7.0);
            }
            top_list(ui, a, By::Gpu, room(a.h, By::Gpu, LISTED));
        }
        Island::Memory => {
            meter_title(ui, &mut a, tr("Memory"), &format!("{} / {}", bytes(s.mem_used), bytes(s.mem_total)));
            let share_mem = |s: &Stats| s.mem_used as f32 / s.mem_total.max(1) as f32;
            main(ui, a.cut_top(100.0), tr("Load"), share_mem(s), past(st, |s| Some(share_mem(s))));
            a.cut_top(12.0);
            let n = room(a.h - 18.0, By::Memory, LISTED);
            parts_bar(ui, a.cut_top(12.0), s.mem_used, s.mem_total, n);
            a.cut_top(6.0);
            top_list(ui, a, By::Memory, n);
        }
        Island::Disk => {
            meter_title(ui, &mut a, tr("Disks"), "");
            let n = s.disks.len().max(1);
            let note_h = 24.0;
            let drive_h = ((a.h * 0.56) / n as f32 - 8.0).clamp(96.0, 148.0);
            for d in &s.disks {
                drive(ui, a.cut_top(drive_h), d);
                a.cut_top(8.0);
            }
            let note = a.cut_bottom(note_h);
            top_list(ui, a, By::Disk, room(a.h, By::Disk, LISTED));
            ui.text("Includes the cache and what programs exchange with each other", note, 10.5, 400, c.faint);
        }
        Island::Network => {
            meter_title(ui, &mut a, tr("Network"), if st.net.name.is_empty() { tr("Not connected") } else { &st.net.name });
            let r = a.cut_top(if s.net_programs { 176.0 } else { a.h.min(260.0) });
            a.cut_top(10.0);
            ui.card(r);
            let mut q = r.inset(14.0, 10.0);
            let t = q.cut_top(20.0);
            for (r, (l, v, col)) in t.columns(2, 8.0).into_iter().zip([(tr("Download"), s.down, c.accent), (tr("Upload"), s.up, c.second())]) {
                flow(ui, r, l, v, col);
            }
            both(ui, q, true, 65536.0, |s| Some((s.down, s.up)));
            if s.net_programs {
                top_list(ui, a, By::Network, room(a.h, By::Network, LISTED));
            }
        }
        _ => {}
    }
}

/// Portrait core grid (2 columns for up to 16 cores, 4 columns for more).
fn detail_cores(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let all = &st.stats.cores;
    if all.is_empty() {
        return;
    }
    let cols = if all.len() <= 16 { 2 } else { 4 };
    let rows = all.len().div_ceil(cols);
    let gap = 7.0;
    let h = ((a.h + gap) / rows as f32 - gap).clamp(40.0, 82.0);
    let mut thread = 1;
    for (n, row) in all.chunks(cols).enumerate() {
        let places = a.cut_top(h).columns(cols, gap);
        a.cut_top(gap);
        for (i, (r, core)) in places.into_iter().zip(row).enumerate() {
            let k = n * cols + i;
            ui.p.fill(r, 10.0f32.min(h / 4.0), c.card);
            let mut q = r.inset(8.0, 5.0);
            if h >= 62.0 {
                ui.text(&tr("Core {}").replace("{}", &(k + 1).to_string()), q.cut_top(14.0), 10.5, 400, c.dim);
            }
            let of: [fn(&Core) -> Option<f32>; 2] = [|c| Some(c.first), |c| c.second];
            let threads: Vec<_> = of.into_iter().zip([c.accent, c.second()]).filter_map(|(f, col)| Some((f, col, f(core)?))).collect();
            for (mut r, (f, col, v)) in q.columns(threads.len(), 8.0).into_iter().zip(threads) {
                if h >= 44.0 {
                    let mut t = r.cut_top(14.0);
                    let says = percent(v);
                    let w = ui.p.measure(&says, 11.0, 600) + 1.0;
                    if t.w > w + 22.0 {
                        ui.text(&format!("T{thread}"), t, 10.5, 400, c.dim);
                    }
                    ui.right(&says, t.cut_right(w), 11.0, 600, if v > 0.92 { load_color(&c, v) } else { c.text });
                    r.cut_top(2.0);
                }
                lines(ui, r);
                curve(ui, r, &past(st, |s| s.cores.get(k).and_then(f)), 1.3, col, true);
                thread += 1;
            }
        }
    }
}
