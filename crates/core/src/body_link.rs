//! Body links: a `link` block in a body. The source's markdown export writes each one
//! as `[text](anytype://object?objectId=ID...)`, which names the source object. The
//! copy writes its own link block for each target it moves or keeps, at the place
//! the link had in the body. A target the plan drops keeps its text as plain text,
//! like a dropped mention. Pure: no IO.

use crate::ObjectId;

mod markup;
mod notes;
#[cfg(test)]
mod tests;

use markup::{anchor, link_line, unescaped};
pub use markup::{comparable, content_of, label_of, mark, place, refer};
pub use notes::{gone_links, gone_note, mention_in_bin_note, tag, NOTE_END, NOTE_START};

/// How a link block is drawn: the card style and icon size the API stores on it. A
/// field that is `None` is not written, and the API uses its default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinkStyle {
    pub card_style: Option<String>,
    pub icon_size: Option<String>,
}

/// A block of an object's body, in document order: the text of a block that has some,
/// the target of a `link` block, or a divider. Other block kinds are not tracked yet;
/// add a variant here and a case in `place_unseen` when one is needed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Text(String),
    Link(ObjectId),
    /// A divider block. The markdown read writes it as a rule line (`is_rule`).
    Rule,
}

/// Three or more of the same rule character, optionally spaced: `---`, `* * *`.
#[must_use]
pub fn is_rule(line: &str) -> bool {
    let compact: Vec<char> = line.chars().filter(|c| !c.is_whitespace()).collect();
    let Some(&first) = compact.first() else {
        return false;
    };
    matches!(first, '-' | '*' | '_') && compact.len() >= 3 && compact.iter().all(|&c| c == first)
}

/// `body` with a markdown link line added for each `(object, label)` whose object the
/// body does not already name. A link block to an object in another space is left out
/// of the markdown read, so the preview adds it here, after the body line of the text
/// or divider block that comes before it in `blocks`. A link with nothing before it goes
/// first; a link that `blocks` does not name goes at the end. Each line is
/// `[label](anytype://object?objectId=ID)`, which the preview shows as a link.
pub fn place_unseen(body: &str, blocks: &[Block], links: &[(ObjectId, String)]) -> String {
    let lines: Vec<&str> = body.lines().collect();
    let placement = placement_of(body, &lines, blocks, links);
    if placement.is_empty() {
        return body.to_owned();
    }
    render_placed(&lines, &placement)
}

/// Where each unseen link goes: before the body, after one of its lines, or at the end.
struct Placement {
    before: Vec<String>,
    after: Vec<Vec<String>>,
    end: Vec<String>,
}

impl Placement {
    fn is_empty(&self) -> bool {
        self.before.is_empty() && self.end.is_empty() && self.after.iter().all(Vec::is_empty)
    }
}

/// Walks the blocks in order: each text or divider block moves the position to its line
/// in the body, and each link block not named in the body goes after that position.
fn placement_of<'a>(
    body: &str,
    lines: &[&str],
    blocks: &'a [Block],
    links: &[(ObjectId, String)],
) -> Placement {
    let mut placement = Placement {
        before: Vec::new(),
        after: vec![Vec::new(); lines.len()],
        end: Vec::new(),
    };
    let mut placed: Vec<&'a ObjectId> = Vec::new();
    let mut current: Option<usize> = None;
    let mut from = 0;
    for block in blocks {
        match block {
            Block::Text(text) => {
                let anchor = anchor(text);
                if anchor.is_empty() {
                    continue;
                }
                if let Some(found) =
                    (from..lines.len()).find(|&i| unescaped(lines[i]).contains(&anchor))
                {
                    current = Some(found);
                    from = found;
                }
            }
            Block::Rule => {
                if let Some(found) = (from..lines.len()).find(|&i| is_rule(lines[i])) {
                    current = Some(found);
                    from = found;
                }
            }
            Block::Link(object) => {
                let Some((_, label)) = links.iter().find(|(link, _)| link == object) else {
                    continue;
                };
                if body.contains(&format!("objectId={object}")) || placed.contains(&object) {
                    continue;
                }
                placed.push(object);
                let line = link_line(object, label);
                match current {
                    Some(i) => placement.after[i].push(line),
                    None => placement.before.push(line),
                }
            }
        }
    }
    placement.end = links
        .iter()
        .filter(|(object, _)| !body.contains(&format!("objectId={object}")))
        .filter(|(object, _)| !placed.contains(&object))
        .map(|(object, label)| link_line(object, label))
        .collect();
    placement
}

/// The body with the placed links written in: the `before` lines first, each body line
/// followed by its links, and the `end` lines last.
fn render_placed(lines: &[&str], placement: &Placement) -> String {
    let mut out = String::new();
    for line in &placement.before {
        out.push_str(line);
        out.push_str("\n\n");
    }
    for (i, line) in lines.iter().enumerate() {
        out.push_str(line);
        out.push('\n');
        for link in &placement.after[i] {
            out.push('\n');
            out.push_str(link);
            out.push('\n');
        }
    }
    let mut out = out.trim_end().to_owned();
    for line in &placement.end {
        if out.is_empty() {
            out.push_str(line);
        } else {
            out.push_str("\n\n");
            out.push_str(line);
        }
    }
    out
}
