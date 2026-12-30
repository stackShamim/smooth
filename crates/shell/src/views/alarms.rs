//! Alarms and Shut down timer floating panels.
use super::widgets::title;
use crate::alarms::{session_name, MORE};
use crate::state::*;
use crate::ui::*;
use smooth_core::alarm::{Alarm, WEEK, WEEKEND, WORKDAYS};
use smooth_core::date::{countdown, minutes, span, Date, DAY};
use smooth_core::i18n::{tr, weekday, weekday_short};
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
const W: f32 = 348.0;
const HEAD: f32 = 30.0;
const FIELD: f32 = 40.0;
const ROW: f32 = 58.0;
const DAYS: f32 = 42.0;
const NONE: f32 = 116.0;
const CARD: f32 = 92.0;
const STEP: f32 = 34.0;
const PRESETS: [i64; 4] = [15, 30, 60, 120];
const SOON: i64 = DAY;

fn total(st: &State) -> f32 {
    let n = st.alarms.list.len();
    if n == 0 {
        return NONE;
    }
    n as f32 * ROW + if st.alarm_open.is_some_and(|i| i < n) { DAYS } else { 0.0 }
}
pub fn size(st: &State, max: f32) -> (f32, f32) {
    (W, (PAD * 2.0 + HEAD + total(st) + 8.0 + FIELD).min(max))
}
pub fn plan_size() -> (f32, f32) {
    (W, PAD * 2.0 + HEAD + 36.0 + 10.0 + CARD + 10.0 + STEP + 10.0 + FIELD)
}

fn days(a: &Alarm, monday: bool) -> String {
    match a.days & WEEK {
        0 => tr("Once").into(),
        WEEK => tr("Every day").into(),
        WORKDAYS => tr("Weekdays").into(),
        WEEKEND => tr("Weekends").into(),
        d => week(monday).filter(|i| d >> i & 1 == 1).map(|i| weekday_short(i).trim_end_matches('.')).collect::<Vec<_>>().join(", "),
    }
}
fn week(monday: bool) -> impl Iterator<Item = usize> {
    (0..7).map(move |i| if monday { i } else { (i + 6) % 7 })
}

pub fn when(st: &State) -> Option<String> {
    if let Some(r) = &st.snoozed {
        return Some(st.clock(minutes(r.at)));
    }
    let (at, _) = st.alarms.next(st.now)?;
    let time = st.clock(minutes(at));
    Some(if at - st.now < SOON { time } else { format!("{} {time}", weekday_short(Date::of(at).weekday()).trim_end_matches('.')) })
}

pub fn draw(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let next = match (&st.snoozed, st.alarms.next(st.now)) {
        (Some(r), _) => tr("Snoozed until {}").replace("{}", &st.clock(minutes(r.at))),
        (_, Some((at, _))) => format!("{} {}", tr("in"), span(at - st.now)),
        _ => String::new(),
    };
    title(ui, &mut a, tr("Alarms"), &next);
    let foot = a.cut_bottom(FIELD);
    a.cut_bottom(8.0);
    ui.field(foot, Field::Alarm, tr("Add: 7:30 weekdays gym"), Some(g::ADD), 13.0);
    if st.alarms.list.is_empty() {
        ui.empty(a, g::BELL, tr("No alarms"), tr("Type a time below and press Enter"));
    } else if total(st) <= a.h + 0.5 {
        rows(ui, a);
    } else {
        ui.out.body = Some((a, total(st)));
    }
}
pub fn rows(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let monday = st.first_day() == 0;
    for (i, x) in st.alarms.list.iter().enumerate() {
        let open = st.alarm_open == Some(i);
        let all = a.cut_top(ROW + if open { DAYS } else { 0.0 }).inset(0.0, 3.0);
        ui.card(all);
        let time = st.clock(x.minutes);
        let days = days(x, monday);
        ui.spot(all, &format!("{time}, {days}. {}", x.label), 16.0, Act::AlarmOpen(i)).role = Role::Toggle(open);
        let mut r = rect(all.x + 14.0, all.y, all.w - 20.0, ROW - 6.0);
        ui.icon_button(r.cut_right(30.0).center(28.0, 28.0), g::CLOSE, tr("Delete"), Act::AlarmDelete(i));
        let switch = r.cut_right(54.0);
        ui.toggle(rect(switch.x, switch.cy() - 15.0, 50.0, 30.0), 4.0, 12.0, x.on, &time, Act::AlarmToggle(i));
        let w = ui.p.measure(&time, 20.0, 600) + 14.0;
        ui.text(&time, r.cut_left(w), 20.0, 600, if x.on { c.text } else { c.faint });
        if x.label.is_empty() {
            ui.text(&days, r, 12.5, 400, c.dim);
        } else {
            ui.text(&x.label, rect(r.x, r.cy() - 18.0, r.w, 18.0), 13.0, 600, if x.on { c.text } else { c.dim });
            ui.text(&days, rect(r.x, r.cy() + 1.0, r.w, 16.0), 11.5, 400, c.dim);
        }
        if open {
            let line = rect(all.x + 10.0, all.y + ROW - 8.0, all.w - 20.0, 34.0);
            for (d, r) in week(monday).zip(line.columns(7, 4.0)) {
                let (q, on) = (r.center(34.0, 30.0), x.days >> d & 1 == 1);
                ui.p.fill(q, 11.0, if on { c.accent } else { c.track });
                ui.center(weekday_short(d).trim_end_matches('.'), q, 11.0, 600, if on { c.on_accent } else { c.dim });
                ui.spot(q, weekday(d), 11.0, Act::AlarmDay(i, d as u8)).role = Role::Toggle(on);
            }
        }
    }
}

