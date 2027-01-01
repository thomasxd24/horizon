//! Which sections a shadow map's light can reach.
//!
//! The light's rays are parallel, so each goes on through a section in the same three directions
//! at most: one sweep over the sections, those nearest the light first, follows all of them
//! through the faces each section's VisGraph connects. A section no ray enters lies behind
//! opaque blocks everywhere. Those are nearer the light and win the depth test, so leaving the
//! section out of the map changes none of its texels.

use super::SectionKey;
use super::resident::Visible;

/// Every face of a section, as bits in the VisGraph's order: down, up, north, south, west, east.
const ALL: u8 = 0b11_1111;
/// The most cells swept: view distance 64 in a world 24 sections tall. Past it all are drawn.
const MAX_CELLS: usize = 129 * 129 * 24;

#[derive(Default)]
pub(super) struct LightReach {
    listed: Vec<bool>,
    /// The faces of each cell the light touches from inside it.
    lit: Vec<u8>,
    entered: Vec<bool>,
}

impl LightReach {
    /// Drops from `sections` those the light cannot reach. `toward` is the direction toward the
    /// light, `connects` a section's VisGraph, and `drawn` whether the map holds the terrain of
    /// a section that isn't listed: what lies outside the map shades nothing in it, so the
    /// light comes in through it.
    pub(super) fn retain(
        &mut self,
        sections: &mut Vec<Visible>,
        toward: [f32; 3],
        connects: impl Fn(SectionKey) -> u64,
        drawn: impl Fn(SectionKey) -> bool,
    ) {
        let Some(first) = sections.first().map(|s| [s.key.0, s.key.1, s.key.2]) else {
            return;
        };
        let (mut low, mut high) = (first, first);
        for s in sections.iter() {
            for (axis, at) in [s.key.0, s.key.1, s.key.2].into_iter().enumerate() {
                low[axis] = low[axis].min(at);
                high[axis] = high[axis].max(at);
            }
        }
        let size: [usize; 3] = std::array::from_fn(|a| (high[a] - low[a] + 1) as usize);
        let cells = size.iter().fold(1usize, |n, &s| n.saturating_mul(s));
        if cells > MAX_CELLS {
            return;
        }
        let stride = [1, size[0] * size[2], size[0]];
        let index = |key: SectionKey| {
            (key.0 - low[0]) as usize
                + (key.1 - low[1]) as usize * stride[1]
                + (key.2 - low[2]) as usize * stride[2]
        };
        self.listed.clear();
        self.listed.resize(cells, false);
        self.lit.clear();
        self.lit.resize(cells, 0);
        self.entered.clear();
        self.entered.resize(cells, false);
        for s in sections.iter() {
            self.listed[index(s.key)] = true;
        }
        // The `k`th place along an axis, those nearest the light first.
        let place = |axis: usize, k: usize| {
            if toward[axis] > 0.0 {
                size[axis] - 1 - k
            } else {
                k
            }
        };
        // Each axis's face turned toward the light and the one turned away.
        let faces: [(usize, usize); 3] = std::array::from_fn(|axis| {
            let low_face = [4, 0, 2][axis];
            if toward[axis] > 0.0 {
                (low_face + 1, low_face)
            } else {
                (low_face, low_face + 1)
            }
        });
        for ky in 0..size[1] {
            for kz in 0..size[2] {
                for kx in 0..size[0] {
                    let at = [place(0, kx), place(1, ky), place(2, kz)];
                    let i = at[0] + at[1] * stride[1] + at[2] * stride[2];
                    let key = (
                        low[0] + at[0] as i32,
                        low[1] + at[1] as i32,
                        low[2] + at[2] as i32,
                    );
                    if !self.listed[i] && !drawn(key) {
                        self.lit[i] = ALL;
                        continue;
                    }
                    let mut enters = 0u8;
                    for (axis, k) in [kx, ky, kz].into_iter().enumerate() {
                        if toward[axis] == 0.0 {
                            continue;
                        }
                        let (near, away) = faces[axis];
                        let open = k == 0 || {
                            let next = if toward[axis] > 0.0 {
                                i + stride[axis]
                            } else {
                                i - stride[axis]
                            };
                            self.lit[next] & 1 << away != 0
                        };
                        enters |= u8::from(open) << near;
                    }
                    if enters == 0 {
                        continue;
                    }
                    self.entered[i] = true;
                    let graph = connects(key);
                    self.lit[i] = (0..6)
                        .filter(|face| enters & 1 << face != 0)
                        .fold(0, |lit, face| lit | (graph >> (face * 6)) as u8 & ALL);
                }
            }
        }
        // A model may reach out of its section a little (or a pack may sway it): a section stays
        // where the light touches any of its sides from the section beyond.
        sections.retain(|s| {
            let i = index(s.key);
            let at = [s.key.0, s.key.1, s.key.2];
            self.entered[i]
                || (0..3).any(|axis| {
                    let low_face = [4, 0, 2][axis];
                    (at[axis] > low[axis] && self.lit[i - stride[axis]] & 1 << (low_face + 1) != 0)
                        || (at[axis] < high[axis]
                            && self.lit[i + stride[axis]] & 1 << low_face != 0)
                })
        });
    }
}

#[cfg(test)]
#[path = "shadow_light_tests.rs"]
mod tests;
