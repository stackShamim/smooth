//! Batteries that Windows does not know: of what talks to a receiver in a USB port, and of game controllers. What Windows
//! does know is in `bluetooth`.
use crate::bluetooth::{Bluetooth, DeviceKind};
use crate::i18n::percent;
use std::time::{Duration, Instant};

pub mod hidpp;

/// What one device said about its battery.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    pub name: String,
    pub kind: DeviceKind,
    pub percent: u8,
    pub charging: bool,
    /// It only knows a few steps, or a voltage.
    pub rough: bool,
    /// It is connected over Bluetooth, so Windows may know its battery as well.
    pub bluetooth: bool,
}
impl Reading {
    pub fn says(&self) -> String {
        if self.rough {
            format!("~{}", percent(self.percent))
        } else {
            percent(self.percent)
        }
    }
}

/// Ours, without those that are in the list of Windows with their battery already.
pub fn own<'a>(known: &[Bluetooth], ours: &'a [Reading]) -> impl Iterator<Item = &'a Reading> {
    let mut twice = known.iter().filter(|d| d.connected && d.battery.is_some() && d.kind == DeviceKind::Gamepad).count();
    ours.iter().filter(move |r| {
        let again = r.bluetooth && twice > 0;
        twice -= again as usize;
        !again
    })
}

/// A mouse, a keyboard, headphones and three controllers.
const MOST: usize = 6;
/// Those with a ring on the bar. Where there are too many, the fullest go.
pub fn rings(known: &[Bluetooth], ours: &[Reading]) -> Vec<Reading> {
    let windows = known.iter().filter(|d| d.connected).filter_map(|d| Some(Reading { name: d.name.clone(), kind: d.kind, percent: d.battery?, ..Default::default() }));
    let mut all: Vec<_> = windows.chain(own(known, ours).cloned()).collect();
    while all.len() > MOST {
        let fullest = (0..all.len()).max_by_key(|i| all[*i].percent).unwrap_or(0);
        all.remove(fullest);
    }
    all
}

/// The battery of a game controller, from the type and the level that XInput gives. `None`: it has none, or nobody knows.
/// The receivers of 8BitDo and others say they have a cable, and that it is full.
pub fn pad(battery: u8, level: u8) -> Option<u8> {
    const ALKALINE: u8 = 2;
    const NIMH: u8 = 3;
    matches!(battery, ALKALINE | NIMH).then_some(())?;
    [5, 35, 65, 100].get(level as usize).copied()
}
/// What a controller is called, and whether that model is connected over Bluetooth.
pub fn pad_name(vendor: u16, product: u16) -> Option<(&'static str, bool)> {
    Some(match (vendor, product) {
        (0x045E, 0x0B12) => ("Xbox Series X|S Controller", false),
        (0x045E, 0x0B13) => ("Xbox Series X|S Controller", true),
        (0x045E, 0x02D1 | 0x02DD | 0x02EA) => ("Xbox One Controller", false),
        (0x045E, 0x02E0 | 0x02FD | 0x0B20) => ("Xbox One Controller", true),
        (0x045E, 0x02E3 | 0x0B00) => ("Xbox Elite Controller", false),
        (0x045E, 0x0B05 | 0x0B22) => ("Xbox Elite Controller", true),
        (0x2DC8, _) => ("8BitDo Controller", false),
        _ => return None,
    })
}
/// Two of a model get a number, or nobody could tell which one is empty.
pub fn tell_apart(all: &mut [Reading]) {
    for i in (1..all.len()).rev() {
        let before = all[..i].iter().filter(|r| r.name == all[i].name).count();
        if before > 0 {
            all[i].name += &format!(" {}", before + 1);
        }
    }
}

/// One place where a device answered, or could.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    /// The receiver, and the number the device has there.
    pub place: String,
    /// The number of the device itself, the same with a cable and without; 0 if it does not tell.
    pub unit: u32,
    /// `None` while it is asleep or switched off. Which of them, nobody knows.
    pub reading: Option<Reading>,
}
/// A mouse sleeps after a few minutes and then does not answer. Its ring stays for a while, or the bar would change its
/// width every time.
#[derive(Default)]
pub struct Memory {
    kept: Vec<(Seen, Instant)>,
    pub unheard: bool,
}
impl Memory {
    const KEEPS: Duration = Duration::from_secs(30 * 60);

