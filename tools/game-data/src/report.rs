//! What the generator leaves out or finds odd, written next to the data it generates
//! (`report.md`): after a patch of the game, a diff of this file shows what appeared and what
//! went, instead of lines on the standard output that nobody keeps.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Display, Write};

/// The notes of a run, by section, each section sorted.
#[derive(Default)]
pub struct Report {
    sections: BTreeMap<&'static str, BTreeSet<String>>,
}

impl Report {
    /// Adds `note` to `section`, and prints it.
    pub fn note(&mut self, section: &'static str, note: impl Into<String>) {
        let note = note.into();
        println!("{section}: {note}");
        self.sections.entry(section).or_default().insert(note);
    }

    /// Adds to `section` the count of each name of `counts`, as `<name>: <count>`: what is
    /// left out by the hundred, of which a diff of the report shows the count that moved.
    pub fn note_counts(&mut self, section: &'static str, counts: &BTreeMap<impl Display, usize>) {
        for (name, count) in counts {
            self.note(section, format!("{name}: {count}"));
        }
    }

    /// The file of the report, read from `sources` (the commits the data come from).
    pub fn to_markdown(&self, sources: &str) -> String {
        let mut text = format!(
            "# Game data report\n\nWritten by `tools/game-data` with the data, from {sources}. \
             Not read by the application: what the generator left out or found odd, to compare \
             with the report of the previous patch (`git diff`).\n"
        );
        for (section, notes) in &self.sections {
            // Writing to a `String` never fails.
            let _ = write!(text, "\n## {section}\n\n");
            for note in notes {
                let _ = writeln!(text, "- `{note}`");
            }
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notes_are_written_by_section_sorted_and_once() {
        let mut report = Report::default();
        report.note("Second", "b");
        report.note("First", "z");
        report.note("Second", "a");
        report.note("Second", "b");

        let text = report.to_markdown("a commit");

        assert!(text.starts_with("# Game data report\n\nWritten by"));
        assert!(text.contains("from a commit."));
        assert!(text.ends_with("\n## First\n\n- `z`\n\n## Second\n\n- `a`\n- `b`\n"));
    }

    #[test]
    fn the_counts_are_noted_each_with_its_name() {
        let mut report = Report::default();
        report.note_counts("Counts", &BTreeMap::from([("item", 12), ("flask", 3)]));
        report.note_counts("Counts", &BTreeMap::from([("area".to_owned(), 1)]));
        // Nothing to count leaves no section.
        report.note_counts("Nothing", &BTreeMap::<&str, usize>::new());

        let text = report.to_markdown("a commit");

        assert!(text.ends_with(".\n\n## Counts\n\n- `area: 1`\n- `flask: 3`\n- `item: 12`\n"));
    }
}
