use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quality {
    Low,
    Medium,
    #[default]
    High,
}

impl Quality {
    /// The options button steps low, medium, high and back to low.
    pub fn next(self) -> Self {
        match self {
            Self::Low => Self::Medium,
            Self::Medium => Self::High,
            Self::High => Self::Low,
        }
    }
}

/// The options menu. Kept apart from [`SaveGame`](crate::SaveGame): clearing progress leaves it
/// alone. The original never stored it, so every visit began from these defaults (`main:33`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub quality: Quality,
    pub skip_cutscenes: bool,
    pub show_controls: bool,
    pub mute: bool,
    /// New versions install themselves. Not in the original, which was a web page.
    pub auto_update: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            quality: Quality::High,
            skip_cutscenes: false,
            show_controls: true,
            mute: false,
            auto_update: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quality_cycles_from_high() {
        let first = Options::default().quality.next();
        assert_eq!(first, Quality::Low);
        assert_eq!(first.next().next(), Quality::High);
    }
}
