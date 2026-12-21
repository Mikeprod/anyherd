use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};

use crate::copy_flow::CopyStage;

use crate::schema_flow::{creation_count, Stage};

use crate::state::{AppState, Pane};

/// The label before the move log's path on the status line.
pub(super) const LOG_LABEL: &str = "  move log: ";

/// The label before the backup's path on the status line.
const BACKUP_LABEL: &str = "  backup: ";

/// Two lines at the bottom: the actions on the first, and on the second the last
/// message (an error, or the result of an action) with the move log's path.
pub(super) fn status_lines(state: &AppState, width: usize) -> Vec<Line<'static>> {
    let mut lines = vec![actions_line(state, width)];
    lines.extend(message_rows(state, width));
    lines
}

/// The status bar's height: at least two rows, as before, and one for each line.
pub(super) fn status_height(state: &AppState, width: usize) -> u16 {
    let rows = 1 + message_rows(state, width).len();
    u16::try_from(rows.max(2)).unwrap_or(u16::MAX)
}

/// The message shown first on the status line: an error, a warning, a filter error
/// or info. None when there is none.
pub(super) fn message_prefix(state: &AppState) -> Option<Span<'static>> {
    if let Some(notice) = &state.notice {
        Some(Span::styled(
            format!(" error: {notice}"),
            Style::new().fg(Color::Red),
        ))
    } else if let Some(warning) = &state.warning {
        Some(Span::styled(
            format!(" warning: {warning}"),
            // Light yellow: the plain ANSI yellow is a dark olive in a PowerShell console.
            Style::new().fg(Color::LightYellow),
        ))
    } else if let Some(error) = &state.filter_error {
        Some(Span::styled(
            format!(" filter: {error}"),
            Style::new().fg(Color::Red),
        ))
    } else {
        state
            .info
            .as_ref()
            .map(|info| Span::styled(format!(" {info}"), Style::new().fg(Color::Green)))
    }
}

/// The message rows under the actions: the error, filter error or info cut into rows
/// of `width` columns, so it is shown in full, then the move log and the backup, each
/// on its own single row.
pub(super) fn message_rows(state: &AppState, width: usize) -> Vec<Line<'static>> {
    let width = width.max(1);
    let mut rows = Vec::new();
    if let Some(prefix) = message_prefix(state) {
        let chars: Vec<char> = prefix.content.chars().collect();
        for chunk in chars.chunks(width) {
            rows.push(Line::styled(chunk.iter().collect::<String>(), prefix.style));
        }
    }
    if let Some(log) = &state.move_log {
        let dim = Style::new().fg(Color::DarkGray);
        rows.push(Line::styled(format!("{LOG_LABEL}{log}"), dim));
    }
    if let Some(backup) = &state.move_backup {
        let dim = Style::new().fg(Color::DarkGray);
        let line = fit_tail(&format!("{BACKUP_LABEL}{backup}"), width);
        rows.push(Line::styled(line, dim));
    }
    rows
}

/// `text` on one row of `width` columns. A longer text keeps its end, with a `…` in
/// front, so the file name at the end of a path stays visible.
fn fit_tail(text: &str, width: usize) -> String {
    let count = text.chars().count();
    if count <= width {
        return text.to_owned();
    }
    let keep = width.saturating_sub(1);
    let tail: String = text.chars().skip(count - keep).collect();
    format!("…{tail}")
}

/// A path on the status bar that a click opens: the row it is on, the columns it
/// covers on that row, and the path itself.
struct StatusLink {
    row: usize,
    columns: std::ops::Range<usize>,
    path: String,
}

