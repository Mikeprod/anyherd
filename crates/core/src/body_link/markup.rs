//! Markup helpers for body links: the `<link>` markup `mark` writes, its resolution, and
//! the text comparisons. Internal to `body_link`.

use crate::ObjectId;

pub(super) const OPEN: &str = "<link object_id=\"";
pub(super) const CLOSE: &str = "</link>";
pub(super) const MARKER: &str = "](anytype://object?objectId=";
pub(super) const TOKEN_PREFIX: &str = "ANYHERD-BODY-LINK-";

/// How many characters of a block's text are searched for in the markdown.
pub(super) const ANCHOR_CHARS: usize = 30;

pub(super) fn link_line(object: &ObjectId, label: &str) -> String {
    format!("[{label}](anytype://object?objectId={object})")
}

/// The text a block shows in the markdown, without the mention and link markup the block
/// read puts around names.
pub(super) fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        let Some(close) = rest[start..].find('>') else {
            rest = &rest[start..];
            break;
        };
        let tag = &rest[start..=(start + close)];
        let markup = ["<mention", "</mention", "<link", "</link"];
        if !markup.iter().any(|prefix| tag.starts_with(prefix)) {
            out.push_str(tag);
        }
        rest = &rest[start + close + 1..];
    }
    out.push_str(rest);
    out
}

/// The first characters of a block's plain text, which the markdown shows in its line.
pub(super) fn anchor(text: &str) -> String {
    plain(text)
        .trim()
        .chars()
        .take(ANCHOR_CHARS)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// `line` with each backslash that escapes ASCII punctuation removed, as the markdown
/// read escapes names.
pub(super) fn unescaped(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    for (i, &c) in chars.iter().enumerate() {
        let escapes_next = chars.get(i + 1).is_some_and(char::is_ascii_punctuation);
        if c == '\\' && escapes_next {
            continue;
        }
        out.push(c);
    }
    out
}

/// `body` with each markdown link to one of `objects` turned into `<link>` markup,
/// so that `place` can decide what it becomes once the plan is known. Other links
/// and text are kept as they are.
#[must_use]
pub fn mark(body: &str, objects: &[ObjectId]) -> String {
    let mut out = body.to_owned();
    for object in objects {
        let marker = format!("{MARKER}{object}");
        let mut from = 0;
        while let Some(found) = out[from..].find(&marker).map(|i| i + from) {
            let after = found + marker.len();
            if !matches!(out[after..].chars().next(), Some('\\' | '&' | ')')) {
                from = after;
                continue;
            }
            let (Some(open), Some(close)) = (out[..found].rfind('['), out[after..].find(')'))
            else {
                break;
            };
            let text = out[open + 1..found].to_owned();
            let markup = format!("{OPEN}{object}\">{text}{CLOSE}");
            out.replace_range(open..=(after + close), &markup);
            from = open + markup.len();
        }
    }
    out
}

/// `body` with each marked body link resolved. A link whose target is `placed` with
/// a token becomes a paragraph of that token, where the copy's link block goes. A
/// link placed with no token keeps its text, as a dropped mention does. A link not
/// in `placed` keeps its text too, so no text is lost.
#[must_use]
pub fn place(body: &str, placed: &[(ObjectId, Option<String>)]) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(start) = rest.find(OPEN) {
        out.push_str(&rest[..start]);
        let tail = &rest[start + OPEN.len()..];
        let Some(quote) = tail.find("\">") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let text_start = quote + 2;
        let Some(close) = tail[text_start..].find(CLOSE) else {
            out.push_str(&rest[start..]);
            return out;
        };
        let id = &tail[..quote];
        let text = &tail[text_start..text_start + close];
        match placed.iter().find(|(object, _)| object.as_str() == id) {
            Some((_, Some(token))) => out.push_str(&format!("\n\n{token}\n\n")),
            _ => out.push_str(text),
        }
        rest = &tail[text_start + close + CLOSE.len()..];
    }
    out.push_str(rest);
    out
}

