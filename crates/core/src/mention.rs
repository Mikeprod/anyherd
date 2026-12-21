//! Mentions: object references written in a block's text (DESIGN.md section 7,
//! step 2; `docs/API-NOTES.md`, "Mentions, live"). A mention is markup inside the
//! text, `<mention object_id="ID">Text</mention>`. Unlike a property link, it can
//! point at an object in another space. Pure: no IO.

use crate::ObjectId;

/// One mention in a body: the object it points at, and the text it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mention {
    pub object: ObjectId,
    pub text: String,
}

const OPEN: &str = "<mention object_id=\"";
const CLOSE: &str = "</mention>";

/// Every mention in `text`, in order. A mention without its closing tag is not
/// one, and ends the search.
#[must_use]
pub fn parse(text: &str) -> Vec<Mention> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len()..];
        let Some(quote) = after.find("\">") else {
            break;
        };
        let body = &after[quote + 2..];
        let Some(end) = body.find(CLOSE) else {
            break;
        };
        let id = &after[..quote];
        if !id.is_empty() {
            found.push(Mention {
                object: ObjectId::new(id),
                text: body[..end].to_owned(),
            });
        }
        rest = &body[end + CLOSE.len()..];
    }
    found
}

/// `body` with each of the mentions' links turned back into its text. Read as
/// markdown, a mention is a link to its object: `[text](anytype://object?objectId=ID...)`
/// for an object, and `[text](http://.../file/ID)` for a file. Either still names the
/// source object. Once the copy writes its own mention, that link must go, or the copy
/// would keep a link to the original. Only links to the given mentions' objects are
/// changed.
#[must_use]
pub fn unlink(body: &str, mentions: &[Mention]) -> String {
    let mut out = body.to_owned();
    for mention in mentions {
        out = unlink_one(&out, mention);
    }
    out
}

