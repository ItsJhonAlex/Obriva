//! The three short animations of the Aro direction. State lives here so the
//! views only read a progress value between 0 and 1.

use std::time::{Duration, Instant};

use iced::Animation;
use iced::animation::Easing;
use taskflow_core::TareaId;

const RING_FILL: Duration = Duration::from_millis(180);
const CARD_SETTLE: Duration = Duration::from_millis(240);
const DIALOG_RISE: Duration = Duration::from_millis(140);

/// How far a dialog travels while it appears.
const DIALOG_OFFSET: f32 = 8.0;

pub struct Motion {
    reduced: bool,
    now: Instant,
    rings: Vec<(TareaId, Animation<bool>)>,
    settled: Option<(TareaId, Animation<bool>)>,
    dialog: Option<Animation<bool>>,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            reduced: false,
            now: Instant::now(),
            rings: Vec::new(),
            settled: None,
            dialog: None,
        }
    }
}

fn play(duration: Duration, now: Instant) -> Animation<bool> {
    Animation::new(false)
        .duration(duration)
        .easing(Easing::EaseOutCubic)
        .go(true, now)
}

fn progress(animation: &Animation<bool>, now: Instant) -> f32 {
    animation.interpolate(0.0, 1.0, now)
}

impl Motion {
    /// Follows the Windows "animation effects" preference. Turning animations
    /// off also finishes the ones in flight.
    pub fn set_reduced(&mut self, reduced: bool) {
        self.reduced = reduced;
        if reduced {
            self.rings.clear();
            self.settled = None;
            self.dialog = None;
        }
    }

    /// A task has just been completed.
    pub fn complete(&mut self, id: TareaId, now: Instant) {
        if self.reduced {
            return;
        }
        self.now = now;
        self.rings.retain(|(other, _)| *other != id);
        self.rings.push((id, play(RING_FILL, now)));
    }

    /// A card has just been dropped in another column.
    pub fn settle(&mut self, id: TareaId, now: Instant) {
        if self.reduced {
            return;
        }
        self.now = now;
        self.settled = Some((id, play(CARD_SETTLE, now)));
    }

    /// A dialog has just opened.
    pub fn open_dialog(&mut self, now: Instant) {
        if self.reduced {
            return;
        }
        self.now = now;
        self.dialog = Some(play(DIALOG_RISE, now));
    }

    /// Advances to a new frame and forgets finished animations.
    pub fn tick(&mut self, now: Instant) {
        self.now = now;
        self.rings
            .retain(|(_, animation)| animation.is_animating(now));
        if let Some((_, animation)) = &self.settled
            && !animation.is_animating(now)
        {
            self.settled = None;
        }
        if let Some(animation) = &self.dialog
            && !animation.is_animating(now)
        {
            self.dialog = None;
        }
    }

    /// True while frames are needed.
    pub fn is_active(&self) -> bool {
        !self.rings.is_empty() || self.settled.is_some() || self.dialog.is_some()
    }

    pub fn is_completing(&self, id: TareaId) -> bool {
        self.rings.iter().any(|(other, _)| *other == id)
    }

    /// How full the ring of a task is: 0 while pending, 1 when done.
    pub fn ring_fill(&self, id: TareaId, done: bool) -> f32 {
        if !done {
            return 0.0;
        }
        self.rings
            .iter()
            .find(|(other, _)| *other == id)
            .map_or(1.0, |(_, animation)| progress(animation, self.now))
    }

    /// Accent tint left on a dropped card: 1 right after the drop, 0 at rest.
    pub fn settle_tint(&self, id: TareaId) -> f32 {
        match &self.settled {
            Some((other, animation)) if *other == id => 1.0 - progress(animation, self.now),
            _ => 0.0,
        }
    }

    /// Visibility of the scrim, from 0 to 1.
    pub fn dialog_visibility(&self) -> f32 {
        self.dialog
            .as_ref()
            .map_or(1.0, |animation| progress(animation, self.now))
    }

    /// Distance in pixels still left for the dialog to rise.
    pub fn dialog_offset(&self) -> f32 {
        DIALOG_OFFSET * (1.0 - self.dialog_visibility())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskflow_core::Workspace;

    fn two_tasks() -> (TareaId, TareaId) {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let proyecto = workspace.create_proyecto(entorno, "Obriva").unwrap();
        (
            workspace.create_tarea(proyecto, "One").unwrap(),
            workspace.create_tarea(proyecto, "Two").unwrap(),
        )
    }

    #[test]
    fn nothing_asks_for_frames_at_rest() {
        let motion = Motion::default();
        let (id, _) = two_tasks();
        assert!(!motion.is_active());
        assert_eq!(motion.ring_fill(id, true), 1.0);
        assert_eq!(motion.ring_fill(id, false), 0.0);
        assert_eq!(motion.settle_tint(id), 0.0);
        assert_eq!(motion.dialog_visibility(), 1.0);
        assert_eq!(motion.dialog_offset(), 0.0);
    }

    #[test]
    fn ring_fills_only_for_the_completed_task_and_then_stops() {
        let (id, other) = two_tasks();
        let start = Instant::now();
        let mut motion = Motion::default();
        motion.complete(id, start);
        assert!(motion.is_completing(id));
        assert!(motion.ring_fill(id, true) < 0.05);
        assert_eq!(motion.ring_fill(other, true), 1.0);

        motion.tick(start + RING_FILL / 2);
        let half = motion.ring_fill(id, true);
        assert!(half > 0.1 && half < 1.0, "{half}");
        assert_eq!(motion.ring_fill(id, false), 0.0, "undo empties it at once");

        motion.tick(start + RING_FILL * 2);
        assert!(!motion.is_active());
        assert_eq!(motion.ring_fill(id, true), 1.0);
    }

    #[test]
    fn dropped_card_loses_its_tint() {
        let (id, other) = two_tasks();
        let start = Instant::now();
        let mut motion = Motion::default();
        motion.settle(id, start);
        assert!(motion.settle_tint(id) > 0.95);
        assert_eq!(motion.settle_tint(other), 0.0);
        motion.tick(start + CARD_SETTLE * 2);
        assert_eq!(motion.settle_tint(id), 0.0);
        assert!(!motion.is_active());
    }

    #[test]
    fn dialog_rises_to_its_place() {
        let start = Instant::now();
        let mut motion = Motion::default();
        motion.open_dialog(start);
        assert!(motion.dialog_visibility() < 0.05);
        assert!(motion.dialog_offset() > DIALOG_OFFSET * 0.9);
        motion.tick(start + DIALOG_RISE * 2);
        assert_eq!(motion.dialog_offset(), 0.0);
        assert!(!motion.is_active());
    }

    #[test]
    fn reduced_motion_is_instant() {
        let (id, _) = two_tasks();
        let now = Instant::now();
        let mut motion = Motion::default();
        motion.open_dialog(now);
        motion.set_reduced(true);
        assert!(!motion.is_active());

        motion.complete(id, now);
        motion.settle(id, now);
        motion.open_dialog(now);
        assert!(!motion.is_active());
        assert_eq!(motion.ring_fill(id, true), 1.0);
        assert_eq!(motion.dialog_visibility(), 1.0);
    }
}
