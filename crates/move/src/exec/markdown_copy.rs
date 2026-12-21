use super::{copy_of, placement, refer_kept, Copyable, ExecError, Journal, Placement};

use std::collections::BTreeMap;

use anyterm_core::body_link;

use anyterm_core::mention::{self};

use anyterm_core::plan::Plan;

use anyterm_core::ObjectId;

use crate::log::Record;

/// The source's markdown with each mention's markup put back, pointing where
/// `mention_target` says. The targets of moved objects are copies made earlier.
pub(super) fn copy_markdown(
    plan: &Plan,
    source: &Copyable,
    copies: &BTreeMap<ObjectId, ObjectId>,
) -> Result<String, ExecError> {
    let mut placed = Vec::with_capacity(source.mentions.len());
    for mention in &source.mentions {
        // A Reference is written as plain text. A `<mention>` to an object of the source
        // is unresolved in the target, and every later PATCH of the copy is refused (422).
        let target = if plan.references.contains(&mention.object) {
            None
        } else {
            mention_target(plan, copies, &source.id, &mention.object)?
        };
        placed.push((mention.text.clone(), target));
    }
    let mut links = Vec::with_capacity(source.body_links.len());
    for (index, target) in source.body_links.iter().enumerate() {
        let token = match placement(plan, &source.id, target)? {
            // A Reference is already written in the text by `refer_kept`.
            Placement::Dropped | Placement::Referenced => None,
            Placement::Moved | Placement::Kept => Some(body_token(index)),
        };
        links.push((target.clone(), token));
    }
    let markdown = file_links_placed(plan, source, copies, &source.markdown);
    let body = mention::place(&markdown, &placed).map_err(|text| ExecError::MentionNotFound {
        object: source.id.clone(),
        text,
    })?;
    let mut body = body_link::place(&refer_kept(plan, source, &body), &links);
    // A link the body does not show in its place goes at the end, so it is not lost.
    for token in links.iter().filter_map(|(_, token)| token.as_ref()) {
        if !body.contains(token.as_str()) {
            body.push_str(&format!("\n\n{token}\n\n"));
        }
    }
    Ok(body)
}

/// The paragraph the copy is made with where a body link goes. The link block
/// replaces it once the copy exists, so the link keeps its place in the body.
pub(super) fn body_token(index: usize) -> String {
    format!("ANYTERM-BODY-LINK-{index}")
}

/// The body of the copy as blocks, in the source's order (`Copyable::blocks`). A text
/// block keeps its kind and its markup, with each mention pointed where `mention_target`
/// says. A link block becomes a placeholder paragraph that `write_body_links` replaces
/// with the link block, or the link's text when the plan drops it, or a markdown link
/// when it is kept as a Reference. Other fields of a block are kept as read.
pub(super) fn copy_blocks(
    plan: &Plan,
    source: &Copyable,
    copies: &BTreeMap<ObjectId, ObjectId>,
) -> Result<Vec<serde_json::Value>, ExecError> {
    let mut pointing = BTreeMap::new();
    for mention in &source.mentions {
        let target = if plan.references.contains(&mention.object) {
            None
        } else {
            mention_target(plan, copies, &source.id, &mention.object)?
        };
        pointing.insert(mention.object.clone(), target);
    }
    let mut blocks = Vec::with_capacity(source.blocks.len());
    for block in &source.blocks {
        if block.get("type").and_then(serde_json::Value::as_str) == Some("link") {
            blocks.extend(link_block(plan, source, block)?);
        } else if anyterm_backend::is_file_block(block) {
            blocks.extend(file_block(plan, source, copies, block)?);
        } else {
            blocks.push(block_with_text(block, &pointing));
        }
    }
    Ok(blocks)
}

/// A file block with its file placed: the copy of a moved file, or the id of a file
/// already in the target. None when the file is dropped, so the block is left out.
fn file_block(
    plan: &Plan,
    source: &Copyable,
    copies: &BTreeMap<ObjectId, ObjectId>,
    block: &serde_json::Value,
) -> Result<Option<serde_json::Value>, ExecError> {
    let Some(target) = block.get("object_id").and_then(serde_json::Value::as_str) else {
        return Ok(Some(block.clone()));
    };
    let target = ObjectId::new(target);
    match placement(plan, &source.id, &target)? {
        Placement::Moved => {
            let mut placed = block.clone();
            placed["object_id"] = serde_json::json!(copy_of(copies, &target)?.as_str());
            Ok(Some(placed))
        }
        Placement::Kept => Ok(Some(block.clone())),
        Placement::Dropped => Ok(None),
        Placement::Referenced => Err(ExecError::Unplanned {
            copy: source.id.clone(),
            target,
        }),
    }
}

