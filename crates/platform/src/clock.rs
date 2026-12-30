//! How fast the processor runs right now, and what it is called.
use crate::counters::Counters;
use crate::util::{reg_text, reg_u32};
use windows::core::GUID;
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;

const ABOUT: &str = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";

/// Without what every processor has in its name.
pub fn name() -> String {
    short(&reg_text(HKEY_LOCAL_MACHINE, ABOUT, "ProcessorNameString").unwrap_or_default())
}

fn short(name: &str) -> String {
    let s = name.replace("(R)", "").replace("(TM)", "").replace("(tm)", "");
    let s = s.split(" @ ").next().unwrap_or_default();
    let words: Vec<&str> = s.split_whitespace().filter(|w| !matches!(*w, "CPU" | "Processor") && !w.ends_with("-Core")).collect();
    words.join(" ")
}

pub const PROCESSOR: GUID = GUID::from_u128(0xb4fc721a_0378_476f_89ba_a5a79f810b36);
/// "% Processor Performance", and what it is divided by. The other ways to ask always answer with the speed on the label.
const PERFORMANCE: [u32; 2] = [24, 25];

pub struct Clock {
    counters: Counters,
    was: (u64, u64),
    /// In GHz.
    label: f32,
}

impl Clock {
    pub fn new() -> Option<Clock> {
        let label = reg_u32(HKEY_LOCAL_MACHINE, ABOUT, "~MHz")? as f32 / 1000.0;
        Some(Clock { counters: Counters::open(PROCESSOR, "_Total")?, was: (0, 0), label })
    }
    /// The mean since the last time, in GHz. Nothing at first.
    pub fn now(&mut self) -> Option<f32> {
        let mut now = (0, 0);
        self.counters.read(PERFORMANCE, |_, [done, base]| now = (done, base))?;
        let was = std::mem::replace(&mut self.was, now);
        // The second one has only 32 bits, and starts over.
        let base = (now.1 as u32).wrapping_sub(was.1 as u32);
        // In percent of the label, and more than 100 is what this is about.
        let ghz = now.0.saturating_sub(was.0) as f64 / base.max(1) as f64 / 100.0 * self.label as f64;
        (was.0 > 0 && base > 0 && ghz > 0.0).then_some(ghz as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_are_short() {
        assert_eq!(short("AMD Ryzen 9 5950X 16-Core Processor            "), "AMD Ryzen 9 5950X");
        assert_eq!(short("Intel(R) Core(TM) i7-10700K CPU @ 3.80GHz"), "Intel Core i7-10700K");
        assert_eq!(short("13th Gen Intel(R) Core(TM) i5-13600K"), "13th Gen Intel Core i5-13600K");
    }
    #[test]
    #[ignore = "measures this computer"]
    fn the_clock_is_near_its_label() {
        let mut c = Clock::new().unwrap();
        assert_eq!(c.now(), None);
        for _ in 0..3 {
            std::thread::sleep(std::time::Duration::from_millis(700));
            let v = c.now().unwrap();
            println!("{} {v} GHz of {}", name(), c.label);
            assert!(v > c.label * 0.05 && v < c.label * 2.5);
        }
    }
}
