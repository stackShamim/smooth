//! Alarms and scheduled shutdown/restart/sleep timer handlers.
use crate::app::{App, Tick};
use crate::state::*;
use crate::views::topic;
use smooth_core::alarm::{parse_alarm, Alarm};
use smooth_core::config::Island;
use smooth_core::date::minutes;
use smooth_core::i18n::tr;
use smooth_platform::{audio, util};
use std::time::{Duration, Instant};

pub const NOTICE: Duration = Duration::from_secs(60);
pub const SNOOZE: i64 = 10;
pub const MORE: i64 = 10;
const RINGS: Duration = Duration::from_secs(300);
const MISSED: Duration = Duration::from_secs(300);

pub fn session_name(s: Session) -> &'static str {
    match s {
        Session::Lock => tr("Lock"),
        Session::Sleep => tr("Sleep"),
        Session::SignOut => tr("Sign out"),
        Session::Restart => tr("Restart"),
        Session::ShutDown => tr("Shut down"),
        Session::Hibernate => tr("Hibernate"),
    }
}

impl App {
    fn silent(&self) -> bool {
        self.run.hands_off || self.run.trial
    }
    pub fn alarms_changed(&mut self) {
        self.unsaved.alarms = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::LISTS | topic::VIEW;
    }

    pub fn ring_what_is_due(&mut self) {
        let now = self.st.now;
        let due = self.st.alarms.pass(now);
        if due.is_empty() {
            return;
        }
        self.alarms_changed();
        let (late, fresh): (Vec<_>, Vec<_>) = due.into_iter().partition(|d| d.late);
        if let Some(d) = late.first() {
            let at = self.st.clock(minutes(d.at));
            self.say(tr("Missed alarm"), format!("{at}  {}", d.label).trim());
        }
        if let Some(d) = fresh.first() {
            let labels: Vec<&str> = fresh.iter().map(|d| d.label.as_str()).filter(|l| !l.is_empty()).collect();
            self.ring(labels.join(", "), d.at);
        }
    }
    fn ring(&mut self, label: String, at: i64) {
        self.st.snoozed = None;
        let text = if label.is_empty() { self.st.clock(minutes(at)) } else { label.clone() };
        crate::uia::announce(self, &format!("{} {text}", tr("Alarm")));
        self.st.ring = Some(Ring { label, at, until: Instant::now() + RINGS });
        self.say(tr("Alarm"), &text);
        if !self.silent() {
            audio::ring(true);
        }
        self.dirty |= topic::TIMER | topic::PILL;
    }
    pub fn ring_stop(&mut self) -> Option<Ring> {
        let was = self.st.ring.take();
        self.dirty |= topic::TIMER | topic::PILL | topic::VIEW;
        was
    }
    pub fn ring_snooze(&mut self) {
        if let Some(r) = self.ring_stop() {
            self.st.snoozed = Some(Ring { until: Instant::now() + Duration::from_secs(SNOOZE as u64 * 60), at: util::local_now() + SNOOZE * 60, ..r });
        }
    }
    pub fn ring_tick(&mut self) {
        let now = Instant::now();
        if self.st.ring.as_ref().is_some_and(|r| r.until <= now) {
            if let Some(r) = self.ring_stop() {
                let at = self.st.clock(minutes(r.at));
                self.say(tr("Missed alarm"), format!("{at}  {}", r.label).trim());
            }
        }
        if let Some(r) = self.st.snoozed.take_if(|r| r.until <= now) {
            self.ring(r.label, r.at);
        }
    }

    pub fn add_alarm(&mut self, text: &str) -> bool {
        let Some((minutes, days, label)) = parse_alarm(text) else { return false };
        let list = &mut self.st.alarms.list;
        list.push(Alarm { minutes, days, label, on: true, since: util::local_now() });
        list.sort_by_key(|a| a.minutes);
        self.st.alarm_open = None;
        self.alarms_changed();
        true
    }
    pub fn change_alarm(&mut self, i: usize, f: impl FnOnce(&mut Alarm)) {
        if let Some(a) = self.st.alarms.list.get_mut(i) {
            f(a);
            a.since = util::local_now();
        }
        self.alarms_changed();
    }

    pub fn plan(&mut self, secs: i64) {
        let act = self.st.later_act;
        self.st.later = Some(Later { act, total: secs, ends: Instant::now() + Duration::from_secs(secs.max(1) as u64), warned: false });
        self.cancel(Tick::Later);
        self.schedule_alarms();
        self.dirty |= topic::TIMER | topic::PILL | topic::VIEW;
    }
    pub fn plan_more(&mut self) {
        if let Some(l) = &mut self.st.later {
            l.ends = l.ends.max(Instant::now()) + Duration::from_secs(MORE as u64 * 60);
            l.total = l.left().as_secs() as i64;
            l.warned = false;
        }
        self.cancel(Tick::Later);
        self.schedule_alarms();
        self.dirty |= topic::TIMER | topic::PILL | topic::VIEW;
    }
    pub fn plan_stop(&mut self) {
        self.st.later = None;
        self.cancel(Tick::Later);
        self.dirty |= topic::TIMER | topic::PILL | topic::VIEW;
    }
    pub fn plan_tick(&mut self) {
        let Some(l) = &mut self.st.later else { return };
        let (left, act) = (l.left(), l.act);
        if l.ends.elapsed() > MISSED {
            self.plan_stop();
            self.say(tr("The planned moment has passed"), session_name(act));
            return;
        }
        if left.is_zero() && l.warned {
            self.plan_stop();
            if self.silent() {
                self.say(session_name(act), tr("Only a trial: nothing happens"));
            } else {
                self.save_now();
                match act {
                    Session::Lock => util::session::lock(),
                    Session::Sleep => util::session::sleep(),
                    Session::Hibernate => util::session::hibernate(),
                    Session::SignOut => util::session::sign_out(),
                    Session::Restart => util::session::restart(false),
                    Session::ShutDown => util::session::shut_down(),
                }
            }
            return;
        }
        if left <= NOTICE && !l.warned {
            l.warned = true;
            if left.is_zero() {
                l.ends = Instant::now() + NOTICE;
            }
            let title = match act {
                Session::Restart => tr("Restarting soon"),
                Session::Sleep => tr("Going to sleep soon"),
                _ => tr("Shutting down soon"),
            };
            self.say(title, &format!("in {} s", left.as_secs()));
            if !self.silent() {
                audio::ring(true);
            }
        }
        self.schedule_alarms();
        self.dirty |= topic::TIMER | topic::PILL | topic::VIEW;
    }
    pub fn schedule_alarms(&mut self) {
        if let Some(l) = &self.st.later {
            let left = l.left();
            let seen = matches!(self.panel(), Some(What::Widget(Island::Shutdown)));
            let ms = if seen || left <= NOTICE { left.subsec_millis() as u64 } else { (left.as_millis() % 60_000) as u64 };
            self.after(Tick::Later, if left.is_zero() { 1 } else { ms + 250 });
        }
        if let Some(t) = [&self.st.ring, &self.st.snoozed].into_iter().flatten().map(|r| r.until).min() {
            self.at(Tick::Ring, t);
        }
    }
}