/// The text of the marked body link to `id` in `body`, when the body has one. A block
/// read gives a link block no text, so a copy takes a dropped link's text from here.
#[must_use]
pub fn label_of(body: &str, id: &ObjectId) -> Option<String> {
    let open = format!("{OPEN}{id}\">");
    let start = body.find(&open)? + open.len();
    let close = body[start..].find(CLOSE)?;
    Some(body[start..start + close].to_owned())
}

/// `body` with each marked body link to one of `objects` written as a markdown link to
/// that object in `space`: `[text](anytype://object?objectId=ID&spaceId=SPACE)`. A
/// Reference keeps the link pointing at the source this way, as text, since the API
/// takes such a link across spaces but not a link block. Other marked links are left
/// for `place`.
#[must_use]
pub fn refer(body: &str, objects: &[ObjectId], space: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some((start, end, id, text)) = next_markup(rest) {
        out.push_str(&rest[..start]);
        match objects.iter().find(|object| object.as_str() == id) {
            Some(object) => out.push_str(&format!(
                "[{text}](anytype://object?objectId={object}&spaceId={space})"
            )),
            None => out.push_str(&rest[start..end]),
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// The first `<link>` markup in `rest`: where it starts and ends, its object id and its
/// text. None when no complete markup is left.
pub(super) fn next_markup(rest: &str) -> Option<(usize, usize, &str, &str)> {
    let start = rest.find(OPEN)?;
    let tail = &rest[start + OPEN.len()..];
    let quote = tail.find("\">")?;
    let text_start = quote + 2;
    let close = tail[text_start..].find(CLOSE)?;
    let end = start + OPEN.len() + text_start + close + CLOSE.len();
    Some((
        start,
        end,
        &tail[..quote],
        &tail[text_start..text_start + close],
    ))
}

/// The body of an object without what the API writes around it. The API shows the
/// object's name as a first line `# name`, and its description on a line of its own.
/// Neither is body: a copy gets them from its name and its description property, so
/// keeping them would show each twice. The title goes only when it is the first line,
/// and the description only its first matching line. Used for the body a copy is
/// written with, and for the body read back to compare it.
pub fn content_of(markdown: &str, name: &str, description: Option<&str>) -> String {
    let mut lines: Vec<&str> = markdown.lines().collect();
    let title = format!("# {}", name.trim());
    let has_title =
        !name.trim().is_empty() && lines.first().map(|line| line.trim()) == Some(title.as_str());
    let description = description.map(str::trim).filter(|text| !text.is_empty());
    // The description is searched after the title, so it is never the title line.
    let first = usize::from(has_title);
    let described = description
        .and_then(|text| lines[first..].iter().position(|line| line.trim() == text))
        .map(|index| index + first);
    if !has_title && described.is_none() {
        return markdown.to_owned();
    }
    if let Some(index) = described {
        lines.remove(index);
    }
    if has_title {
        lines.remove(0);
    }
    lines.join("\n")
}

/// The text of a body as two copies of it can be compared. A copy's body read back
/// from the API shows each link block as a markdown link, and the copy's own markdown
/// holds a placeholder paragraph where the block goes. Both are left out, and the
/// lines are trimmed and their spaces collapsed.
#[must_use]
pub fn comparable(body: &str) -> String {
    let without_links = remove_object_links(body);
    without_links
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !line.is_empty() && !line.starts_with(TOKEN_PREFIX))
        .collect::<Vec<_>>()
        .join("\n")
}

/// `body` without its markdown links to objects, text included, however many lines
/// the link text takes.
pub(super) fn remove_object_links(body: &str) -> String {
    let mut out = body.to_owned();
    while let Some(found) = out.find(MARKER) {
        let Some(open) = out[..found].rfind('[') else {
            break;
        };
        let Some(close) = out[found..].find(')') else {
            break;
        };
        out.replace_range(open..=(found + close), "");
    }
    out
}
