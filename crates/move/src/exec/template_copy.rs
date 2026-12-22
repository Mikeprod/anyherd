//! Templates in a move (`docs/OPEN-QUESTIONS.md`, question 12). A moved template is copied as a new object with its blocks and
//! values. A target template with the same name, type, values and blocks is reused
//! instead. A target template with the same name and type but other content is a
//! conflict: the user decides it on the copy screen (copy it as new, or drop it),
//! and the run refuses it before any write unless the user chose to copy it as new.
//! The source's default becomes the target's default only when the target has none,
//! and an existing default is never replaced silently.

use std::collections::BTreeMap;

use super::{
    copy_of, now_secs, source_for, Copyable, DefaultConflict, DefaultDecision, ExecError, Journal,
    TemplateData,
};

use anyherd_backend::Backend;

use anyherd_core::plan::Plan;

use anyherd_core::{ObjectId, PropertyValue, SpaceId};

use serde_json::Value;

use crate::log::Record;

/// How the target stands for one source template.
#[derive(Debug, PartialEq)]
pub(super) enum TemplateMatch {
    /// The target has the same template already, with this id.
    Same(ObjectId),
    /// The target has a template with this name and type, and other content. The id
    /// is the first such template.
    Differs(ObjectId),
    /// The target has no template with this name and type.
    Absent,
}

/// A moved template whose name and type match a target template with other content.
/// The copy screen shows it, so the user can copy it as new or drop it.
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateConflict {
    pub source: ObjectId,
    pub name: String,
    pub type_key: String,
    /// The moved template's markdown, and the target template's.
    pub moved: String,
    pub there: String,
    /// The values the move sets that the target template does not hold the same.
    pub values: Vec<ValueDiff>,
}

/// One value of a template: what the move sets, and what the target holds.
#[derive(Debug, Clone, PartialEq)]
pub struct ValueDiff {
    pub key: String,
    pub moved: PropertyValue,
    pub there: Option<PropertyValue>,
}

fn template_data(source: &Copyable) -> Result<&TemplateData, ExecError> {
    source
        .template
        .as_ref()
        .ok_or_else(|| ExecError::MissingSource(source.id.clone()))
}

/// The blocks with their ids and trailing spaces left out, so two documents compare
/// by content. Ids are per document, and the API adds spaces the user did not type.
pub(super) fn normalized_blocks(blocks: &Value) -> Value {
    let mut out = blocks.clone();
    for block in out.as_array_mut().into_iter().flatten() {
        let Some(map) = block.as_object_mut() else {
            continue;
        };
        map.remove("id");
        if let Some(Value::String(text)) = map.get_mut("text") {
            *text = text.trim_end().to_owned();
        }
    }
    out
}

/// Whether a target template has the source's values and blocks.
async fn same_content<B: Backend>(
    backend: &B,
    target: &SpaceId,
    candidate: &ObjectId,
    source: &Copyable,
    data: &TemplateData,
) -> Result<bool, ExecError> {
    let stored = backend.object_properties(target, candidate).await?;
    let values_same = source
        .scalars
        .iter()
        .all(|(key, value)| stored.get(key) == Some(value));
    if !values_same {
        return Ok(false);
    }
    let document = backend.read_template(target, candidate).await?;
    Ok(normalized_blocks(&document.blocks) == normalized_blocks(&data.blocks))
}

/// The target's template for a source template: the same one, a different one with
/// its name and type, or none. Reads only.
pub(super) async fn template_match<B: Backend>(
    backend: &B,
    target: &SpaceId,
    source: &Copyable,
) -> Result<TemplateMatch, ExecError> {
    let data = template_data(source)?;
    let mut first_named: Option<ObjectId> = None;
    for candidate in backend.objects(target, Some("template")).await? {
        let same_name_and_type = candidate.name == source.name
            && candidate.template_for.as_deref() == Some(data.template_for.as_str());
        if !same_name_and_type {
            continue;
        }
        if same_content(backend, target, &candidate.id, source, data).await? {
            return Ok(TemplateMatch::Same(candidate.id));
        }
        first_named.get_or_insert(candidate.id);
    }
    Ok(match first_named {
        Some(id) => TemplateMatch::Differs(id),
        None => TemplateMatch::Absent,
    })
}

/// The target template a source template is reused as, when the target has one with
/// the same name, type, property values and content: the same match the copy uses
/// (`template_match`). `None` when there is none, or the object is not a template.
/// The review plans the reuse without asking. Reads only.
pub async fn identical_template<B: Backend>(
    backend: &B,
    source: &SpaceId,
    target: &SpaceId,
    id: &ObjectId,
) -> Result<Option<ObjectId>, ExecError> {
    let keys = crate::input::reference_keys(backend, source).await?;
    let copyable = crate::input::read_copyable(backend, source, id, &keys).await?;
    if copyable.type_key != "template" {
        return Ok(None);
    }
    Ok(match template_match(backend, target, &copyable).await? {
        TemplateMatch::Same(twin) => Some(twin),
        TemplateMatch::Differs(_) | TemplateMatch::Absent => None,
    })
}

