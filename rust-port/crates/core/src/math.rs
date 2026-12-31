/// A point or offset in Flash pixels, Y down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

impl std::ops::Add for Vec2 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

/// ActionScript's `Math.round`: halves go up, also below zero (`round(-0.5)` is 0).
pub fn round(value: f64) -> f64 {
    let rounded = (value + 0.5).floor();
    // Avoid -0.0, which would print as "-0".
    if rounded == 0.0 { 0.0 } else { rounded }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_halves_up_like_actionscript() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(-0.5).to_string(), "0");
        assert_eq!(round(1.4999), 1.0);
    }
}