/// Turns each `[text](url)` in `body` whose url names the mention's object back into
/// the text. A link to another object is left as it is.
fn unlink_one(body: &str, mention: &Mention) -> String {
    let open = format!("[{}](", mention.text);
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(at) = rest.find(&open) {
        let after = &rest[at + open.len()..];
        let Some(close) = after.find(')') else {
            break;
        };
        out.push_str(&rest[..at]);
        if names_object(&after[..close], &mention.object) {
            out.push_str(&mention.text);
        } else {
            out.push_str(&rest[at..=(at + open.len() + close)]);
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

/// Whether a link's url names `object` as one of its parts, so that `ID` matches
/// `objectId=ID&spaceId=...` and `/file/ID`, but not an id that only starts the same.
fn names_object(url: &str, object: &ObjectId) -> bool {
    url.split(['/', '?', '&', '=', '#'])
        .any(|part| part == object.as_str())
}

/// The markup that makes `text` a mention of `object`.
#[must_use]
pub fn markup(object: &ObjectId, text: &str) -> String {
    format!("{OPEN}{object}\">{text}{CLOSE}")
}

/// `body` with each text replaced, in order, by its replacement. A text that is
/// not in the body after the previous one is skipped.
#[must_use]
pub fn mark(body: &str, marks: &[(String, String)]) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    for (text, replacement) in marks {
        if text.is_empty() {
            continue;
        }
        let Some(at) = rest.find(text.as_str()) else {
            continue;
        };
        out.push_str(&rest[..at]);
        out.push_str(replacement);
        rest = &rest[at + text.len()..];
    }
    out.push_str(rest);
    out
}

/// `body` with each mention's text replaced, in order, by its markup when it has
/// a target, or left as plain text when it has none. Each text is searched for
/// after the previous one. Returns the first text that is not in `body`.
pub fn place(body: &str, mentions: &[(String, Option<ObjectId>)]) -> Result<String, String> {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    for (text, target) in mentions {
        if text.is_empty() {
            return Err(text.clone());
        }
        let Some(at) = rest.find(text.as_str()) else {
            return Err(text.clone());
        };
        out.push_str(&rest[..at]);
        match target {
            Some(object) => out.push_str(&markup(object, text)),
            None => out.push_str(text),
        }
        rest = &rest[at + text.len()..];
    }
    out.push_str(rest);
    Ok(out)
}

/// `text` with each mention's markup replaced. `target` gives the object the mention
/// points at in the copy: the markup is written for it, or the plain text is kept when
/// it gives none. A mention `target` maps to itself keeps its object. Used for a
/// block's text, which the block read returns with its markup.
pub fn relink(text: &str, target: impl Fn(&ObjectId) -> Option<ObjectId>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len()..];
        let Some(quote) = after.find("\">") else {
            break;
        };
        let body = &after[quote + 2..];
        let Some(end) = body.find(CLOSE) else {
            break;
        };
        let object = ObjectId::new(&after[..quote]);
        out.push_str(&rest[..start]);
        match target(&object) {
            Some(new) => out.push_str(&markup(&new, &body[..end])),
            None => out.push_str(&body[..end]),
        }
        rest = &body[end + CLOSE.len()..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(value: &str) -> ObjectId {
        ObjectId::new(value)
    }

    #[test]
    fn relink_writes_the_new_markup_or_keeps_the_plain_text() {
        let text = format!(
            "See {} and {} and {}.",
            markup(&id("old-a"), "Alpha"),
            markup(&id("old-b"), "Beta"),
            markup(&id("keep"), "Kept"),
        );
        let relinked = relink(&text, |object| match object.as_str() {
            "old-a" => Some(id("new-a")),
            "keep" => Some(id("keep")),
            _ => None,
        });
        assert_eq!(
            relinked,
            format!(
                "See {} and Beta and {}.",
                markup(&id("new-a"), "Alpha"),
                markup(&id("keep"), "Kept"),
            )
        );
    }

    #[test]
    fn relink_keeps_text_with_no_mention_and_an_unclosed_mention() {
        assert_eq!(relink("plain text", |_| None), "plain text");
        let open = "<mention object_id=\"a\">Alpha";
        assert_eq!(relink(open, |_| None), open);
    }

    #[test]
    fn parses_each_mention_in_order() {
        let text = format!(
            "See {} and {}.",
            markup(&id("a"), "Alpha"),
            markup(&id("b"), "Beta")
        );
        assert_eq!(
            parse(&text),
            vec![
                Mention {
                    object: id("a"),
                    text: "Alpha".into()
                },
                Mention {
                    object: id("b"),
                    text: "Beta".into()
                },
            ]
        );
    }

    #[test]
    fn text_without_a_closed_mention_has_none() {
        assert!(parse("plain text").is_empty());
        assert!(parse("<mention object_id=\"a\">Alpha").is_empty());
        assert!(parse("<mention object_id=\"\">Alpha</mention>").is_empty());
    }

    #[test]
    fn markup_round_trips_through_parse() {
        let text = markup(&id("bafy1"), "Task three");
        assert_eq!(
            parse(&text),
            vec![Mention {
                object: id("bafy1"),
                text: "Task three".into()
            }]
        );
    }

    #[test]
    fn place_marks_the_texts_with_targets_and_leaves_the_rest_plain() {
        let body = "First Alpha, then Beta.\nAlpha again.";
        let placed = place(
            body,
            &[("Alpha".into(), Some(id("new-a"))), ("Beta".into(), None)],
        )
        .unwrap();
        assert_eq!(
            placed,
            format!(
                "First {}, then Beta.\nAlpha again.",
                markup(&id("new-a"), "Alpha")
            )
        );
    }

    #[test]
    fn place_reports_a_text_that_is_not_in_the_body() {
        assert_eq!(
            place("nothing here", &[("Gamma".into(), Some(id("x")))]),
            Err("Gamma".to_owned())
        );
    }

    #[test]
    fn mark_replaces_found_texts_in_order_and_skips_the_rest() {
        let marked = mark(
            "Alpha meets Beta. Alpha again.",
            &[
                ("Alpha".into(), "*Alpha (in other)*".into()),
                ("Gamma".into(), "*Gamma*".into()),
                ("Beta".into(), "Beta".into()),
            ],
        );
        assert_eq!(marked, "*Alpha (in other)* meets Beta. Alpha again.");
    }

    #[test]
    fn unlink_turns_a_read_mention_back_into_its_text() {
        let read =
            "Groups [Task one](anytype://object?objectId=a&spaceId=s) and [Other](https://x.y).";
        let mentions = [Mention {
            object: id("a"),
            text: "Task one".into(),
        }];
        assert_eq!(
            unlink(read, &mentions),
            "Groups Task one and [Other](https://x.y)."
        );
    }

    #[test]
    fn unlink_leaves_links_to_other_objects_alone() {
        let read = "See [Task one](anytype://object?objectId=b&spaceId=s).";
        let mentions = [Mention {
            object: id("a"),
            text: "Task one".into(),
        }];
        assert_eq!(unlink(read, &mentions), read);
    }

    #[test]
    fn unlink_turns_a_read_file_mention_back_into_its_text() {
        // A file mention reads as a link to the file's own route, not to anytype://object.
        let read = "Attached: [Probe file](http://127.0.0.1:47800/file/fa1).";
        let mentions = [Mention {
            object: id("fa1"),
            text: "Probe file".into(),
        }];
        assert_eq!(unlink(read, &mentions), "Attached: Probe file.");
    }

    #[test]
    fn unlink_keeps_a_file_link_to_another_file() {
        let read = "[Probe file](http://127.0.0.1:47800/file/fa2)";
        let mentions = [Mention {
            object: id("fa1"),
            text: "Probe file".into(),
        }];
        assert_eq!(unlink(read, &mentions), read);
    }

    #[test]
    fn unlink_does_not_match_an_id_that_only_starts_the_same() {
        let read = "[Task](anytype://object?objectId=ab&spaceId=s) and [Task](anytype://object?objectId=a&spaceId=s)";
        let mentions = [Mention {
            object: id("a"),
            text: "Task".into(),
        }];
        assert_eq!(
            unlink(read, &mentions),
            "[Task](anytype://object?objectId=ab&spaceId=s) and Task"
        );
    }

    #[test]
    fn place_refuses_an_empty_text() {
        assert_eq!(place("body", &[(String::new(), None)]), Err(String::new()));
    }
}
