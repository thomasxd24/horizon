use super::*;
use crate::mesher::ALL_VISIBLE;
use std::collections::HashMap;

const DOWN: u64 = 0;
const UP: u64 = 1;
const EAST: u64 = 5;
const NOON: [f32; 3] = [0.0, 1.0, 0.0];

fn joined(faces: &[u64]) -> u64 {
    faces
        .iter()
        .flat_map(|a| faces.iter().map(move |b| 1 << (a * 6 + b)))
        .fold(0, |graph, bit| graph | bit)
}

fn kept(
    listed: &[SectionKey],
    graphs: &[(SectionKey, u64)],
    toward: [f32; 3],
    drawn: impl Fn(SectionKey) -> bool,
) -> Vec<SectionKey> {
    let graphs: HashMap<_, _> = graphs.iter().copied().collect();
    let mut sections: Vec<_> = listed
        .iter()
        .map(|&key| Visible {
            distance: 0,
            key,
            slot: 0,
            origin: [0.0; 3],
        })
        .collect();
    LightReach::default().retain(
        &mut sections,
        toward,
        |key| graphs.get(&key).copied().unwrap_or(ALL_VISIBLE),
        drawn,
    );
    sections.iter().map(|s| s.key).collect()
}

/// Ground at 2, a closed layer at 1 and a cave at 0.
const COLUMN: [SectionKey; 3] = [(0, 2, 0), (0, 1, 0), (0, 0, 0)];

#[test]
fn a_cave_under_closed_ground_is_left_out() {
    let graphs = [((0, 2, 0), joined(&[UP])), ((0, 1, 0), 0)];
    assert_eq!(kept(&COLUMN, &graphs, NOON, |_| true), [(0, 2, 0)]);
}

#[test]
fn a_shaft_lets_the_light_into_the_cave() {
    let shaft = joined(&[UP, DOWN]);
    let graphs = [((0, 2, 0), shaft), ((0, 1, 0), shaft)];
    assert_eq!(kept(&COLUMN, &graphs, NOON, |_| true), COLUMN);
}

#[test]
fn a_section_not_meshed_yet_lets_the_light_through() {
    assert_eq!(kept(&COLUMN, &[], NOON, |_| true), COLUMN);
}

#[test]
fn ground_the_map_does_not_hold_shades_nothing() {
    // The closed layer between the two isn't listed: as solid rock has no quads, or because the
    // map leaves it out.
    let listed = [(0, 2, 0), (0, 0, 0)];
    let graphs = [((0, 2, 0), joined(&[UP])), ((0, 1, 0), 0)];
    assert_eq!(kept(&listed, &graphs, NOON, |_| true), [(0, 2, 0)]);
    assert_eq!(kept(&listed, &graphs, NOON, |k| k.1 != 1), listed);
}

#[test]
fn a_low_light_enters_a_cave_from_its_side() {
    // A cliff: the cave at (0, 0, 0) opens east, toward the light, into the air at (1, 0, 0).
    let listed = [(0, 1, 0), (0, 0, 0), (1, 1, 0)];
    let graphs = [((0, 1, 0), joined(&[UP])), ((0, 0, 0), joined(&[EAST]))];
    assert_eq!(kept(&listed, &graphs, [0.9, 0.4, 0.0], |_| true), listed);
    // With the light in the west, closed rock is in the way.
    let graphs = [((0, 1, 0), 0), ((0, 0, 0), joined(&[EAST]))];
    let behind = [(0, 1, 0), (0, 0, 0), (-1, 0, 0), (-1, 1, 0)];
    let walls = [((-1, 0, 0), 0), ((-1, 1, 0), 0)];
    let all: Vec<_> = graphs.into_iter().chain(walls).collect();
    assert_eq!(
        kept(&behind, &all, [-0.9, 0.4, 0.0], |_| true),
        [(0, 1, 0), (-1, 0, 0), (-1, 1, 0)]
    );
}

/// Against rays walked one by one through random sections: none may enter one that was dropped.
#[test]
fn no_ray_enters_a_dropped_section() {
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut random = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut dropped = 0;
    for _ in 0..200 {
        let mut listed = Vec::new();
        let mut graphs = HashMap::new();
        for x in 0..5 {
            for y in 0..5 {
                for z in 0..5 {
                    let faces: Vec<u64> = (0..6).filter(|_| random() % 5 < 2).collect();
                    graphs.insert((x, y, z), joined(&faces));
                    listed.push((x, y, z));
                }
            }
        }
        let toward: [f32; 3] = std::array::from_fn(|_| (random() % 2001) as f32 / 1000.0 - 1.0);
        let pairs: Vec<_> = graphs.iter().map(|(&k, &v)| (k, v)).collect();
        let kept = kept(&listed, &pairs, toward, |_| true);
        dropped += listed.len() - kept.len();
        for _ in 0..200 {
            // From a point inside, out toward the light, then back in along the same crossings.
            let from: [f32; 3] = std::array::from_fn(|_| (random() % 5000) as f32 / 1000.0);
            let mut crossings: Vec<(f32, usize)> = Vec::new();
            for axis in 0..3 {
                for plane in 0..=5 {
                    let t = (plane as f32 - from[axis]) / toward[axis];
                    if t.is_finite() && t > 0.0 {
                        crossings.push((t, axis));
                    }
                }
            }
            crossings.sort_by(|a, b| b.0.total_cmp(&a.0));
            let inside = |t: f32| -> Option<SectionKey> {
                let p: [f32; 3] = std::array::from_fn(|a| from[a] + toward[a] * t);
                p.iter()
                    .all(|v| (0.0..5.0).contains(v))
                    .then(|| (p[0] as i32, p[1] as i32, p[2] as i32))
            };
            let mut entry = None;
            for (n, &(t, axis)) in crossings.iter().enumerate() {
                let next = crossings.get(n + 1).map_or(0.0, |c| c.0);
                let low_face = [4, 0, 2][axis];
                let near = low_face + usize::from(toward[axis] > 0.0);
                let away = low_face + usize::from(toward[axis] <= 0.0);
                let before = crossings[..n].last().and_then(|c| inside((c.0 + t) / 2.0));
                if let (Some(key), Some(entry)) = (before, entry)
                    && graphs[&key] >> (entry * 6 + away) & 1 == 0
                {
                    break;
                }
                if let Some(key) = inside((t + next) / 2.0) {
                    assert!(kept.contains(&key), "{key:?} toward {toward:?}");
                    entry = Some(near);
                }
            }
        }
    }
    assert!(dropped > 1000, "{dropped} dropped");
}
