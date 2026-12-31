//! Ground profile of the ramps.
//!
//! The ActionScript hit-tests four movie clips, `ramp1` to `ramp4`, whose shapes are not in the
//! source. This is how the profile was rebuilt; `tests/ramp_art.rs` measures the art again and
//! compares.
//!
//! **What the code fixes** (`main:263`, `main:318`, `main:931`)
//! - The clips stand on their bottom edges and overlap by 1.5 px. `ramp2` is a straight 45° slope
//!   (`y = top + (x - left)`), and `ramp3` sits lower by exactly `ramp2`'s width.
//! - The player starts at (0, 200), 300 px into `ramp1`.
//! - The sea is 150 px plus the ramp height upgrade below the top left corner of `ramp3`.
//! - Only `ramp2` changes with the stage.
//!
//! **Slope length.** `ramps/ramp-N-ft.png` is `gfxramp2`, which shares `ramp2`'s left edge. The
//! drawn widths are 87.1, 173.6, 277.9, 399.9 and 696.7 image px, a ratio of 1 : 2 : 3.2 : 4.6 : 8.
//! The unused reminder array `srl` (`main:39`) lists 250, 500, 750, 1250, 2000. The first, second
//! and last agree at 2.875 px per image px, which makes the other two 800 and 1150, so those have
//! moved since the reminder was written. All five images share that scale: the snow outline starts
//! with the same bumps at the same size, and each is as tall as the image box. The names (5 to
//! 50 ft) are 50 px per foot only for the first two and are otherwise just names.
//!
//! **The flat start and the run-out** (`ramp1`, `ramp3`, `ramp4`) have no art of their own, but
//! `stage-select/ramp-N-ft.png` draws the whole ramp from the side with clean edges. All five
//! drawings have the same corner, dip and lip at different zooms. Between the 5 and 10 ft
//! drawings the slope grows by 86.96 image px for 250 px of `ramp2`, which is again 2.875, and at
//! that scale the straight part of the 5 ft drawing is the expected 250 px once the joints are
//! placed where the curves begin. The tables below are those two drawings, sampled every 10 or
//! 20 px. The drawings differ from each other by under 3 px.
//!
//! **Not recoverable:** where `ramp3` ends and `ramp4` begins. It is put at the bottom of the
//! dip and has no effect on play.

use crate::{math::Vec2, stage::Stage};

/// Game pixels per pixel of the 1024 px ramp images.
const IMAGE_SCALE: f64 = 2.875;
const IMAGE_SIZE: f64 = 1024.0;
/// Image row where the 45° line enters the drawing. The snow is lumpy; this row centres its
/// outline on the line the player slides on.
const IMAGE_LINE_ROW: f64 = 94.8;
/// Image row of the drawing's lower edge.
const IMAGE_BOTTOM_ROW: f64 = 928.0;

/// How far the clips overlap (`main:263`).
const OVERLAP: f64 = 1.5;
/// Height of the flat top above the clips' lower edge (`main:932`).
const DEPTH: f64 = 4525.0;
const START: Vec2 = Vec2::new(-300.0, 200.0);

/// `ramp1` from its left edge, relative to the flat top. The last point is the joint.
const TOP: [(f64, f64); 13] = [
    (0.0, 0.0),
    (280.0, 0.0),
    (295.0, 0.5),
    (305.0, 1.3),
    (315.0, 1.9),
    (325.0, 2.4),
    (335.0, 3.2),
    (345.0, 5.3),
    (355.0, 8.9),
    (365.0, 14.0),
    (375.0, 20.9),
    (385.0, 30.0),
    (388.0, 33.0),
];

