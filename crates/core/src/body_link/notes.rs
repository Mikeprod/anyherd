//! The notes a preview shows after a link: a mention, a link block, the Bin and the gone
//! state. Internal to `body_link`.

use crate::ObjectId;

use super::markup::MARKER;

/// Marks the start and end of a note the preview shows apart from the text. Private-use
/// characters, so a note cannot be mistaken for text in a document.
pub const NOTE_START: char = '\u{E000}';

pub const NOTE_END: char = '\u{E001}';

/// `body` with a note after each markdown link to an object that the object mentions
/// or links to with a link block: `(mention)`, `(link block)`, or both. An object in
/// the Bin (`archived`) adds `in Bin` to its note, as `(mention, in Bin)`. The note is
/// wrapped in `NOTE_START` and `NOTE_END`. The markdown read gives both kinds the same
/// form, so the note comes from the lists.
#[must_use]
pub fn tag(
    body: &str,
    mentions: &[ObjectId],
    blocks: &[ObjectId],
    archived: &[ObjectId],
) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(at) = rest.find(MARKER) {
        let after = at + MARKER.len();
        let tail = &rest[after..];
        let Some(close) = tail.find(')') else {
            break;
        };
        let end = tail.find(['\\', '&', ')']).unwrap_or(close);
        let id = &tail[..end];
        out.push_str(&rest[..=(after + close)]);
        out.push_str(&note(id, mentions, blocks, archived));
        rest = &tail[close + 1..];
    }
    out.push_str(rest);
    out
}

/// The note for one link: what kinds of link the object's lists name it as, and
/// whether it is in the Bin. An object that is neither a mention nor a link block gets
/// no note.
pub(super) fn note(
    id: &str,
    mentions: &[ObjectId],
    blocks: &[ObjectId],
    archived: &[ObjectId],
) -> String {
    let named = |list: &[ObjectId]| list.iter().any(|object| object.as_str() == id);
    let mut parts = Vec::new();
    if named(mentions) {
        parts.push("mention");
    }
    if named(blocks) {
        parts.push("link block");
    }
    if parts.is_empty() {
        return String::new();
    }
    if named(archived) {
        parts.push("in Bin");
    }
    format!("{NOTE_START} ({}){NOTE_END}", parts.join(", "))
}

/// The note for a mention to an object in another space that is in its Bin. Such a
/// mention is shown in italics, not as a link, so `tag` does not note it.
#[must_use]
pub fn mention_in_bin_note() -> String {
    format!("{NOTE_START} (mention, in Bin){NOTE_END}")
}

/// The note shown in place of the name of an object deleted for good.
#[must_use]
pub fn gone_note() -> String {
    format!("{NOTE_START}(gone){NOTE_END}")
}

/// `body` with the text of each link to an object in `gone` replaced by the gone note.
/// The link keeps its url, so `tag` still notes it as a link block. A link whose text
/// already holds a note is left as it is.
#[must_use]
pub fn gone_links(body: &str, gone: &[ObjectId]) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(at) = rest.find(MARKER) {
        let tail = &rest[at + MARKER.len()..];
        let Some(close) = tail.find(')') else {
            break;
        };
        let end = tail.find(['\\', '&', ')']).unwrap_or(close);
        let id = &tail[..end];
        let before = &rest[..at];
        let start = before.rfind('[');
        let noted = start.is_some_and(|s| before[s..].contains(NOTE_START));
        match start {
            Some(s) if !noted && gone.iter().any(|object| object.as_str() == id) => {
                out.push_str(&before[..s]);
                out.push('[');
                out.push_str(&gone_note());
            }
            _ => out.push_str(before),
        }
        out.push_str(MARKER);
        out.push_str(&tail[..=close]);
        rest = &tail[close + 1..];
    }
    out.push_str(rest);
    out
}