    /// All that can be shown, in the order they were found. A place that is gone is forgotten.
    pub fn update(&mut self, seen: Vec<Seen>, now: Instant) -> Vec<Reading> {
        let awake = |unit: u32| unit != 0 && seen.iter().any(|s| s.unit == unit && s.reading.is_some());
        let kept = |s: &Seen| self.kept.iter().find(|(old, at)| old.place == s.place && !awake(old.unit) && now.duration_since(*at) < Self::KEEPS).cloned();
        let all: Vec<_> = seen.iter().filter_map(|s| if s.reading.is_some() { Some((s.clone(), now)) } else { kept(s) }).collect();
        self.unheard = all.len() < seen.len();
        self.kept = all;
        self.kept.iter().filter_map(|(s, _)| s.reading.clone()).collect()
    }
}

/// How long to wait until they are read again.
///
/// The first question to a mouse that sleeps gets no answer in time, and maybe the next ones neither: its radio only listens
/// now and then. Asked once a minute, it could stay unknown for as long as nobody moves it.
pub struct Pace {
    tries: u8,
    fresh: bool,
}
impl Default for Pace {
    fn default() -> Self {
        Pace { tries: Self::TRIES, fresh: false }
    }
}
impl Pace {
    const TRIES: u8 = 15;
    const AGAIN: Duration = Duration::from_secs(2);
    const EVERY: Duration = Duration::from_secs(60);
    /// A device that was just plugged in says more once it has settled, and a controller tells its battery only some time later.
    const SETTLED: Duration = Duration::from_millis(1500);
    const LATER: Duration = Duration::from_secs(15);

    /// Something was plugged in or pulled out.
    pub fn changed(&mut self) -> Duration {
        *self = Pace { tries: Self::TRIES, fresh: true };
        Self::SETTLED
    }
    /// They were read. `unheard`: somebody is there who has never answered.
    pub fn read(&mut self, unheard: bool) -> Duration {
        if unheard && self.tries > 0 {
            self.tries -= 1;
            return Self::AGAIN;
        }
        if !unheard {
            self.tries = Self::TRIES;
        }
        if std::mem::take(&mut self.fresh) {
            Self::LATER
        } else {
            Self::EVERY
        }
    }
}

