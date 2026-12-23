//! No flashing.
//!
//! Fast flashing of a large area can cause seizures. The usual limit is three
//! flashes in any second (one flash is a change of brightness and back) over a
//! quarter of the view. A picture that would go over it isn't shown: the one
//! before stays until enough time has passed.

use crate::raster::Raster;

/// Blocks of 32 dots across, and this many down the picture.
const DOWN: usize = 16;
/// Changes of brightness in a second that are fine: three there and back.
const MOST: usize = 6;
/// A second, and a quarter more: a picture can reach the screen late, and the
/// next one on time, so what was spread over more than a second may not be.
const WINDOW_MS: u64 = 1250;

#[derive(Clone, Copy, Default)]
struct Block {
    /// The brightest or darkest it has been since it last turned, in 1/256.
    peak: u32,
    rising: bool,
    /// When it turned, latest first.
    turned: [u64; MOST + 1],
}

#[derive(Default)]
pub struct Calm {
    blocks: Vec<Block>,
}

impl Calm {
    /// May this picture be shown at this time? If the answer is yes it counts
    /// as shown.
    pub fn allow(&mut self, picture: &Raster, now_ms: u64) -> bool {
        // Times start one window in, so that 0 is long ago.
        let now = now_ms + WINDOW_MS;
        let dark = picture.darkness(DOWN);
        if self.blocks.len() != dark.len() {
            self.blocks = dark.iter().map(|&peak| Block { peak, rising: peak >= 25, ..Block::default() }).collect();
            return true;
        }
        let turns = |b: &Block, d: u32| if b.rising { b.peak >= d + 25 } else { d >= b.peak + 25 };
        let due = |(b, &d): &(&Block, &u32)| b.turned[MOST - turns(b, d) as usize] + WINDOW_MS > now;
        let many = self.blocks.iter().zip(&dark).filter(due).count();
        // A quarter is the limit; a fifth leaves room for what lies between blocks.
        if many * 5 >= self.blocks.len() {
            return false;
        }
        for (b, d) in self.blocks.iter_mut().zip(dark) {
            if turns(b, d) {
                b.turned.copy_within(..MOST, 1);
                b.turned[0] = now;
                b.rising = !b.rising;
                b.peak = d;
            } else if (d > b.peak) == b.rising {
                b.peak = d;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stripes(dark: bool, part: usize) -> Raster {
        let mut r = Raster::new(336, 503);
        if dark {
            let (w, h) = (336 * 16, (503 / part * 16) as i32);
            r.shape(&[(0, 0), (w, 0), (w, h), (0, h)]);
            r.fill();
        }
        r
    }

    /// Black and white in turn, every `ms`, for ten seconds: how many got through.
    fn shown(ms: u64, part: usize) -> u64 {
        let mut c = Calm::default();
        (0..10_000 / ms).map(|i| c.allow(&stripes(i % 2 == 0, part), i * ms) as u64).sum()
    }

    #[test]
    fn flashing_is_held_back() {
        let mut c = Calm::default();
        let (mut changes, mut last) = (Vec::new(), None);
        for i in 0..200u64 {
            let dark = i % 2 == 0;
            if c.allow(&stripes(dark, 1), i * 50) && last != Some(dark) {
                changes.push(i * 50);
                last = Some(dark);
            }
        }
        let most = changes.iter().map(|&t| changes.iter().filter(|&&u| u >= t && u < t + 1000).count()).max();
        assert!(most <= Some(MOST + 1) && changes.len() > 30, "{most:?} in a second, {} in all", changes.len());
    }

    /// Each picture may reach the screen up to a quarter of a second late.
    #[test]
    fn late_pictures_do_not_add_up_to_a_flash() {
        for step in [20, 50, 90, 130, 170] {
            let mut c = Calm::default();
            let (mut seen, mut last, mut x) = (Vec::<u64>::new(), None, 7u64);
            for i in 0..2_000 {
                let (dark, at) = (i % 2 == 0, i * step);
                if c.allow(&stripes(dark, 1), at) && last != Some(dark) {
                    x = x * 1_103_515_245 % 2_147_483_647;
                    let due = at + x % 250;
                    seen.push(seen.last().map_or(due, |&l| due.max(l)));
                    last = Some(dark);
                }
            }
            // The first picture is no change.
            let most = seen[1..].iter().map(|&t| seen[1..].iter().filter(|&&u| u >= t && u < t + 1000).count()).max();
            assert!(most <= Some(MOST), "{step}: {most:?}");
        }
    }

    #[test]
    fn slow_changes_and_small_ones_are_left_alone() {
        assert_eq!(shown(250, 1), 40);
        assert_eq!(shown(50, 8), 200);
    }
}
