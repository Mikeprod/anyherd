//! Planning the command's move: the ids, the spaces, the reads, the held-out plan and the
//! duplicates the run would need answered.

use std::collections::BTreeMap;

use anyherd_backend::Backend;
use anyherd_core::access::{KeyAccess, Permission};
use anyherd_core::plan::{hold_out, Plan};
use anyherd_core::{ObjectId, Space, SpaceId};
use anyherd_move::input::{build_plan, vias_of};
use anyherd_move::{find_target_matches, Copyable, Duplicate, ReusedFile};
use anyhow::{bail, Result};

use super::ids::{merge, parse_lines, select};
use super::report::ReusedLine;
use super::schema::schema_check;
use super::{DuplicateLine, HeldLine, MoveLine, Report};

/// The plan and what the run needs from the same reads: the held-out plan and
/// its roots, the source space, and the duplicates the run would need answered.
pub struct Prepared {
    pub report: Report,
    pub plan: Plan,
    pub roots: Vec<ObjectId>,
    pub source: SpaceId,
    pub duplicates: Vec<Duplicate>,
}

/// Plans the move: the reads, the type check and the held-out plan.
pub async fn prepare<B: Backend>(
    backend: &B,
    from: &str,
    to: &str,
    ids: &[String],
    file: Option<&str>,
) -> Result<Prepared> {
    let spaces = backend.spaces().await?;
    let source = resolve_space(&spaces, from)?;
    let target = resolve_space(&spaces, to)?;
    let access = backend.key_access().await.unwrap_or_default();
    refuse_read_only(&access, source, target)?;
    let (from_file, skipped_other_space) = file_ids(file, source)?;
    let all_ids = merge(ids, from_file);
    if all_ids.is_empty() {
        bail!("no object ids: give ids on the command line, or in --ids-file");
    }
    let roots: Vec<ObjectId> = all_ids
        .iter()
        .map(|id| ObjectId::new(id.as_str()))
        .collect();
    let (plan, sources) = build_plan(backend, &source.id, &target.id, &roots).await?;
    let check = schema_check(backend, &source.id, &target.id, &sources).await?;
    let held = held_lines(&plan.to_move, &sources, &check.refused);
    let held_ids: Vec<ObjectId> = held
        .iter()
        .map(|line| ObjectId::new(line.id.as_str()))
        .collect();
    // The copy holds these out too, so the plan shown is the one that would run.
    let (plan, roots) = hold_out(&plan, &roots, &held_ids);
    let matches = find_target_matches(backend, &plan, &sources, &BTreeMap::new()).await?;
    let report = Report {
        source: source.name.clone(),
        target: target.name.clone(),
        moves: move_lines(&roots, &plan, &sources),
        already_in_target: plan.already_in_target.iter().map(id_text).collect(),
        in_bin: plan.in_bin.iter().map(id_text).collect(),
        dropped: plan
            .dropped
            .iter()
            .filter(|id| !plan.in_bin.contains(id))
            .map(id_text)
            .collect(),
        held,
        duplicates: matches.duplicates.iter().map(duplicate_line).collect(),
        reused: matches.reused_files.iter().map(reused_line).collect(),
        schema: check.steps,
        skipped_other_space,
    };
    Ok(Prepared {
        report,
        plan,
        roots,
        source: source.id.clone(),
        duplicates: matches.duplicates,
    })
}

/// A move writes to both spaces, so both must be writable. When the permissions cannot
/// be read the move goes on, and Anytype refuses the write itself.
pub(super) fn refuse_read_only(access: &KeyAccess, source: &Space, target: &Space) -> Result<()> {
    for space in [source, target] {
        if access.of(&space.id) == Permission::Read {
            bail!(
                "your key can only read \"{}\", and a move writes to both spaces. Nothing was changed.",
                space.name
            );
        }
    }
    Ok(())
}

/// The ids from the file that belong to the source, and how many rows named
/// another space. No file means no ids.
pub(super) fn file_ids(text: Option<&str>, source: &Space) -> Result<(Vec<String>, usize)> {
    let text = match text {
        Some(text) => text,
        None => return Ok((Vec::new(), 0)),
    };
    let lines = parse_lines(text).map_err(|error| anyhow::anyhow!("the ids file: {error}"))?;
    let picked = select(&lines, &source.name, source.id.as_str());
    Ok((picked.ids, picked.other_space))
}

/// The moved objects whose type is refused, each with the reason. In plan order.
pub(super) fn held_lines(
    to_move: &[ObjectId],
    sources: &[Copyable],
    refused: &[(String, String)],
) -> Vec<HeldLine> {
    to_move
        .iter()
        .filter_map(|id| sources.iter().find(|copy| &copy.id == id))
        .filter_map(|copy| {
            let (_, reason) = refused.iter().find(|(key, _)| *key == copy.type_key)?;
            Some(HeldLine {
                id: id_text(&copy.id),
                name: copy.name.clone(),
                type_key: copy.type_key.clone(),
                reason: reason.clone(),
            })
        })
        .collect()
}

/// The space an id or a name picks. An id wins over a name. A name that two
/// spaces share is refused, since the command would not know which one to use.
pub fn resolve_space<'a>(spaces: &'a [Space], text: &str) -> Result<&'a Space> {
    if let Some(space) = spaces.iter().find(|space| space.id.as_str() == text) {
        return Ok(space);
    }
    let named: Vec<&Space> = spaces.iter().filter(|space| space.name == text).collect();
    match named.as_slice() {
        [space] => Ok(space),
        [] => bail!("no space is named or has the id {text}"),
        _ => bail!("more than one space is named {text}; use its id"),
    }
}

pub(super) fn id_text(id: &ObjectId) -> String {
    id.as_str().to_owned()
}

/// Each moved object, with its reason: selected, or the first link that puts it in
/// the plan, read from the copies that link to it.
pub(super) fn move_lines(roots: &[ObjectId], plan: &Plan, sources: &[Copyable]) -> Vec<MoveLine> {
    plan.to_move
        .iter()
        .filter_map(|id| sources.iter().find(|copy| &copy.id == id))
        .map(|copy| MoveLine {
            id: id_text(&copy.id),
            name: copy.name.clone(),
            type_key: copy.type_key.clone(),
            reason: reason(roots, &copy.id, sources),
        })
        .collect()
}

pub(super) fn reason(roots: &[ObjectId], id: &ObjectId, sources: &[Copyable]) -> String {
    if roots.contains(id) {
        return "selected".to_owned();
    }
    for linker in sources {
        if let Some((_, via)) = vias_of(linker).into_iter().find(|(to, _)| to == id) {
            return format!("linked from {} ({via})", linker.name);
        }
    }
    "linked".to_owned()
}

pub(super) fn reused_line(file: &ReusedFile) -> ReusedLine {
    ReusedLine {
        id: id_text(&file.source),
        name: file.name.clone(),
    }
}

pub(super) fn duplicate_line(duplicate: &Duplicate) -> DuplicateLine {
    DuplicateLine {
        name: duplicate.name.clone(),
        type_key: duplicate.type_key.clone(),
        existing: duplicate.existing.len(),
    }
}