/// The paths on the status bar, each with its row (counted from the top of the bar)
/// and its columns. The move log and the backup each have their own row.
fn status_links(state: &AppState, width: usize) -> Vec<StatusLink> {
    let width = width.max(1);
    // The actions row is first, then the rows of the error, warning or info.
    let prefix_rows =
        message_prefix(state).map_or(0, |prefix| prefix.content.chars().count().div_ceil(width));
    let mut row = 1 + prefix_rows;
    let mut links = Vec::new();
    if let Some(log) = &state.move_log {
        let start = LOG_LABEL.chars().count();
        links.push(StatusLink {
            row,
            columns: start..start + log.chars().count(),
            path: log.clone(),
        });
        row += 1;
    }
    if let Some(backup) = &state.move_backup {
        // The backup row is cut to the width (see `fit_tail`), so only its shown part is clickable.
        let shown = fit_tail(&format!("{BACKUP_LABEL}{backup}"), width);
        links.push(StatusLink {
            row,
            columns: 0..shown.chars().count(),
            path: backup.clone(),
        });
    }
    links
}

/// The path of the status bar item under a click at `column`, `row` on a screen of
/// `screen`'s size. None when the click is not on a path.
pub fn clicked_path(state: &AppState, screen: Rect, column: u16, row: u16) -> Option<String> {
    let width = usize::from(screen.width);
    let top = screen.height.saturating_sub(status_height(state, width));
    let index = usize::from(row.checked_sub(top)?);
    let column = usize::from(column);
    status_links(state, width)
        .into_iter()
        .find(|link| link.row == index && link.columns.contains(&column))
        .map(|link| link.path)
}

/// The bottom-but-one row: the actions on the left and the object count on the
/// right, as in a spreadsheet's status bar.
pub(super) fn actions_line(state: &AppState, width: usize) -> Line<'static> {
    if let Some(hint) = modal_hint(state) {
        return Line::from(format!(" {hint}"));
    }
    let right = count_text(state);
    // The count keeps its place on the right. The actions take what is left of the row.
    let room = width.saturating_sub(right.chars().count() + 1);
    let left = actions_fitting(state, room);
    let gap = width
        .saturating_sub(left.chars().count() + right.chars().count())
        .max(1);
    Line::from(format!("{left}{}{right}", " ".repeat(gap)))
}

/// The longest form of the actions that fits in `room` columns. A narrow
/// window drops the words that are least needed first, and the help tip last. When not
/// even the tip fits, the row shows the count alone.
fn actions_fitting(state: &AppState, room: usize) -> String {
    actions_forms(state)
        .into_iter()
        .find(|form| form.chars().count() <= room)
        .unwrap_or_default()
}

/// The forms of the actions on the left, longest first: what the keys do here, and the
/// help tip.
fn actions_forms(state: &AppState) -> Vec<String> {
    const HELP: &str = "?=help";
    if state.filter.shows_bin() {
        // Space leaves the Bin only from the Types pane; elsewhere it selects or does nothing.
        let longest = if state.focus == Pane::Types {
            format!(" space leaves the Bin | {HELP}")
        } else {
            format!(" {HELP}")
        };
        return vec![longest, format!(" {HELP}")];
    }
    // The move starts with `m`, from the selection or the highlighted object.
    let selected = state.selected.len();
    let subject = if selected == 0 {
        "highlighted".to_owned()
    } else {
        format!("{selected} selected")
    };
    vec![
        format!(" m move {subject} to other space | {HELP}"),
        format!(" m move {subject} | {HELP}"),
        format!(" {HELP}"),
    ]
}

/// The object count on the right, with the loading and type-filter notes.
fn count_text(state: &AppState) -> String {
    let profile = state
        .profiles
        .get(state.active_profile)
        .map_or(String::new(), |profile| {
            format!("profile: {}  ", profile.name)
        });
    let count = state.visible_objects().len();
    let loading = if state.objects_next.is_some() {
        " (loading more)"
    } else {
        ""
    };
    let filter = state
        .type_filter
        .as_ref()
        .map_or(String::new(), |object_type| {
            format!(" type={}", object_type.name)
        });
    format!("{profile}object count: {count}{loading}{filter} ")
}

/// Shortcuts for the open modal, in the order of the steps. `None` when no modal
/// is open, so the normal line shows.
pub(super) fn modal_hint(state: &AppState) -> Option<String> {
    profile_hint(state)
        .or_else(|| copy_hint(state))
        .or_else(|| schema_hint(state))
        .or_else(|| log_hint(state))
        .or_else(|| move_hint(state))
}

