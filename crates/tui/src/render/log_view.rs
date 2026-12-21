//! The move log screen (`L`): the list of logs, or the records of one log.

use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::Line,
    widgets::{Block, Clear, Paragraph},
    Frame,
};

use anyterm_core::SpaceId;
use anyterm_move::log::Record;

use crate::log_flow::{LogEntry, LogScreen, OpenLog};
use crate::state::{AppState, Load};

use super::util::{centered, space_label};

pub(super) fn render_log(frame: &mut Frame, area: Rect, state: &AppState, screen: &LogScreen) {
    let (title, lines, footer) = match &screen.open {
        Some(open) => open_view(open),
        None => list_view(state, screen),
    };
    let dim = Style::new().fg(Color::DarkGray);
    let mut body = lines;
    body.push(Line::raw(""));
    body.push(Line::styled(footer, dim));
    let width = area.width.saturating_mul(9) / 10;
    let rect = centered(area, width, area.height.saturating_sub(2));
    frame.render_widget(Clear, rect);
    frame.render_widget(
        Paragraph::new(body).block(Block::bordered().title(title)),
        rect,
    );
}

/// The title, the lines and the footer of the list.
fn list_view(state: &AppState, screen: &LogScreen) -> (String, Vec<Line<'static>>, String) {
    let lines = match &screen.list {
        Load::Idle | Load::Loading => vec![Line::raw("reading the move logs")],
        Load::Failed(error) | Load::Unavailable(error) => vec![error_line(&format!(
            "the moves folder cannot be read: {error}"
        ))],
        Load::Ready(entries) if entries.is_empty() => vec![Line::raw("no move logs yet")],
        Load::Ready(entries) => entries
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                let marker = if index == screen.cursor { ">" } else { " " };
                list_line(state, marker, entry)
            })
            .collect(),
    };
    (
        " Move log ".to_owned(),
        lines,
        "enter open   j k move   esc closes".to_owned(),
    )
}

/// One list line: the start, the source and target names, and the record count.
/// A log that cannot be listed shows its file name and its error instead.
fn list_line(state: &AppState, marker: &str, entry: &LogEntry) -> Line<'static> {
    match &entry.summary {
        Ok(summary) => {
            let source = space_label(state, &SpaceId::new(summary.source.clone()));
            let what = match &summary.target {
                Some(target) => format!(
                    "{source} -> {}",
                    space_label(state, &SpaceId::new(target.clone()))
                ),
                None => format!("restore from the Bin in {source}"),
            };
            Line::raw(format!(
                "{marker} {}  {what}  {} records",
                format_utc(summary.started),
                summary.records,
            ))
        }
        Err(error) => error_line(&format!("{marker} {}  cannot be read: {error}", entry.file)),
    }
}

/// The title, the lines and the footer of one open log.
fn open_view(open: &OpenLog) -> (String, Vec<Line<'static>>, String) {
    let title = format!(" Move log: {} ", open.file);
    let lines = match &open.records {
        Load::Idle | Load::Loading => vec![Line::raw("reading the log")],
        Load::Failed(error) | Load::Unavailable(error) => {
            vec![error_line(&format!("this log cannot be read: {error}"))]
        }
        Load::Ready(records) if records.is_empty() => vec![Line::raw("the log has no records")],
        Load::Ready(records) => records
            .iter()
            .skip(open.scroll)
            .map(|record| Line::raw(describe(record)))
            .collect(),
    };
    (title, lines, "j k scroll   esc back to the list".to_owned())
}

fn error_line(text: &str) -> Line<'static> {
    Line::styled(text.to_owned(), Style::new().fg(Color::Red))
}

/// One record on one line: its kind, then the ids it carries.
pub(super) fn describe(record: &Record) -> String {
    let (kind, detail) = match record {
        Record::Plan {
            source,
            target,
            roots,
            to_move,
            ..
        } => ("plan", plan_detail(source, target, roots, to_move.len())),
        Record::CopyIntent { old, type_key, .. } => {
            ("copy_intent", format!("{old} (type {type_key})"))
        }
        Record::Copy { old, new } => ("copy", arrow(old, new)),
        Record::Adopted { old, new } => ("adopted", arrow(old, new)),
        Record::Reuse { old, new } => ("reuse", arrow(old, new)),
        Record::KeptLink { object, target_old } => {
            ("kept_link", format!("{object} still links to {target_old}"))
        }
        Record::LinkRewrite {
            object_old,
            object_new,
            target_old,
            target_new,
        } => (
            "link_rewrite",
            format!(
                "{}, link to {}",
                arrow(object_old, object_new),
                arrow(target_old, target_new)
            ),
        ),
        Record::Drop {
            object_old,
            object_new,
            target_old,
        } => (
            "drop",
            format!(
                "{}, link to {target_old} removed",
                arrow(object_old, object_new)
            ),
        ),
        Record::Verify { passed, detail } => ("verify", verify_detail(*passed, detail)),
        Record::Delete { id, permanent } => (delete_kind(*permanent), id.clone()),
        Record::RestoreStart { space, ids, .. } => (
            "restore",
            format!("{} objects from the Bin in {space}", ids.len()),
        ),
        Record::Restored { id, name } => ("restored", format!("{id} ({name})")),
        Record::RestoreStopped { id, name, detail } => {
            ("stopped", format!("{id} ({name}): {detail}"))
        }
    };
    format!("{kind:<13} {detail}")
}

/// The plan's source, target, number of objects to move and its roots.
fn plan_detail(source: &str, target: &str, roots: &[String], to_move: usize) -> String {
    format!(
        "{to_move} to move from {source} to {target}, roots: {}",
        roots.join(", ")
    )
}

/// `old -> new`, for a record that renames one id to another.
fn arrow(old: &str, new: &str) -> String {
    format!("{old} -> {new}")
}

fn verify_detail(passed: bool, detail: &str) -> String {
    format!("{}: {detail}", if passed { "passed" } else { "failed" })
}

fn delete_kind(permanent: bool) -> &'static str {
    if permanent {
        "perm-delete"
    } else {
        "delete"
    }
}

/// Seconds since 1970 (UTC) as `YYYY-MM-DD HH:MM UTC`. Days are counted from the
/// civil calendar, so no time library is needed.
pub(super) fn format_utc(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let within = seconds % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        within / 3600,
        within % 3600 / 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_epoch_and_a_known_second_format_as_utc() {
        assert_eq!(format_utc(0), "1970-01-01 00:00 UTC");
        assert_eq!(format_utc(1_000_000_000), "2001-09-09 01:46 UTC");
        assert_eq!(format_utc(1_709_164_800), "2024-02-29 00:00 UTC");
    }

    #[test]
    fn each_kind_names_itself_and_its_ids() {
        let line = describe(&Record::Copy {
            old: "a".into(),
            new: "a2".into(),
        });
        assert_eq!(line, "copy          a -> a2");
        assert!(describe(&Record::Verify {
            passed: false,
            detail: "1 missing".into(),
        })
        .starts_with("verify        failed: 1 missing"));
    }
}