/// The source's markdown with each file link pointed at the copy of its file. A kept
/// file keeps its id, and a file with no copy yet is left as it is. A dropped file's
/// line is left out, as its block is.
pub(super) fn file_links_placed(
    plan: &Plan,
    source: &Copyable,
    copies: &BTreeMap<ObjectId, ObjectId>,
    markdown: &str,
) -> String {
    let mut text = markdown.to_owned();
    for target in anyterm_backend::file_block_targets(&source.blocks) {
        // The link is `.../file/<id>`, so the id is matched with its path, not alone.
        let link = format!("/file/{target}");
        if plan.to_move.contains(&target) {
            if let Some(copy) = copies.get(&target) {
                text = text.replace(&link, &format!("/file/{copy}"));
            }
        } else if plan.dropped.contains(&target) {
            text = text
                .lines()
                .filter(|line| !line.contains(&link))
                .collect::<Vec<_>>()
                .join("\n");
        }
    }
    text
}

/// The paragraph that stands for a link block in the copy: the placeholder for a link
/// to a moved or kept object, the text of a dropped link, or the markdown link of a
/// Reference. None when the marked body has no text for a dropped or kept-as-Reference
/// link, which is how the markdown copy left it out.
fn link_block(
    plan: &Plan,
    source: &Copyable,
    block: &serde_json::Value,
) -> Result<Option<serde_json::Value>, ExecError> {
    let Some(target) = block.get("object_id").and_then(serde_json::Value::as_str) else {
        return Ok(None);
    };
    let target = ObjectId::new(target);
    let text = match placement(plan, &source.id, &target)? {
        Placement::Moved | Placement::Kept => {
            let index = source
                .body_links
                .iter()
                .position(|link| link == &target)
                .ok_or_else(|| ExecError::Unplanned {
                    copy: source.id.clone(),
                    target: target.clone(),
                })?;
            body_token(index)
        }
        Placement::Dropped => match body_link::label_of(&source.markdown, &target) {
            Some(label) => label,
            None => return Ok(None),
        },
        Placement::Referenced => match body_link::label_of(&source.markdown, &target) {
            Some(label) => format!(
                "[{label}](anytype://object?objectId={target}&spaceId={})",
                plan.source
            ),
            None => return Ok(None),
        },
    };
    Ok(Some(paragraph(&text)))
}

/// A paragraph block holding `text`.
fn paragraph(text: &str) -> serde_json::Value {
    serde_json::json!({ "type": "paragraph", "text": text })
}

/// `block` with its text, if it has any, relinked to where each mention points.
fn block_with_text(
    block: &serde_json::Value,
    pointing: &BTreeMap<ObjectId, Option<ObjectId>>,
) -> serde_json::Value {
    let mut block = block.clone();
    if let Some(text) = block.get("text").and_then(serde_json::Value::as_str) {
        let relinked = mention::relink(text, |object| pointing.get(object).cloned().flatten());
        block["text"] = serde_json::json!(relinked);
    }
    block
}

/// Where a mention of a moved object points in the target: at the copy of a
/// moved object, at the same object when it stays where it is, or nowhere when
/// the plan drops it (the text stays).
pub(super) fn mention_target(
    plan: &Plan,
    copies: &BTreeMap<ObjectId, ObjectId>,
    owner: &ObjectId,
    target: &ObjectId,
) -> Result<Option<ObjectId>, ExecError> {
    if plan.to_move.contains(target) {
        return Ok(Some(copy_of(copies, target)?.clone()));
    }
    if plan.already_in_target.contains(target) || plan.references.contains(target) {
        return Ok(Some(target.clone()));
    }
    if plan.dropped.contains(target) {
        return Ok(None);
    }
    Err(ExecError::Unplanned {
        copy: owner.clone(),
        target: target.clone(),
    })
}

/// Logs what a copy's mentions do that a link would not: a mention kept as a
/// reference, or dropped to plain text.
pub(super) fn log_mentions<J: Journal>(
    journal: &mut J,
    plan: &Plan,
    source: &Copyable,
    new: &ObjectId,
) -> Result<(), ExecError> {
    for mention in &source.mentions {
        if plan.references.contains(&mention.object) {
            journal.append(&Record::KeptLink {
                object: new.to_string(),
                target_old: mention.object.to_string(),
            })?;
        } else if plan.dropped.contains(&mention.object) {
            journal.append(&Record::Drop {
                object_old: source.id.to_string(),
                object_new: new.to_string(),
                target_old: mention.object.to_string(),
            })?;
        }
    }
    Ok(())
}
