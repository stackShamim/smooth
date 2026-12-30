//! HID++ 2.0, which Logitech's devices speak, straight or through their receiver. A device has a table of features. Feature 0
//! tells where in the table another one is, and each has a few functions.
//!
//! Here is what goes over the wire and what it means. Who sends it is in `platform`.
use super::Reading;
use crate::bluetooth::DeviceKind;

/// The number of the short report and of the long one, and how long each is with that number.
pub const SHORT: (u8, usize) = (0x10, 7);
pub const LONG: (u8, usize) = (0x11, 20);
/// The number of what is plugged in itself: a device on its cable, or a receiver. The devices of a receiver have 1 to 6.
pub const SELF: u8 = 0xFF;
/// Comes back with each answer, so that those for other programs can be told from ours.
const US: u8 = 0x0B;

const ROOT: u8 = 0;
const DEVICE_INFO: u16 = 0x0003;
const DEVICE_NAME: u16 = 0x0005;
const BATTERY_STATUS: u16 = 0x1000;
const BATTERY_VOLTAGE: u16 = 0x1001;
const UNIFIED_BATTERY: u16 = 0x1004;

/// What an answer has to say. A short one has three bytes of it.
pub type Words = Vec<u8>;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trouble {
    /// Nothing came in time, or it could not be sent.
    Silence,
    /// The receiver answered in the older protocol: it has no such device, cannot reach it, or was asked itself.
    Receiver(u8),
    /// The device does not want to.
    Refused(u8),
}
impl Trouble {
    /// What a receiver says about a number that nobody has.
    pub const NOBODY: Trouble = Trouble::Receiver(0x08);
}

/// One question to a device.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Question {
    pub device: u8,
    /// Its place in the table.
    pub feature: u8,
    pub function: u8,
    pub words: [u8; 3],
}
impl Question {
    pub fn report(&self, (number, length): (u8, usize)) -> Vec<u8> {
        let mut r = vec![number, self.device, self.feature, self.function << 4 | US];
        r.extend(self.words);
        r.resize(length, 0);
        r
    }
    /// What a report has to say about this question. `None`: it is about something else.
    pub fn answer(&self, report: &[u8]) -> Option<Result<Words, Trouble>> {
        const OLD_ERROR: u8 = 0x8F;
        const ERROR: u8 = 0xFF;
        let length = [SHORT, LONG].iter().find(|(n, _)| report.first() == Some(n))?.1;
        let r = report.get(1..length)?;
        let asked = [self.feature, self.function << 4 | US];
        match *r {
            [device, ..] if device != self.device => None,
            [_, OLD_ERROR, a, b, code, ..] if [a, b] == asked => Some(Err(Trouble::Receiver(code))),
            [_, ERROR, a, b, code, ..] if [a, b] == asked => Some(Err(Trouble::Refused(code))),
            [_, a, b, ref words @ ..] if [a, b] == asked => Some(Ok(words.to_vec())),
            _ => None,
        }
    }
}

/// Talk to one device until its battery is known. `None`: it has none that it tells about. The number is that of the device
/// itself, 0 if it has none.
pub fn read(device: u8, mut ask: impl FnMut(Question) -> Result<Words, Trouble>) -> Result<Option<(Reading, u32)>, Trouble> {
    let mut say = |feature: u8, function: u8, words: [u8; 3]| {
        let mut w = ask(Question { device, feature, function, words })?;
        w.resize(16, 0);
        Ok(w)
    };
    let (level, charging, rough) = if let Some(f) = find(&mut say, UNIFIED_BATTERY)? {
        unified(&say(f, 1, [0; 3])?)
    } else if let Some(f) = find(&mut say, BATTERY_STATUS)? {
        // Whoever knows fewer than ten steps means a range with each.
        let steps = say(f, 1, [0; 3])?[0];
        let (level, charging) = status(&say(f, 0, [0; 3])?);
        (level, charging, steps < 10)
    } else if let Some(f) = find(&mut say, BATTERY_VOLTAGE)? {
        let (level, charging) = voltage(&say(f, 0, [0; 3])?);
        (level, charging, true)
    } else {
        return Ok(None);
    };
    let Some(percent) = level else { return Ok(None) };
    let (mut name, mut kind) = (String::new(), DeviceKind::Other);
    if let Some(f) = find(&mut say, DEVICE_NAME)? {
        let length = say(f, 0, [0; 3])?[0] as usize;
        while name.len() < length {
            let part = say(f, 1, [name.len() as u8, 0, 0])?;
            let part: String = part.iter().take(length - name.len()).take_while(|b| (b' '..=b'~').contains(*b)).map(|b| *b as char).collect();
            if part.is_empty() {
                break;
            }
            name += &part;
        }
        kind = kind_of(say(f, 2, [0; 3])?[0]);
    }
    let unit = match find(&mut say, DEVICE_INFO)? {
        Some(f) => say(f, 0, [0; 3])?[1..5].iter().fold(0, |n, b| n << 8 | *b as u32),
        None => 0,
    };
    if name.is_empty() {
        name = "Logitech".into();
    }
    Ok(Some((Reading { name, kind, percent, charging, rough, bluetooth: false }, unit)))
}
/// Where a feature is in the table of the device, if it is there.
fn find(say: &mut impl FnMut(u8, u8, [u8; 3]) -> Result<Words, Trouble>, feature: u16) -> Result<Option<u8>, Trouble> {
    let [a, b] = feature.to_be_bytes();
    Ok(Some(say(ROOT, 0, [a, b, 0])?[0]).filter(|n| *n != ROOT))
}

