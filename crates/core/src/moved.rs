//! How fast programs move bytes, when all that is known is how many it were since each of them began.
use crate::stats::Instance;
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// After a longer pause what was seen before says nothing about now.
const STALE: Duration = Duration::from_secs(5);

/// Two directions.
type Bytes = [u64; 2];

/// What was seen in the last seconds.
#[derive(Default)]
pub struct Moved(VecDeque<(Instant, HashMap<Instance, Bytes>)>);
impl Moved {
    /// The bytes per second of those that moved any, over the last `span`: from one look to the next they would jump too much
    /// to be read. At first there is nothing to compare with.
    pub fn next(&mut self, now: Instant, span: Duration, all: HashMap<Instance, Bytes>) -> HashMap<Instance, [f32; 2]> {
        let ago = |t: &Instant| now.saturating_duration_since(*t);
        if self.0.back().is_some_and(|(t, _)| ago(t) > STALE) {
            self.clear();
        }
        while self.0.get(1).is_some_and(|(t, _)| ago(t) >= span) {
            self.0.pop_front();
        }
        let mut out = HashMap::new();
        if let Some((at, old)) = self.0.front() {
            let secs = ago(at).as_secs_f32().max(0.001);
            for (id, new) in &all {
                // One that has begun since did all of it since then.
                let was = old.get(id).copied().unwrap_or_default();
                let v = [0, 1].map(|i| new[i].saturating_sub(was[i]) as f32 / secs);
                if v != [0.0, 0.0] {
                    out.insert(*id, v);
                }
            }
        }
        self.0.push_back((now, all));
        out
    }
    pub fn clear(&mut self) {
        self.0 = VecDeque::new();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SPAN: Duration = Duration::from_millis(1900);
    fn seen<const N: usize>(all: [(u32, u64, Bytes); N]) -> HashMap<Instance, Bytes> {
        all.into_iter().map(|(pid, started, b)| (Instance { pid, started }, b)).collect()
    }
    #[test]
    fn only_what_came_since_counts() {
        let (t, mut m) = (Instant::now(), Moved::default());
        assert!(m.next(t, SPAN, seen([(1, 10, [500, 50]), (2, 10, [500, 0]), (4, 10, [9, 9])])).is_empty(), "nothing to compare with yet");
        let v = m.next(t + Duration::from_secs(1), SPAN, seen([(1, 10, [800, 60]), (2, 11, [80, 7]), (3, 12, [70, 0]), (4, 10, [9, 9])]));
        let of = |pid, started| v.get(&Instance { pid, started }).copied();
        assert_eq!(of(1, 10), Some([300.0, 10.0]));
        assert_eq!((of(2, 11), of(3, 12)), (Some([80.0, 7.0]), Some([70.0, 0.0])), "another process under the same number, and a new one");
        assert_eq!(v.len(), 3, "those that did nothing are left out");
    }
    #[test]
    fn it_is_a_mean_over_a_while() {
        let (t, mut m) = (Instant::now(), Moved::default());
        let mut at = |secs, bytes| m.next(t + Duration::from_secs(secs), SPAN, seen([(1, 1, [bytes, 0])])).into_values().next().map(|v| v[0]);
        assert_eq!([at(0, 0), at(1, 100), at(2, 100), at(3, 400)], [None, Some(100.0), Some(50.0), Some(150.0)]);
        assert_eq!(at(20, 900), None, "that was too long ago");
        assert_eq!(at(21, 910), Some(10.0));
    }
}