/// The conflicts of the moved templates, for the copy screen to decide. Reads only.
pub async fn find_template_conflicts<B: Backend>(
    backend: &B,
    plan: &Plan,
    sources: &[Copyable],
) -> Result<Vec<TemplateConflict>, ExecError> {
    let mut found = Vec::new();
    for id in &plan.to_move {
        let source = source_for(sources, id)?;
        if source.type_key != "template" {
            continue;
        }
        let matched = template_match(backend, &plan.target, source)
            .await
            .map_err(|error| error.for_object(id))?;
        if let TemplateMatch::Differs(there) = matched {
            let conflict = conflict(backend, plan, source, &there)
                .await
                .map_err(|error| error.for_object(id))?;
            found.push(conflict);
        }
    }
    Ok(found)
}

async fn conflict<B: Backend>(
    backend: &B,
    plan: &Plan,
    source: &Copyable,
    there: &ObjectId,
) -> Result<TemplateConflict, ExecError> {
    let stored: BTreeMap<String, PropertyValue> =
        backend.object_properties(&plan.target, there).await?;
    let values = source
        .scalars
        .iter()
        .filter(|(key, value)| stored.get(*key) != Some(*value))
        .map(|(key, value)| ValueDiff {
            key: key.clone(),
            moved: value.clone(),
            there: stored.get(key).cloned(),
        })
        .collect();
    Ok(TemplateConflict {
        source: source.id.clone(),
        name: source.name.clone(),
        type_key: template_data(source)?.template_for.clone(),
        moved: source.markdown.clone(),
        there: backend.object_markdown(&plan.target, there).await?,
        values,
    })
}

/// Refuses the run before any write when a moved template cannot be copied as the
/// plan says: the target has another template with its name and type that the user
/// did not confirm as new, or a moved default would replace the target's default
/// without the user's answer. Reads only.
pub(super) async fn refuse_template_conflicts<B: Backend>(
    backend: &B,
    plan: &Plan,
    sources: &[Copyable],
    confirmed: &[ObjectId],
    defaults: &[DefaultDecision],
) -> Result<(), ExecError> {
    for id in &plan.to_move {
        let source = source_for(sources, id)?;
        if source.type_key != "template" {
            continue;
        }
        let data = template_data(source)?;
        let matched = match template_match(backend, &plan.target, source).await? {
            TemplateMatch::Differs(_) if !confirmed.contains(id) => {
                return Err(ExecError::TemplateDiffers {
                    name: source.name.clone(),
                    type_key: data.template_for.clone(),
                })
            }
            TemplateMatch::Same(existing) => Some(existing),
            TemplateMatch::Differs(_) | TemplateMatch::Absent => None,
        };
        if !data.is_default {
            continue;
        }
        if let Some(conflict) = default_conflict(backend, plan, source, matched).await? {
            if !answered(defaults, &conflict) {
                return Err(ExecError::DefaultUndecided {
                    type_key: conflict.type_key,
                    current: conflict.current_name,
                    name: conflict.name,
                });
            }
        }
    }
    Ok(())
}

/// Whether the user answered this conflict, about the default the user saw.
fn answered(defaults: &[DefaultDecision], conflict: &DefaultConflict) -> bool {
    defaults
        .iter()
        .any(|decision| decision.source == conflict.source && decision.current == conflict.current)
}

/// The moved default templates that would replace the target's default, for the copy
/// screen to ask about. Reads only.
pub async fn find_default_conflicts<B: Backend>(
    backend: &B,
    plan: &Plan,
    sources: &[Copyable],
) -> Result<Vec<DefaultConflict>, ExecError> {
    let mut found = Vec::new();
    for id in &plan.to_move {
        let source = source_for(sources, id)?;
        if source.type_key != "template" || !template_data(source)?.is_default {
            continue;
        }
        let matched = template_match(backend, &plan.target, source)
            .await
            .map_err(|error| error.for_object(id))?;
        let matched = match matched {
            TemplateMatch::Same(existing) => Some(existing),
            TemplateMatch::Differs(_) | TemplateMatch::Absent => None,
        };
        let conflict = default_conflict(backend, plan, source, matched)
            .await
            .map_err(|error| error.for_object(id))?;
        found.extend(conflict);
    }
    Ok(found)
}

/// The target's default for the type, when it is some other template than the one
/// the moved default would be (`matched`, the target template it is reused as).
async fn default_conflict<B: Backend>(
    backend: &B,
    plan: &Plan,
    source: &Copyable,
    matched: Option<ObjectId>,
) -> Result<Option<DefaultConflict>, ExecError> {
    let data = template_data(source)?;
    let Some(current) = backend
        .template_default(&plan.target, &data.template_for)
        .await?
    else {
        return Ok(None);
    };
    if matched.as_ref() == Some(&current) {
        return Ok(None);
    }
    let current_name = template_name(backend, &plan.target, &current).await?;
    Ok(Some(DefaultConflict {
        source: source.id.clone(),
        name: source.name.clone(),
        type_key: data.template_for.clone(),
        current,
        current_name,
    }))
}