/// The level, whether it is charged, and whether the level is only one of four steps.
fn unified(w: &[u8]) -> (Option<u8>, bool, bool) {
    let charging = matches!(w[2], 1..=3);
    match (w[0], w[1]) {
        (0, steps) => {
            let level = [(8, 90), (4, 50), (2, 20), (1, 5)].iter().find(|(bit, _)| steps & bit != 0);
            (level.map(|l| l.1), charging, true)
        }
        (exact, _) => (Some(exact.min(100)), charging, false),
    }
}
fn status(w: &[u8]) -> (Option<u8>, bool) {
    const FULL: u8 = 3;
    let charging = matches!(w[2], 1..=4);
    // Many do not know the level while they are charged.
    let level = if w[2] == FULL { Some(100) } else { Some(w[0].min(100)).filter(|v| *v > 0 || !charging) };
    (level, charging)
}
fn voltage(w: &[u8]) -> (Option<u8>, bool) {
    const CABLE: u8 = 0x80;
    /// What is left in a lithium cell at so many millivolts.
    const CURVE: [(u16, u8); 13] = [(4186, 100), (4067, 90), (3989, 80), (3922, 70), (3859, 60), (3811, 50), (3778, 40), (3751, 30), (3717, 20), (3671, 10), (3646, 5), (3579, 2), (3500, 0)];
    let mv = u16::from_be_bytes([w[0], w[1]]);
    let level = match CURVE.iter().position(|(v, _)| mv >= *v) {
        Some(0) => 100,
        Some(i) => {
            let ((above, more), (below, less)) = (CURVE[i - 1], CURVE[i]);
            less + ((mv - below) as u32 * (more - less) as u32 / (above - below) as u32) as u8
        }
        None => 0,
    };
    ((mv > 0).then_some(level), w[2] & CABLE != 0)
}
fn kind_of(n: u8) -> DeviceKind {
    match n {
        0 | 2 => DeviceKind::Keyboard,
        // Also what moves a pointer in another way, and what turns pages.
        1 | 3..=6 => DeviceKind::Mouse,
        8 => DeviceKind::Headphones,
        10..=12 => DeviceKind::Gamepad,
        14 => DeviceKind::Speaker,
        _ => DeviceKind::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(hex: &str) -> Vec<u8> {
        hex.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect()
    }
    /// A receiver that answers what a real one did. Each line is a question and its answer; whatever is left out of the
    /// answer is zero, and what is not in the list gets none.
    fn play(device: u8, talk: &str) -> Result<Option<(Reading, u32)>, Trouble> {
        let talk: Vec<_> = talk.lines().filter_map(|l| l.split_once('>')).map(|(q, a)| (bytes(q), bytes(a))).collect();
        read(device, |q| {
            let (_, a) = talk.iter().find(|(asked, _)| *asked == q.report(SHORT)).ok_or(Trouble::Silence)?;
            let mut a = a.clone();
            a.resize(if a[0] == LONG.0 { LONG.1 } else { SHORT.1 }, 0);
            q.answer(&a).expect("this is the answer")
        })
    }

    /// From a G502 X LIGHTSPEED, with another number of the device.
    const MOUSE: &str = "
        10 01 00 0B 10 04 00 > 11 01 00 0B 06 00 03
        10 01 06 1B 00 00 00 > 11 01 06 1B 43 04 00 00
        10 01 00 0B 00 05 00 > 11 01 00 0B 03
        10 01 03 0B 00 00 00 > 11 01 03 0B 11
        10 01 03 1B 00 00 00 > 11 01 03 1B 47 35 30 32 20 58 20 4C 49 47 48 54 53 50 45 45
        10 01 03 1B 10 00 00 > 11 01 03 1B 44
        10 01 03 2B 00 00 00 > 11 01 03 2B 03
        10 01 00 0B 00 03 00 > 11 01 00 0B 02 00 04
        10 01 02 0B 00 00 00 > 11 01 02 0B 0C 01 02 03 04 00 0C 40 9F C0 98 00 00 01 01 00";

    #[test]
    fn a_mouse_behind_its_receiver() {
        let mouse = Reading { name: "G502 X LIGHTSPEED".into(), kind: DeviceKind::Mouse, percent: 67, ..Default::default() };
        assert_eq!(play(1, MOUSE), Ok(Some((mouse, 0x01020304))));
        let charging = play(1, &MOUSE.replace("43 04 00 00", "43 04 01 01")).unwrap().unwrap().0;
        assert!(charging.charging && charging.percent == 67);
    }
    #[test]
    fn whoever_only_knows_four_steps_is_rough() {
        let steps = |b: &str| play(1, &MOUSE.replace("43 04 00 00", b)).unwrap().map(|(r, _)| (r.percent, r.rough));
        assert_eq!(["00 08 00", "00 04 00", "00 02 00", "00 01 00", "00 00 00"].map(steps), [Some((90, true)), Some((50, true)), Some((20, true)), Some((5, true)), None]);
    }
    #[test]
    fn the_receiver_itself_and_places_nobody_has() {
        assert_eq!(play(SELF, "10 FF 00 0B 10 04 00 > 10 FF 8F 00 0B 01 00"), Err(Trouble::Receiver(1)));
        assert_eq!(play(2, "10 02 00 0B 10 04 00 > 10 02 8F 00 0B 08 00"), Err(Trouble::NOBODY));
        assert_eq!(play(3, ""), Err(Trouble::Silence), "asleep");
        assert_eq!(play(1, "10 01 00 0B 10 04 00 > 11 01 FF 00 0B 08"), Err(Trouble::Refused(8)));
    }
    /// Without the newer feature, a name or a number of its own.
    #[test]
    fn older_devices() {
        let none = "10 01 00 0B 10 04 00 > 11 01 00 0B 00\n10 01 00 0B 00 05 00 > 11 01 00 0B 00\n10 01 00 0B 00 03 00 > 11 01 00 0B 00\n";
        let get = |more: &str| play(1, &format!("{none}{more}")).unwrap().map(|(r, unit)| (r.name, r.percent, r.charging, r.rough, unit));
        let status = |steps: &str, says: &str| get(&format!("10 01 00 0B 10 00 00 > 11 01 00 0B 05\n10 01 05 1B 00 00 00 > 11 01 05 1B {steps}\n10 01 05 0B 00 00 00 > 11 01 05 0B {says}"));
        let is = |percent, charging, rough| Some(("Logitech".to_string(), percent, charging, rough, 0));
        assert_eq!(status("64", "37 32 00"), is(55, false, false));
        assert_eq!(status("04", "32 14 00"), is(50, false, true));
        assert_eq!(status("04", "00 00 03"), is(100, true, true));
        assert_eq!(status("04", "00 00 01"), None, "charging, and nobody knows how far it is");
        let volts = |says: &str| get(&format!("10 01 00 0B 10 00 00 > 11 01 00 0B 00\n10 01 00 0B 10 01 00 > 11 01 00 0B 04\n10 01 04 0B 00 00 00 > 11 01 04 0B {says}"));
        assert_eq!([volts("0E E3 00"), volts("10 68 80"), volts("0D 00 00")], [is(50, false, true), is(100, true, true), is(0, false, true)]);
        assert_eq!(get("10 01 00 0B 10 00 00 > 11 01 00 0B 00\n10 01 00 0B 10 01 00 > 11 01 00 0B 00"), None, "no battery");
    }
    #[test]
    fn what_others_talk_about_is_not_ours() {
        let q = Question { device: 1, feature: 6, function: 1, words: [0; 3] };
        let answer = |hex: &str| {
            let mut r = bytes(hex);
            r.resize(20, 0);
            q.answer(&r)
        };
        assert!(matches!(answer("11 01 06 1B 43 04"), Some(Ok(w)) if w[..2] == [0x43, 4]));
        // Another device, another program, a movement the mouse tells of by itself, another sort of report.
        for r in ["11 02 06 1B 43", "11 01 06 1A 43", "11 01 06 00 43", "20 01 06 1B 43"] {
            assert_eq!(answer(r), None, "{r}");
        }
        assert_eq!(q.answer(&[0x11, 1, 6]), None, "cut off");
        assert_eq!(q.answer(&[]), None);
    }
}
