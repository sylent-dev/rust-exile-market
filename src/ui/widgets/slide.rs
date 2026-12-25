//! The slide of the mark of the choice shown among several side by side, at a click on another
//! one: the white pill of two pills joined ([`super::segmented()`]), the mark under a tab
//! ([`super::tabs()`]).

use egui::{Id, Ui};

use crate::ui::theme::motion;

/// Where the mark of `id` stands at this frame: at the place of the choice `chosen`, counted
/// from 0 at the first one, or on its way there, between two places. It slides for
/// [`motion::SLIDE`] from where it stands, even in the middle of a slide, and is placed at once
/// the first time `id` is drawn.
pub(super) fn mark_place(ui: &Ui, id: Id, chosen: usize) -> f32 {
    let now = ui.input(|input| input.time);
    let slide = ui.data_mut(|data| {
        let slide = data.get_temp_mut_or_insert_with(id, || Slide::placed(chosen));
        *slide = slide.toward(chosen, now);
        *slide
    });
    if slide.is_sliding(now) {
        ui.ctx().request_repaint();
    }
    slide.at(now)
}

/// The slide of a mark, kept from one frame to the next.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Slide {
    /// Where it started: the place of a choice, or between two.
    from: f32,
    /// The choice it goes to.
    to: usize,
    /// When it started, in seconds of `egui::InputState::time`; minus infinity for a mark placed
    /// at once.
    start: f64,
}

impl Slide {
    /// The mark placed at once on `choice`.
    fn placed(choice: usize) -> Self {
        Self {
            from: place(choice),
            to: choice,
            start: f64::NEG_INFINITY,
        }
    }

    /// The slide toward `choice` at `now`: the same one when it already goes there, else a new
    /// one from where the mark stands.
    fn toward(self, choice: usize, now: f64) -> Self {
        if self.to == choice {
            self
        } else {
            Self {
                from: self.at(now),
                to: choice,
                start: now,
            }
        }
    }

    /// Where the mark stands at `now`.
    fn at(self, now: f64) -> f32 {
        // Any duration, infinite for a mark placed at once: clamped after, so no precision
        // lost that matters.
        #[expect(clippy::cast_possible_truncation)]
        let elapsed = (now - self.start) as f32;
        slide_at(self.from, place(self.to), elapsed / motion::SLIDE)
    }

    /// Whether it is still on its way at `now`, told by the time: never for a mark placed at
    /// once.
    fn is_sliding(self, now: f64) -> bool {
        now - self.start < f64::from(motion::SLIDE)
    }
}

/// The place of the choice `index`, counted from 0 at the first one.
#[expect(
    clippy::cast_precision_loss,
    reason = "the few choices of a row, far under what an f32 holds"
)]
fn place(index: usize) -> f32 {
    index as f32
}

/// Where a slide from `from` to `to` stands after `progress` of its time (0 to 1, clamped), slowing
/// down at its end.
fn slide_at(from: f32, to: f32, progress: f32) -> f32 {
    from + (to - from) * motion::slowing(progress.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mark_is_placed_at_once_the_first_time() {
        let placed = Slide::placed(1);

        assert!((placed.at(0.0) - 1.0).abs() < f32::EPSILON);
        assert!(!placed.is_sliding(0.0));
    }

    #[test]
    fn the_same_target_keeps_the_slide() {
        let going = Slide::placed(0).toward(1, 10.0);

        assert_eq!(going.toward(1, 10.1), going, "a frame drawn again");
        assert!(going.is_sliding(10.1));
        assert!(!going.is_sliding(10.3), "over after its time");
    }

    #[test]
    fn a_slide_turned_back_starts_from_where_the_mark_stands() {
        let going = Slide::placed(0).toward(1, 10.0);
        let midway = going.at(10.066);
        let back = going.toward(0, 10.066);

        assert!(midway > 0.5 && midway < 1.0, "{midway}");
        assert!((back.at(10.066) - midway).abs() < f32::EPSILON, "no jump");
        assert!(back.at(10.1) < midway, "on its way back");
        assert!(back.at(11.0).abs() < f32::EPSILON, "arrived");
    }

    #[test]
    fn a_slide_goes_past_the_choices_between_two_far_ones() {
        let going = Slide::placed(0).toward(2, 10.0);

        assert!(going.at(10.01) < 1.0);
        assert!(going.at(10.1) > 1.0);
        assert!((going.at(11.0) - 2.0).abs() < f32::EPSILON, "arrived");
    }

    #[test]
    fn a_slide_ends_on_its_target() {
        assert!((slide_at(0.3, 1.0, 1.0) - 1.0).abs() < f32::EPSILON);
        assert!(
            (slide_at(0.3, 1.0, 7.0) - 1.0).abs() < f32::EPSILON,
            "past its time"
        );
        assert!((slide_at(0.3, 1.0, 0.0) - 0.3).abs() < f32::EPSILON);
    }
}