/// The shortcuts of the profile picker, or of its name check when a switch is confirmed.
fn profile_hint(state: &AppState) -> Option<String> {
    let picker = state.profile_picker.as_ref()?;
    Some(match &picker.confirm {
        Some(typed) => {
            let name = state
                .profiles
                .get(picker.cursor)
                .map_or("", |profile| profile.name.as_str());
            format!("type {name} and press enter to switch: {typed}   esc goes back")
        }
        None => format!(
            "profiles: {}   left/right move   enter switch   esc closes",
            crate::profile_flow::picker_text(state, picker)
        ),
    })
}

/// The shortcuts of the copy screen, for the step it is at.
fn copy_hint(state: &AppState) -> Option<String> {
    let screen = state.copy.as_ref()?;
    Some(match &screen.stage {
        CopyStage::Checking => "checking the target   esc closes".to_owned(),
        CopyStage::Ready { .. } if pending_template_line(screen) => {
            "m copy the template as new   d drop it   esc closes".to_owned()
        }
        CopyStage::Ready { .. } if pending_default_line(screen) => {
            "y make it the default   n keep the target's default   esc closes".to_owned()
        }
        CopyStage::Ready { .. } if screen.action.is_none() => {
            "m move and bin   k copy   P move for good   esc closes".to_owned()
        }
        CopyStage::Ready { duplicates, .. } if !duplicates.is_empty() => {
            "c copy them anyway   h hold them out   v compare   esc closes".to_owned()
        }
        CopyStage::Ready { .. } => match screen.action {
            Some(action) => format!(
                "type {} to {} and press enter   esc closes",
                screen.plan.copy_count(),
                action.verb()
            ),
            None => "m move and bin   k copy   P move for good   esc closes".to_owned(),
        },
        CopyStage::Running => "copying, please wait".to_owned(),
    })
}

/// The shortcuts of the schema screen, for the step it is at.
fn schema_hint(state: &AppState) -> Option<String> {
    let screen = state.schema.as_ref()?;
    Some(match &screen.stage {
        Stage::Loading => "reading the types   esc cancels".to_owned(),
        Stage::Ready { types, .. } => match creation_count(types) {
            0 => "enter continues   esc closes".to_owned(),
            n => format!("type {n} and press enter to create them   esc closes"),
        },
        Stage::Applying { .. } => "creating in the target, please wait".to_owned(),
    })
}

/// The shortcuts of the move log, in the list or in an open record.
fn log_hint(state: &AppState) -> Option<String> {
    let screen = state.log.as_ref()?;
    Some(match &screen.open {
        Some(_) => "j k scroll   esc back to the list".to_owned(),
        None => "enter open   j k move   esc closes".to_owned(),
    })
}

/// The shortcuts of the move flow: the review, the target choice and the link read.
fn move_hint(state: &AppState) -> Option<String> {
    if state.review.is_some() {
        return Some("enter next step   m r d answer   u unselect/undo   esc close".to_owned());
    }
    if state.move_target.is_some() {
        return Some("enter choose this space as the target   j k move   esc cancels".to_owned());
    }
    if state.move_load.is_some() {
        return Some("reading the links for the move   esc cancels".to_owned());
    }
    None
}

pub(super) fn error_line(error: Option<&str>) -> Option<Line<'static>> {
    error.map(|text| Line::styled(text.to_owned(), Style::new().fg(Color::Red)))
}

pub(super) fn error_paragraph(error: &str) -> Paragraph<'static> {
    Paragraph::new(error.to_owned())
        .style(Style::new().fg(Color::Red))
        .wrap(Wrap { trim: false })
}

/// Whether a template of the copy screen still waits for its answer.
fn pending_template_line(screen: &crate::copy_flow::CopyScreen) -> bool {
    screen
        .templates
        .iter()
        .any(|template| !screen.as_new.contains(&template.source))
}

/// Whether a default of the copy screen still waits for its answer.
fn pending_default_line(screen: &crate::copy_flow::CopyScreen) -> bool {
    screen.defaults.iter().any(|conflict| {
        !screen
            .default_answers
            .iter()
            .any(|answer| answer.source == conflict.source)
    })
}