/// `ramp3` and `ramp4` from the joint with `ramp2`.
const RUN_OUT: [(f64, f64); 23] = [
    (0.0, 0.0),
    (15.6, 12.9),
    (35.6, 25.35),
    (55.6, 35.15),
    (75.6, 42.5),
    (95.6, 48.1),
    (115.6, 51.9),
    (135.6, 54.2),
    (155.6, 55.5),
    (DIP, 55.6),
    (175.6, 55.3),
    (195.6, 53.9),
    (215.6, 51.7),
    (235.6, 48.6),
    (255.6, 44.8),
    (275.6, 40.5),
    (295.6, 35.6),
    (315.6, 30.5),
    (335.6, 25.1),
    (355.6, 19.7),
    (375.6, 14.3),
    (395.6, 8.8),
    (RUN_OUT_WIDTH, 3.5),
];
const DIP: f64 = 162.6;
const RUN_OUT_WIDTH: f64 = 415.1;

fn sample(table: &[(f64, f64)], x: f64) -> f64 {
    let i = table
        .partition_point(|(knot, _)| *knot <= x)
        .clamp(1, table.len() - 1);
    let ((x0, y0), (x1, y1)) = (table[i - 1], table[i]);
    y0 + (y1 - y0) * (x - x0) / (x1 - x0)
}

/// One of the four pieces, in world pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub x: f64,
    pub width: f64,
}

impl Segment {
    pub fn right(&self) -> f64 {
        self.x + self.width
    }
}

/// Where to draw a square ramp image, in world pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImagePlacement {
    /// Path below `assets/`.
    pub path: &'static str,
    pub top_left: Vec2,
    /// Width and height of the whole image, transparent margin included.
    pub size: f64,
    /// World pixels per image pixel.
    pub scale: f64,
    /// Lower edge of the drawn ice. With high ramp upgrades the sea lies below this; the ice is
    /// meant to go on down ([`Ramp::bottom`]), and the original kept that gap off screen.
    pub drawn_bottom: f64,
}

/// The ramp of one stage. World coordinates: the player starts at (0, 200).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ramp {
    stage: Stage,
    segments: [Segment; 4],
}

impl Ramp {
    pub fn new(stage: Stage) -> Self {
        let joint = TOP[TOP.len() - 1].0;
        let ramp1 = Segment {
            x: START.x,
            width: joint + OVERLAP,
        };
        let ramp2 = Segment {
            x: ramp1.right() - OVERLAP,
            width: Self::slope_length(stage),
        };
        let ramp3 = Segment {
            x: ramp2.right() - OVERLAP,
            width: DIP + OVERLAP,
        };
        let ramp4 = Segment {
            x: ramp3.right() - OVERLAP,
            width: RUN_OUT_WIDTH - DIP,
        };
        Self {
            stage,
            segments: [ramp1, ramp2, ramp3, ramp4],
        }
    }

