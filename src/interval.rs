//! A closed range of real numbers (book §6.8).

/// A closed range of real numbers `[min, max]`.
///
/// Used for valid ray distances (`t`) when testing hits, and for clamping
/// color values before writing them out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    pub min: f32,
    pub max: f32,
}

impl Interval {
    /// Contains nothing (min > max).
    pub const EMPTY: Interval = Interval::new(f32::INFINITY, f32::NEG_INFINITY);
    /// Contains every number.
    pub const UNIVERSE: Interval = Interval::new(f32::NEG_INFINITY, f32::INFINITY);

    pub const fn new(min: f32, max: f32) -> Self {
        Self { min, max }
    }

    pub fn size(&self) -> f32 {
        self.max - self.min
    }

    /// `min <= x <= max`
    pub fn contains(&self, x: f32) -> bool {
        self.min <= x && x <= self.max
    }

    /// `min < x < max`
    pub fn surrounds(&self, x: f32) -> bool {
        self.min < x && x < self.max
    }

    pub fn clamp(&self, x: f32) -> f32 {
        x.clamp(self.min, self.max)
    }
}

impl Default for Interval {
    /// The book's default-constructed interval is empty.
    fn default() -> Self {
        Self::EMPTY
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_vs_surrounds() {
        let i = Interval::new(0.0, 1.0);
        assert!(i.contains(0.0) && i.contains(1.0));
        assert!(!i.surrounds(0.0) && !i.surrounds(1.0));
        assert!(i.surrounds(0.5));
        assert_eq!(i.size(), 1.0);
    }

    #[test]
    fn empty_and_universe() {
        assert!(!Interval::EMPTY.contains(0.0));
        assert!(Interval::UNIVERSE.surrounds(1e30));
    }

    #[test]
    fn clamp() {
        let i = Interval::new(0.0, 0.999);
        assert_eq!(i.clamp(-1.0), 0.0);
        assert_eq!(i.clamp(2.0), 0.999);
        assert_eq!(i.clamp(0.5), 0.5);
    }
}