fn short(mins: i64) -> String {
    match mins {
        m if m % 60 == 0 => format!("{} h", m / 60),
        m => format!("{m} min"),
    }
}
pub fn plan(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    title(ui, &mut a, tr("Shut down timer"), "");
    let kinds = [Session::ShutDown, Session::Restart, Session::Sleep].map(|s| (session_name(s).to_string(), st.later_act == s, Act::LaterKind(s)));
    ui.segments(a.cut_top(36.0), &kinds);
    a.cut_top(10.0);
    let card = a.cut_top(CARD);
    a.cut_top(10.0);
    let steps = a.cut_top(STEP);
    a.cut_top(10.0);
    ui.card(card);
    let mut q = card.inset(16.0, 0.0);
    let ring = q.cut_left(58.0);
    q.cut_left(16.0);
    let left = st.later.as_ref().map(|l| l.left().as_secs_f32().ceil());
    let share = st.later.as_ref().zip(left).map_or(0.0, |(l, s)| s / l.total.max(1) as f32);
    ui.p.ring(ring.cx(), ring.cy(), 26.0, 5.0, share, if st.later.as_ref().is_some_and(|l| l.warned) { c.warn } else { c.accent }, c.track);
    ui.p.icon(glyph(st.later_act), ring, 18.0, if left.is_some() { c.text } else { c.faint });
    let (big, small) = match left {
        Some(s) => (countdown(s as i64), format!("{} {}", tr("at"), st.clock(minutes(smooth_platform::util::local_now() + s as i64)))),
        None => (tr("Not planned").into(), tr("Choose how long from now").into()),
    };
    ui.text(&big, rect(q.x, q.cy() - 26.0, q.w, 32.0), if left.is_some() { 27.0 } else { 17.0 }, 600, c.text);
    ui.text(&small, rect(q.x, q.cy() + 7.0, q.w, 18.0), 12.5, 400, c.dim);
    if left.is_some() {
        let [more, stop] = steps.columns(2, 8.0)[..] else { return };
        ui.button(more, None, &format!("+{MORE} min"), Kind::Normal, Act::LaterMore);
        ui.button(stop, None, tr("Cancel"), Kind::Primary, Act::LaterStop);
    } else {
        for (m, r) in PRESETS.into_iter().zip(steps.columns(PRESETS.len(), 8.0)) {
            ui.button(r, None, &short(m), Kind::Normal, Act::Later(m * 60));
        }
    }
    ui.field(a.cut_top(FIELD), Field::Later, tr("Or type: 1h 30m, 23:30"), Some(g::CLOCK), 13.0);
}
pub fn glyph(s: Session) -> char {
    match s {
        Session::Restart => g::RESTART,
        Session::Sleep => g::MOON,
        _ => g::POWER,
    }
}