/// Made-up ones for the pictures of `--render`.
pub fn demo() -> Vec<Reading> {
    let one = |name: &str, kind, percent, charging, rough| Reading { name: name.into(), kind, percent, charging, rough, bluetooth: false };
    vec![
        one("Gaming mouse", DeviceKind::Mouse, 74, false, false),
        one("Wireless keyboard", DeviceKind::Keyboard, 42, true, false),
        one("Xbox Series X|S Controller", DeviceKind::Gamepad, 65, false, true),
        one("Xbox One Controller", DeviceKind::Gamepad, 5, false, true),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn known(name: &str, kind: DeviceKind, connected: bool, battery: Option<u8>) -> Bluetooth {
        Bluetooth { name: name.into(), kind, connected, battery, ..Default::default() }
    }
    fn reading(name: &str, percent: u8) -> Reading {
        Reading { name: name.into(), kind: DeviceKind::Mouse, percent, ..Default::default() }
    }
    fn names(all: &[Reading]) -> Vec<&str> {
        all.iter().map(|r| r.name.as_str()).collect()
    }

    #[test]
    fn more_than_three_rings_and_the_fullest_go_first() {
        let there = [known("buds", DeviceKind::Headphones, true, Some(90)), known("away", DeviceKind::Keyboard, false, Some(1)), known("keys", DeviceKind::Keyboard, true, Some(50))];
        let mut ours: Vec<_> = [("mouse", 100), ("pad", 65), ("pad 2", 5)].map(|(n, v)| reading(n, v)).into();
        assert_eq!(names(&rings(&there, &ours)), ["buds", "keys", "mouse", "pad", "pad 2"]);
        ours.extend([reading("pad 3", 35), reading("pad 4", 100)]);
        assert_eq!(names(&rings(&there, &ours)), ["buds", "keys", "mouse", "pad", "pad 2", "pad 3"]);
    }
    #[test]
    fn they_need_no_bluetooth() {
        assert_eq!(names(&rings(&[], &[reading("mouse", 80)])), ["mouse"]);
    }
    #[test]
    fn a_controller_that_windows_knows_has_one_ring() {
        let pad = |name: &str, bluetooth| Reading { bluetooth, ..reading(name, 65) };
        let ours = [pad("stick", false), pad("air", true), pad("air 2", true)];
        let both = [known("Xbox", DeviceKind::Gamepad, true, Some(60))];
        assert_eq!(names(&rings(&both, &ours)), ["Xbox", "stick", "air 2"]);
        // Windows lists it, but without a battery.
        let silent = [known("Xbox", DeviceKind::Gamepad, true, None)];
        assert_eq!(names(&rings(&silent, &ours)), ["stick", "air", "air 2"]);
    }
    #[test]
    fn only_batteries_of_controllers_count() {
        assert_eq!([0, 1, 2, 3].map(|l| pad(2, l)), [Some(5), Some(35), Some(65), Some(100)]);
        assert_eq!(pad(3, 2), Some(65));
        let (disconnected, wired, unknown) = (0, 1, 0xFF);
        assert_eq!([disconnected, wired, unknown].map(|t| pad(t, 3)), [None; 3]);
        assert_eq!(pad(2, 4), None);
    }
    #[test]
    fn controllers_have_names() {
        assert_eq!(pad_name(0x045E, 0x0B12), Some(("Xbox Series X|S Controller", false)));
        assert_eq!(pad_name(0x045E, 0x02E0), Some(("Xbox One Controller", true)));
        assert_eq!(pad_name(0x2DC8, 0x301C), Some(("8BitDo Controller", false)));
        assert_eq!(pad_name(0, 0), None);
        let mut all = ["Pad", "Mouse", "Pad", "Pad"].map(|n| reading(n, 1));
        tell_apart(&mut all);
        assert_eq!(all.map(|r| r.name), ["Pad", "Mouse", "Pad 2", "Pad 3"]);
    }
    #[test]
    fn what_is_rough_says_so() {
        assert!(!reading("a", 65).says().contains('~'));
        assert!(Reading { rough: true, ..reading("a", 65) }.says().starts_with('~'));
    }
    #[test]
    fn who_sleeps_is_asked_again_soon_but_not_for_ever() {
        let mut p = Pace::default();
        for _ in 0..Pace::TRIES {
            assert_eq!(p.read(true), Pace::AGAIN);
        }
        assert_eq!([p.read(true), p.read(true), p.read(false)], [Pace::EVERY; 3]);
        assert_eq!(p.read(true), Pace::AGAIN, "another one, after all have answered");
        assert_eq!([p.changed(), p.read(false), p.read(false)], [Pace::SETTLED, Pace::LATER, Pace::EVERY]);
    }
    #[test]
    fn a_ring_stays_while_the_mouse_sleeps() {
        let start = Instant::now();
        let at = |minutes: u64| start + Duration::from_secs(minutes * 60);
        let seen = |place: &str, unit, percent: Option<u8>| Seen { place: place.into(), unit, reading: percent.map(|p| reading("mouse", p)) };
        let mut m = Memory::default();
        assert_eq!(m.update(vec![seen("a1", 0, None)], at(0)), [], "never heard of it");
        assert!(m.unheard);
        assert_eq!(m.update(vec![seen("a1", 7, Some(80))], at(1)), [reading("mouse", 80)]);
        assert_eq!(m.update(vec![seen("a1", 0, None)], at(20)), [reading("mouse", 80)]);
        assert!(!m.unheard, "it sleeps, but its battery is known");
        assert_eq!(m.update(vec![seen("a1", 0, None)], at(40)), [], "switched off, more likely");
        assert_eq!(m.update(vec![seen("a1", 7, Some(79))], at(41)), [reading("mouse", 79)]);
        // On its cable it answers somewhere else, and its place at the receiver is silent.
        assert_eq!(m.update(vec![seen("a1", 0, None), seen("usb", 7, Some(81))], at(42)), [reading("mouse", 81)]);
        m.update(vec![seen("a1", 7, Some(82))], at(43));
        assert_eq!(m.update(vec![], at(44)), [], "the receiver was pulled out");
        assert_eq!(m.update(vec![seen("a1", 0, None)], at(45)), []);
    }
}