/// Copies one moved template, or reuses the target's identical one. A conflicting
/// template is copied as new only when the user confirmed it. Returns true when it
/// was reused. The intent is logged before the create, as for other objects.
pub(super) async fn copy_template<B: Backend, J: Journal>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    source: &Copyable,
    copies: &mut BTreeMap<ObjectId, ObjectId>,
    confirmed: &[ObjectId],
) -> Result<bool, ExecError> {
    let data = template_data(source)?;
    match template_match(backend, &plan.target, source).await? {
        TemplateMatch::Same(existing) => {
            journal.append(&Record::Reuse {
                old: source.id.to_string(),
                new: existing.to_string(),
            })?;
            copies.insert(source.id.clone(), existing);
            Ok(true)
        }
        TemplateMatch::Differs(_) if !confirmed.contains(&source.id) => {
            Err(ExecError::TemplateDiffers {
                name: source.name.clone(),
                type_key: data.template_for.clone(),
            })
        }
        TemplateMatch::Differs(_) | TemplateMatch::Absent => {
            journal.append(&Record::CopyIntent {
                old: source.id.to_string(),
                type_key: source.type_key.clone(),
                at: now_secs(),
            })?;
            let new = backend
                .create_template(
                    &plan.target,
                    &data.template_for,
                    &source.name,
                    &source.scalars,
                    &data.blocks,
                )
                .await?;
            journal.append(&Record::Copy {
                old: source.id.to_string(),
                new: new.to_string(),
            })?;
            copies.insert(source.id.clone(), new);
            Ok(false)
        }
    }
}

/// Copies or reuses every moved template, before any object is copied, so an object's
/// `source_object` can name a template that exists in the target (DESIGN.md section 7,
/// step 2). `progress` is called after each template. Returns how many were made and
/// how many reused.
pub(super) async fn copy_templates<B: Backend, J: Journal, P: FnMut(usize, usize)>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    sources: &[Copyable],
    confirmed: &[ObjectId],
    copies: &mut BTreeMap<ObjectId, ObjectId>,
    progress: &mut P,
) -> Result<(usize, usize), ExecError> {
    let (mut made, mut reused) = (0, 0);
    let total = plan.to_move.len();
    for id in &plan.to_move {
        if copies.contains_key(id) {
            continue;
        }
        let source = source_for(sources, id)?;
        if source.type_key != "template" {
            continue;
        }
        if copy_template(backend, journal, plan, source, copies, confirmed).await? {
            reused += 1;
        } else {
            made += 1;
        }
        progress(copies.len(), total);
    }
    Ok((made, reused))
}

/// Makes the copy of each default template the default of its type in the target.
/// Runs after the copies, so a resumed run sets it too. When the target has another
/// default, the copy replaces it only if the user answered so, about that default;
/// an answer to keep it leaves the target's default alone. A default that changed
/// since the answer is not replaced.
pub(super) async fn set_template_defaults<B: Backend>(
    backend: &B,
    plan: &Plan,
    sources: &[Copyable],
    copies: &BTreeMap<ObjectId, ObjectId>,
    defaults: &[DefaultDecision],
) -> Result<(), ExecError> {
    for id in &plan.to_move {
        let source = source_for(sources, id)?;
        let Some(data) = source.template.as_ref().filter(|data| data.is_default) else {
            continue;
        };
        let copy = copy_of(copies, id)?;
        let current = backend
            .template_default(&plan.target, &data.template_for)
            .await?;
        let Some(existing) = current else {
            backend
                .set_default_template(&plan.target, &data.template_for, copy)
                .await?;
            continue;
        };
        if &existing == copy {
            continue;
        }
        let decision = defaults
            .iter()
            .find(|decision| &decision.source == id && decision.current == existing);
        match decision {
            Some(decision) if decision.replace => {
                backend
                    .set_default_template(&plan.target, &data.template_for, copy)
                    .await?;
            }
            Some(_) => {}
            None => {
                let current_name = template_name(backend, &plan.target, &existing).await?;
                return Err(ExecError::DefaultUndecided {
                    type_key: data.template_for.clone(),
                    current: current_name,
                    name: source.name.clone(),
                });
            }
        }
    }
    Ok(())
}

/// The name of a target template, or its id when it is not listed.
async fn template_name<B: Backend>(
    backend: &B,
    target: &SpaceId,
    id: &ObjectId,
) -> Result<String, ExecError> {
    Ok(backend
        .objects(target, Some("template"))
        .await?
        .into_iter()
        .find(|template| &template.id == id)
        .map_or_else(|| id.to_string(), |template| template.name))
}
