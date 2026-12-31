//! The motion of a section of the market that opens or folds, the lift of the mock-up: its title goes
//! to its place, the rows of the section left fold away, and those of the one opened rise after the
//! title. Its moments are computed here, from the time since the click; the list draws them.

use egui::lerp;

use super::theme::motion;

/// How far under its place a row starts.
const RISE: f32 = 60.0;

/// A moment of the motion.
#[derive(Debug, Clone, Copy)]
pub struct SectionMotion {
    /// The time since the click, in seconds.
    since: f32,
}

/// A row on its way to its place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RisingRow {
    pub opacity: f32,
    /// How far under its place it is.
    pub under: f32,
}

impl RisingRow {
    /// A row at its place.
    pub const ARRIVED: Self = Self {
        opacity: 1.0,
        under: 0.0,
    };
}

impl SectionMotion {
    /// The moment `since` seconds after the click.
    #[must_use]
    pub fn new(since: f32) -> Self {
        Self { since }
    }

    /// Whether everything is at its place.
    #[must_use]
    pub fn is_over(self) -> bool {
        self.since >= motion::SECTION
    }

    /// Where the title is on its way from the place `from` to the place `to`.
    #[must_use]
    pub fn title(self, from: f32, to: f32) -> f32 {
        lerp(
            from..=to,
            motion::eased_out(self.since, motion::SECTION_TITLE),
        )
    }

    /// What shows of the `height` of the rows of the section left.
    #[must_use]
    pub fn folded(self, height: f32) -> f32 {
        height * (1.0 - motion::eased_out(self.since, motion::OPEN))
    }

    /// What shows of the `height` of the rows of the section opened.
    #[must_use]
    pub fn unrolled(self, height: f32) -> f32 {
        height * motion::eased_out(self.since, motion::SECTION_ROOM)
    }

    /// The row at `place`, from 0, the list having room for the first `rows_in_view`: each one starts
    /// a little after the one before it, the last one in view early enough to arrive in time.
    #[must_use]
    pub fn row(self, place: usize, rows_in_view: f32) -> RisingRow {
        #[expect(clippy::cast_precision_loss, reason = "the currencies of a category")]
        let place = place as f32;
        let latest = motion::SECTION - motion::SECTION_ROW;
        let step = motion::SECTION_ROW_STEP.min(latest / rows_in_view.max(1.0));
        let risen = motion::eased_out(self.since - step * place, motion::SECTION_ROW);
        RisingRow {
            opacity: risen,
            under: RISE * (1.0 - risen),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(one: f32, other: f32) {
        assert!((one - other).abs() < 0.01, "{one} and {other}");
    }

    #[test]
    fn at_the_click_nothing_has_moved_yet() {
        let click = SectionMotion::new(0.0);

        assert!(!click.is_over());
        assert_close(click.title(300.0, 0.0), 300.0);
        assert_close(click.folded(500.0), 500.0);
        assert_close(click.unrolled(500.0), 0.0);
        let first = click.row(0, 10.0);
        assert_close(first.opacity, 0.0);
        assert_close(first.under, 60.0);
    }

    /// The section left is gone first, then the room of the rows is there, then the title.
    #[test]
    fn each_part_arrives_in_its_turn() {
        let left_gone = SectionMotion::new(0.15);
        assert_close(left_gone.folded(500.0), 0.0);
        assert!(left_gone.unrolled(500.0) < 500.0);

        let unrolled = SectionMotion::new(0.26);
        assert_close(unrolled.unrolled(500.0), 500.0);
        assert!(unrolled.title(300.0, 0.0) > 0.0);

        let title_there = SectionMotion::new(0.32);
        assert_close(title_there.title(300.0, 0.0), 0.0);
        assert!(!title_there.is_over());
    }

    /// Half its way in time, it has gone seven eighths of it.
    #[test]
    fn it_starts_fast_and_slows_down_at_its_end() {
        assert_close(SectionMotion::new(0.16).title(800.0, 0.0), 100.0);
        assert_close(SectionMotion::new(0.14).row(0, 10.0).opacity, 0.875);
    }

    #[test]
    fn the_rows_arrive_one_after_the_other_the_last_one_in_time_however_many_they_are() {
        for (count, rows_in_view) in [(1, 1.0), (3, 3.0), (11, 11.0), (12, 12.0), (40, 40.0)] {
            let halfway = SectionMotion::new(0.23);
            let rows: Vec<f32> = (0..count)
                .map(|row| halfway.row(row, rows_in_view).under)
                .collect();
            assert!(rows.is_sorted(), "{count}: {rows:?}");

            let end = SectionMotion::new(0.46);
            assert!(end.is_over());
            assert_close(end.row(count - 1, rows_in_view).opacity, 1.0);
            assert_close(end.row(count - 1, rows_in_view).under, 0.0);
        }
        // Few rows don't wait longer than the eye needs to tell them apart.
        let second = SectionMotion::new(0.016 + 0.14).row(1, 3.0);
        assert_close(second.opacity, 0.875);
    }
}
