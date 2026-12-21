//! The TUI's part of the copy run: the checks the copy screen shows before a run
//! (duplicates and template conflicts). The run itself is `anyterm_move::copy_run`.

use anyterm_backend::Backend;
use anyterm_core::plan::Plan;
use anyterm_core::SpaceId;
use anyterm_move::copy_run::{exec_text, ObjectNames};
use anyterm_move::{
    find_default_conflicts, find_target_matches, find_template_conflicts, input, ExecError,
};

use crate::update::ObjectFailure;

pub(crate) use anyterm_move::copy_run::{data_home, unix_seconds};

/// The moved objects that would duplicate an object already in the target, and the
/// moved templates that conflict with one, for the copy screen to ask about. Reads
/// only.
pub(super) async fn checks_of<B: Backend>(
    backend: &B,
    source: &SpaceId,
    plan: &Plan,
    names: &ObjectNames,
) -> Result<crate::copy_flow::TargetChecks, ObjectFailure> {
    let sources = input::read_sources(backend, source, plan)
        .await
        .map_err(|error| check_failure(error, names))?;
    let matches = find_target_matches(backend, plan, &sources, &std::collections::BTreeMap::new())
        .await
        .map_err(|error| check_failure(error, names))?;
    let templates = find_template_conflicts(backend, plan, &sources)
        .await
        .map_err(|error| check_failure(error, names))?;
    let defaults = find_default_conflicts(backend, plan, &sources)
        .await
        .map_err(|error| check_failure(error, names))?;
    Ok(crate::copy_flow::TargetChecks {
        duplicates: matches.duplicates,
        reused_files: matches.reused_files,
        templates,
        defaults,
    })
}

/// The failure of a check, naming the object it was for when the error says which.
fn check_failure(error: ExecError, names: &ObjectNames) -> ObjectFailure {
    match error {
        ExecError::OnObject { object, error } => ObjectFailure {
            object: Some(object),
            text: exec_text(&error, names),
        },
        other => ObjectFailure {
            object: None,
            text: exec_text(&other, names),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_error_that_names_an_object_keeps_it_for_the_notice() {
        let object = anyterm_core::ObjectId::new("obj-1");
        let error = anyterm_move::ExecError::Undecided(1).for_object(&object);

        let failure = super::check_failure(error, &ObjectNames::new());

        assert_eq!(failure.object, Some(object));
        assert_eq!(failure.text, "the plan still has 1 undecided dependencies");
    }

    #[test]
    fn a_check_error_with_no_object_has_no_object_to_name() {
        let failure =
            super::check_failure(anyterm_move::ExecError::Undecided(2), &ObjectNames::new());

        assert_eq!(failure.object, None);
        assert_eq!(failure.text, "the plan still has 2 undecided dependencies");
    }

    #[test]
    fn a_run_that_could_not_read_its_objects_shows_a_count_not_their_ids() {
        let ids = vec![
            anyterm_core::ObjectId::new("ghost-1"),
            anyterm_core::ObjectId::new("ghost-2"),
        ];

        let text = exec_text(
            &anyterm_move::ExecError::NeedsFetch(ids),
            &ObjectNames::new(),
        );

        assert_eq!(
            text,
            "2 objects could not be read, so the move cannot run. Nothing was written."
        );
        assert!(!text.contains("ghost"), "{text}");
    }

    #[test]
    fn a_run_that_could_not_read_one_object_says_object_in_the_singular() {
        let ids = vec![anyterm_core::ObjectId::new("ghost-1")];

        let text = exec_text(
            &anyterm_move::ExecError::NeedsFetch(ids),
            &ObjectNames::new(),
        );

        assert!(text.starts_with("1 object could not be read"), "{text}");
    }
}
