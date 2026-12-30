//! Colours for the parts of a whole: which one each part has, and how much is left over.

/// Which place among the colours each part has. It keeps it for as long as it is listed, wherever in the list that is, or the picture
/// would change its colours whenever two parts swap ranks.
#[derive(Clone, Debug, Default)]
pub struct Colours(Vec<Option<String>>);
impl Colours {
    pub fn list<'a>(&mut self, now: impl Iterator<Item = &'a str> + Clone) {
        for c in &mut self.0 {
            if !c.as_deref().is_some_and(|c| now.clone().any(|n| n == c)) {
                *c = None;
            }
        }
        for n in now {
            if self.of(n).is_none() {
                match self.0.iter_mut().find(|c| c.is_none()) {
                    Some(free) => *free = Some(n.into()),
                    None => self.0.push(Some(n.into())),
                }
            }
        }
    }
    pub fn of(&self, part: &str) -> Option<usize> {
        self.0.iter().position(|c| c.as_deref() == Some(part))
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// What of `whole` is in none of the parts. They are not measured at the same moment, so together they may seem to be more.
pub fn rest(whole: u64, parts: impl Iterator<Item = u64>) -> u64 {
    whole.saturating_sub(parts.sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_keeps_its_colour_when_the_order_changes() {
        let mut c = Colours::default();
        let of = |c: &Colours, s: &str| s.split(' ').map(|p| c.of(p)).collect::<Vec<_>>();
        c.list("a b c".split(' '));
        assert_eq!(of(&c, "a b c"), [Some(0), Some(1), Some(2)]);
        c.list("c a b".split(' '));
        assert_eq!(of(&c, "a b c"), [Some(0), Some(1), Some(2)]);
        c.list("c d b".split(' '));
        assert_eq!(of(&c, "a b c d"), [None, Some(1), Some(2), Some(0)], "a new one gets the colour that became free");
        c.clear();
        c.list("d".split(' '));
        assert_eq!(of(&c, "d b"), [Some(0), None]);
    }
    #[test]
    fn there_are_never_more_colours_than_parts() {
        let mut c = Colours::default();
        for i in 0..50 {
            let now: Vec<String> = (i..i + 6).map(|n| n.to_string()).collect();
            c.list(now.iter().map(|n| n.as_str()));
            assert!(now.iter().all(|n| c.of(n).is_some_and(|c| c < 6)));
        }
    }
    #[test]
    fn the_rest_is_never_negative() {
        assert_eq!(rest(10, [3, 4].into_iter()), 3);
        assert_eq!(rest(10, [6, 5].into_iter()), 0);
    }
}