    /// Width, and drop, of the 45° part.
    pub fn slope_length(stage: Stage) -> f64 {
        [250.0, 500.0, 800.0, 1150.0, 2000.0][stage.index()]
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// Flat start, slope, dip and lip, left to right.
    pub fn segments(&self) -> [Segment; 4] {
        self.segments
    }

    /// Right edge of the lip. Distance is measured from here.
    pub fn end_x(&self) -> f64 {
        self.segments[3].right()
    }

    /// Height of the slope's upper end.
    pub fn slope_top(&self) -> f64 {
        START.y + TOP[TOP.len() - 1].1
    }

    fn run_out_top(&self) -> f64 {
        self.slope_top() + self.segments[1].width - OVERLAP
    }

    /// Lower edge of the ice under the dip and lip; deeper than the sea at every upgrade level.
    pub fn bottom(&self) -> f64 {
        START.y + DEPTH + self.segments[1].width - OVERLAP
    }

    /// Sea level for a ramp height upgrade in pixels (`main:940`).
    pub fn sea_y(&self, ramp_height: f64) -> f64 {
        self.run_out_top() + 150.0 + ramp_height
    }

    /// Index of the segment the original would test at `x` (`main:304`), or `None` past the lip.
    pub(crate) fn segment_at(&self, x: f64) -> Option<usize> {
        // Each piece gives way 1 px before its right edge.
        self.segments.iter().position(|s| x < s.right() - 1.0)
    }

    /// Ground height at `x`, or `None` beyond the lip.
    pub fn surface_y(&self, x: f64) -> Option<f64> {
        let index = self.segment_at(x)?;
        Some(match index {
            0 => START.y + sample(&TOP, x - self.segments[0].x),
            1 => self.slope_top() + (x - self.segments[1].x),
            _ => self.run_out_top() + sample(&RUN_OUT, x - self.segments[2].x),
        })
    }

    /// The surface as a line from left to right, for drawing the ice and snow.
    pub fn outline(&self) -> Vec<Vec2> {
        let run_out = Vec2::new(self.segments[2].x, self.run_out_top());
        let top = TOP.iter().map(|(x, y)| START + Vec2::new(*x, *y));
        let end = RUN_OUT.iter().map(|(x, y)| run_out + Vec2::new(*x, *y));
        top.chain(end).collect()
    }

    /// Placement of the original's slope drawing, one per stage. It is soft at this size:
    /// `art/ramps/slope.png` is the same slope redrawn sharp, and `top.png` and `run-out.png` are
    /// the other pieces. `art/index.json` gives their anchors on [`Ramp::outline`].
    pub fn image(&self) -> ImagePlacement {
        let slope = self.segments[1];
        let path = [
            "art/ramps/ramp-5-ft.png",
            "art/ramps/ramp-10-ft.png",
            "art/ramps/ramp-20-ft.png",
            "art/ramps/ramp-35-ft.png",
            "art/ramps/ramp-50-ft.png",
        ][self.stage.index()];
        let size = IMAGE_SIZE * IMAGE_SCALE;
        // The drawings are centred in their images.
        let top_left = Vec2::new(
            slope.x + (slope.width - size) / 2.0,
            self.slope_top() - IMAGE_LINE_ROW * IMAGE_SCALE,
        );
        ImagePlacement {
            path,
            top_left,
            size,
            scale: IMAGE_SCALE,
            drawn_bottom: top_left.y + IMAGE_BOTTOM_ROW * IMAGE_SCALE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_foot_ramp_by_hand() {
        let ramp = Ramp::new(Stage::Ft5);
        let [flat, slope, dip, lip] = ramp.segments();
        assert_eq!(flat.x, -300.0);
        // -300 + 388 = 88; 88 + 250 - 1.5 = 336.5; 336.5 + 415.1 = 751.6.
        assert_eq!(slope.x, 88.0);
        assert_eq!(dip.x, 336.5);
        assert!((lip.x - 499.1).abs() < 1e-9);
        assert!((ramp.end_x() - 751.6).abs() < 1e-9);
        assert_eq!(ramp.surface_y(0.0), Some(200.0 + 0.9));
        assert_eq!(ramp.surface_y(188.0), Some(333.0));
        // 233 + 248.5 = 481.5 at the joint, plus 150 and the first ramp height of 25.
        assert_eq!(ramp.sea_y(25.0), 656.5);
        assert_eq!(ramp.surface_y(751.0), None);
    }

    #[test]
    fn surface_has_no_steps_and_stays_clear_of_the_sea() {
        for stage in Stage::ALL {
            let ramp = Ramp::new(stage);
            let mut x = -299.0;
            let mut last = ramp.surface_y(x).unwrap();
            while let Some(y) = ramp.surface_y(x) {
                assert!((y - last).abs() <= 0.101, "{stage:?} jumps at {x}");
                assert!(y < ramp.sea_y(25.0) - 100.0);
                last = y;
                x += 0.1;
            }
            assert!(ramp.bottom() > ramp.sea_y(2000.0));
            let outline = ramp.outline();
            assert!((outline.last().unwrap().x - ramp.end_x()).abs() < 1e-9);
        }
    }
}
