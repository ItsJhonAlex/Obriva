//! Geometry of the Aro ring: the shape Obriva uses for pending, in-progress
//! and completed work.

/// Stroke of the ring at 100 % text size.
pub const RING_STROKE: f32 = 1.5;

/// Gap between the ring stroke and a full centre dot.
const RING_GAP: f32 = 2.0;

/// Largest centre dot that still reads as "in progress" inside a ring.
pub fn inner_diameter(outer: f32) -> f32 {
    (outer - 2.0 * (RING_STROKE + RING_GAP)).max(0.0)
}

/// Diameter of the centre dot. Its *area* is proportional to `done / total`,
/// so half of the subtasks looks like half of the disc.
pub fn progress_diameter(inner: f32, done: usize, total: usize) -> f32 {
    if total == 0 || done == 0 {
        return 0.0;
    }
    let ratio = done.min(total) as f32 / total as f32;
    inner * ratio.sqrt()
}

/// Diameter of the disc while a task is being completed: grows from the
/// current dot to the whole ring as `t` goes from 0 to 1.
pub fn fill_diameter(dot: f32, outer: f32, t: f32) -> f32 {
    dot + (outer - dot) * t.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.001
    }

    #[test]
    fn dot_area_matches_subtask_progress() {
        let inner = 10.0;
        let half = progress_diameter(inner, 2, 4);
        let area_ratio = (half * half) / (inner * inner);
        assert!(close(area_ratio, 0.5));
        assert!(close(progress_diameter(inner, 1, 4), 5.0));
        assert!(close(progress_diameter(inner, 4, 4), inner));
    }

    #[test]
    fn dot_is_empty_without_progress_and_never_overflows() {
        assert_eq!(progress_diameter(10.0, 0, 5), 0.0);
        assert_eq!(progress_diameter(10.0, 0, 0), 0.0);
        assert_eq!(progress_diameter(10.0, 3, 0), 0.0);
        assert!(close(progress_diameter(10.0, 9, 3), 10.0));
    }

    #[test]
    fn dot_grows_with_every_finished_subtask() {
        let sizes: Vec<f32> = (0..=5).map(|n| progress_diameter(12.0, n, 5)).collect();
        assert!(sizes.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn filling_starts_at_the_dot_and_ends_at_the_ring() {
        assert!(close(fill_diameter(4.0, 18.0, 0.0), 4.0));
        assert!(close(fill_diameter(4.0, 18.0, 1.0), 18.0));
        assert!(close(fill_diameter(4.0, 18.0, 0.5), 11.0));
        assert!(close(fill_diameter(4.0, 18.0, 7.0), 18.0));
        assert!(close(fill_diameter(4.0, 18.0, -1.0), 4.0));
    }

    #[test]
    fn inner_dot_leaves_room_for_the_stroke() {
        assert!(inner_diameter(18.0) < 18.0 - 2.0 * RING_STROKE);
        assert_eq!(inner_diameter(3.0), 0.0);
    }
}
