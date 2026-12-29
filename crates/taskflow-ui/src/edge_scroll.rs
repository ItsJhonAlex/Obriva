//! Scrolling a list while something is dragged near its edges.

/// Distance from the edge where scrolling starts.
const EDGE: f32 = 56.0;
/// Speed at the very edge, in pixels per second.
const MAX_SPEED: f32 = 900.0;

/// Speed for a pointer at `position` over an area from `start` to `end`:
/// negative toward the start, positive toward the end, zero in the middle.
/// Past an edge it stays at full speed.
pub fn speed(position: f32, start: f32, end: f32) -> f32 {
    let length = end - start;
    if length <= 0.0 {
        return 0.0;
    }
    // Small areas keep a calm zone in the middle.
    let edge = EDGE.min(length / 3.0);
    let before = ((start + edge - position) / edge).clamp(0.0, 1.0);
    let after = ((position - (end - edge)) / edge).clamp(0.0, 1.0);
    (after - before) * MAX_SPEED
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speeds_up_toward_the_edges_and_rests_in_the_middle() {
        assert_eq!(speed(300.0, 100.0, 500.0), 0.0);
        assert_eq!(speed(500.0, 100.0, 500.0), MAX_SPEED);
        assert_eq!(speed(900.0, 100.0, 500.0), MAX_SPEED);
        assert_eq!(speed(20.0, 100.0, 500.0), -MAX_SPEED);
        let near = speed(480.0, 100.0, 500.0);
        assert!(near > 0.0 && near < MAX_SPEED);
        assert!(speed(130.0, 100.0, 500.0) < 0.0);
    }

    #[test]
    fn small_areas_still_have_a_calm_middle() {
        assert_eq!(speed(130.0, 100.0, 160.0), 0.0);
        assert_eq!(speed(10.0, 50.0, 50.0), 0.0);
    }
}
