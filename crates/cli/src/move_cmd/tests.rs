use super::*;

use anyherd_core::schema::{PropertyDef, SchemaError, SchemaStep};
use anyherd_core::{ObjectId, Space, SpaceId};
use anyherd_move::Copyable;

use super::plan::held_lines;
use super::schema::{refusal_text, step_text};

fn space(id: &str, name: &str) -> Space {
    Space {
        id: SpaceId::new(id),
        name: name.to_owned(),
    }
}

#[test]
fn a_space_is_picked_by_its_id() {
    let spaces = vec![space("s1", "Work"), space("s2", "Archive")];
    assert_eq!(resolve_space(&spaces, "s2").unwrap().name, "Archive");
}

#[test]
fn a_space_is_picked_by_its_name_when_it_is_unique() {
    let spaces = vec![space("s1", "Work"), space("s2", "Archive")];
    assert_eq!(resolve_space(&spaces, "Work").unwrap().id.as_str(), "s1");
}

#[test]
fn an_id_wins_over_a_name_that_is_the_same_text() {
    let spaces = vec![space("Work", "Other"), space("s2", "Work")];
    assert_eq!(resolve_space(&spaces, "Work").unwrap().id.as_str(), "Work");
}

#[test]
fn a_name_shared_by_two_spaces_is_refused() {
    let spaces = vec![space("s1", "Work"), space("s2", "Work")];
    let error = resolve_space(&spaces, "Work").unwrap_err().to_string();
    assert!(error.contains("more than one space"), "{error}");
}

#[test]
fn an_unknown_space_is_refused() {
    let spaces = vec![space("s1", "Work")];
    let error = resolve_space(&spaces, "Nope").unwrap_err().to_string();
    assert!(error.contains("no space"), "{error}");
}

#[test]
fn a_move_without_dry_run_is_refused() {
    assert!(require_dry_run(false).is_err());
    assert!(require_dry_run(true).is_ok());
}

#[test]
fn the_report_names_each_section_and_its_reason() {
    let report = Report {
        source: "Work".into(),
        target: "Archive".into(),
        moves: vec![
            MoveLine {
                id: "o1".into(),
                name: "Buy milk".into(),
                type_key: "task".into(),
                reason: "selected".into(),
            },
            MoveLine {
                id: "o2".into(),
                name: "Shopping".into(),
                type_key: "note".into(),
                reason: "linked from Buy milk (property project)".into(),
            },
        ],
        already_in_target: vec!["o3".into()],
        in_bin: vec![],
        dropped: vec!["o4".into()],
        held: vec![],
        duplicates: vec![DuplicateLine {
            name: "Buy milk".into(),
            type_key: "task".into(),
            existing: 1,
        }],
        reused: vec![],
        schema: vec!["create property project (objects)".into()],
        skipped_other_space: 0,
    };
    let text = format(&report, false);
    assert!(text.starts_with("Dry run from \"Work\" to \"Archive\". Nothing is written."));
    assert!(!text.contains("Skipped"));
    assert!(text.contains("Blocked: the command line cannot run this move."));
    assert!(text.contains("Will move (2):"));
    assert!(text.contains("  Buy milk  task  selected"));
    assert!(text.contains("linked from Buy milk (property project)"));
    assert!(text.contains("Already in the target: 1"));
    assert!(text.contains("Links to objects no space can read, kept as plain text: 1"));
    assert!(text.contains("    Buy milk [task]: 1 existing"));
    assert!(text.contains("    create property project (objects)"));
    assert!(
        !text.contains("o1"),
        "ids stay hidden without --show-ids: {text}"
    );
}

#[test]
fn a_ready_move_says_the_confirm_count() {
    let report = Report {
        source: "Work".into(),
        target: "Archive".into(),
        moves: vec![MoveLine {
            id: "o1".into(),
            name: "Buy milk".into(),
            type_key: "task".into(),
            reason: "selected".into(),
        }],
        ..Report::default()
    };
    let text = format(&report, false);
    assert!(text.contains(
        "Ready: 1 object to move. Run the same command with --confirm 1 in place of --dry-run"
    ));
    assert!(!text.contains("Blocked"));
}

#[test]
fn a_move_with_nothing_to_move_says_so() {
    let text = format(&Report::default(), false);
    assert!(text.contains("Nothing to move: every object is already in the target"));
    assert!(!text.contains("Will move"));
    assert!(!text.contains("Notes:"));
}

#[test]
fn ids_appear_in_the_tables_and_notes_only_with_show_ids() {
    let report = Report {
        source: "Work".into(),
        target: "Archive".into(),
        moves: vec![MoveLine {
            id: "o1".into(),
            name: "Buy milk".into(),
            type_key: "task".into(),
            reason: "selected".into(),
        }],
        already_in_target: vec!["o3".into()],
        ..Report::default()
    };
    let hidden = format(&report, false);
    assert!(!hidden.contains("o1") && !hidden.contains("o3"), "{hidden}");
    let shown = format(&report, true);
    assert!(shown.contains("ID"), "{shown}");
    assert!(shown.contains("o1"), "{shown}");
    assert!(shown.contains("Already in the target: 1: o3"), "{shown}");
}

#[test]
fn the_move_table_aligns_its_columns() {
    let report = Report {
        source: "Work".into(),
        target: "Archive".into(),
        moves: vec![
            MoveLine {
                id: "o1".into(),
                name: "Buy milk".into(),
                type_key: "task".into(),
                reason: "selected".into(),
            },
            MoveLine {
                id: "o2".into(),
                name: "Shopping list for the week".into(),
                type_key: "note".into(),
                reason: "linked from Buy milk (property project)".into(),
            },
        ],
        ..Report::default()
    };
    let text = format(&report, false);
    assert!(
        text.contains("  NAME                        TYPE  WHY\n"),
        "{text}"
    );
    assert!(
        text.contains("  Buy milk                    task  selected\n"),
        "{text}"
    );
    assert!(
        text.contains("  Shopping list for the week  note  linked from Buy milk"),
        "{text}"
    );
}

#[test]
fn a_blocked_move_names_the_duplicate_and_the_schema_step() {
    let report = Report {
        source: "Work".into(),
        target: "Archive".into(),
        duplicates: vec![DuplicateLine {
            name: "Buy milk".into(),
            type_key: "task".into(),
            existing: 1,
        }],
        schema: vec!["create property project (objects)".into()],
        ..Report::default()
    };
    let text = format(&report, false);
    assert!(text.contains("1 moved object would duplicate"), "{text}");
    assert!(
        text.contains("1 schema step the target must create first"),
        "{text}"
    );
}

#[test]
fn rows_of_other_spaces_in_the_ids_file_are_reported_as_skipped() {
    let report = Report {
        source: "Work".into(),
        target: "Archive".into(),
        skipped_other_space: 3,
        ..Report::default()
    };
    let text = format(&report, false);
    assert!(
        text.contains("Skipped 3 ids-file rows of other spaces; only the source's ids are used.")
    );
}

#[test]
fn empty_sections_are_left_out_of_the_report() {
    let text = format(&Report::default(), false);
    assert!(!text.contains("none"), "{text}");
    assert!(!text.contains("Held out"), "{text}");
    assert!(!text.contains("What blocks it"), "{text}");
}

#[test]
fn a_create_type_step_lists_its_properties() {
    let line = step_text(&SchemaStep::CreateType {
        key: "book".into(),
        name: "Book".into(),
        properties: vec![
            PropertyDef::new("author", "text"),
            PropertyDef::new("year", "text"),
        ],
        plural_name: None,
    });
    assert_eq!(line, "create type book (Book) with properties author, year");
}

fn copy(id: &str, type_key: &str) -> Copyable {
    Copyable {
        id: ObjectId::new(id),
        type_key: type_key.into(),
        name: format!("name of {id}"),
        markdown: String::new(),
        blocks: Vec::new(),
        scalars: Default::default(),
        references: Default::default(),
        body_links: vec![],
        mentions: vec![],
        members: vec![],
        template: None,
        icon: None,
    }
}

#[test]
fn a_refused_type_holds_out_only_its_moved_objects() {
    let to_move = vec![ObjectId::new("a"), ObjectId::new("b")];
    let sources = vec![copy("a", "task"), copy("b", "note")];
    let refused = vec![("task".to_owned(), "type task cannot be created".to_owned())];
    let held = held_lines(&to_move, &sources, &refused);
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].id, "a");
    assert_eq!(held[0].type_key, "task");
    assert_eq!(held[0].reason, "type task cannot be created");
}

#[test]
fn the_report_lists_held_objects_in_their_own_section() {
    let report = Report {
        held: vec![HeldLine {
            id: "o1".into(),
            name: "Buy milk".into(),
            type_key: "task".into(),
            reason: "type task cannot be created: property due is date in the target".into(),
        }],
        ..Report::default()
    };
    let text = format(&report, false);
    assert!(
        text.contains("Held out, the target cannot create their type (1):"),
        "{text}"
    );
    assert!(
        text.contains("  Buy milk  task  type task cannot be created"),
        "{text}"
    );
    assert!(!text.contains("Will move"), "{text}");
}

#[test]
fn a_refused_type_says_the_move_holds_its_objects_out() {
    let line = refusal_text(
        "task",
        &SchemaError::FormatClash {
            key: "due".into(),
            have: "date".into(),
            want: "text".into(),
        },
    );
    assert!(line.starts_with("type task cannot be created: property due is date"));
    assert!(line.ends_with("the move holds its objects out"));
}

#[test]
fn a_permanent_run_says_the_originals_were_deleted_for_good() {
    let plan = Report {
        source: "from".into(),
        target: "to".into(),
        ..Report::default()
    };
    let done = ExecReport {
        copied: 2,
        deleted: vec![ObjectId::new("a"), ObjectId::new("b")],
        ..ExecReport::default()
    };
    let text = execution_text(&plan, 2, &done, "/log.jsonl", true);
    assert!(
        text.starts_with("Moved 2 of 2 objects from \"from\" to \"to\"."),
        "{text}"
    );
    assert!(text.contains("Deleted 2 originals for good."), "{text}");
    assert!(!text.contains("Bin"), "{text}");
}

#[test]
fn a_run_that_copies_fewer_than_planned_says_so() {
    let plan = Report {
        source: "from".into(),
        target: "to".into(),
        ..Report::default()
    };
    let done = ExecReport {
        copied: 1,
        ..ExecReport::default()
    };
    let text = execution_text(&plan, 2, &done, "/log.jsonl", false);
    assert!(text.starts_with("Moved 1 of 2 objects"), "{text}");
    assert!(!text.contains("originals"), "{text}");
}

#[test]
fn a_run_that_reuses_a_file_says_how_many_were_already_in_the_target() {
    let plan = Report {
        source: "from".into(),
        target: "to".into(),
        ..Report::default()
    };
    let done = ExecReport {
        copied: 1,
        reused: 1,
        ..ExecReport::default()
    };
    let text = execution_text(&plan, 2, &done, "/log.jsonl", false);
    assert!(
        text.starts_with("Moved 1 of 2 objects from \"from\" to \"to\", 1 already in the target."),
        "{text}"
    );
}

#[test]
fn a_dry_run_lists_a_reused_file_as_held_since_it_exists() {
    let report = Report {
        source: "Work".into(),
        target: "Archive".into(),
        moves: vec![MoveLine {
            id: "f1".into(),
            name: "report.pdf".into(),
            type_key: "file".into(),
            reason: "selected".into(),
        }],
        reused: vec![ReusedLine {
            id: "f1".into(),
            name: "report.pdf".into(),
        }],
        ..Report::default()
    };
    let text = format(&report, false);
    assert!(
        text.contains("Held since it already exists, not uploaded (1):"),
        "{text}"
    );
    assert!(text.contains("report.pdf"), "{text}");
    assert!(
        !report::has_blockers(&report),
        "a reused file is not a blocker"
    );
}

#[test]
fn a_bin_run_says_the_originals_were_archived() {
    let plan = Report {
        source: "from".into(),
        target: "to".into(),
        ..Report::default()
    };
    let done = ExecReport {
        copied: 1,
        deleted: vec![ObjectId::new("a")],
        ..ExecReport::default()
    };
    let text = execution_text(&plan, 1, &done, "/log.jsonl", false);
    assert!(
        text.contains(
            "Archived 1 original into the source Bin; restore them from the app if needed."
        ),
        "{text}"
    );
}

#[test]
fn a_move_from_or_to_a_read_only_space_is_refused() {
    use super::plan::refuse_read_only;
    use anyherd_core::access::{KeyAccess, Permission};

    let space = |id: &str, name: &str| anyherd_core::Space {
        id: anyherd_core::SpaceId::new(id),
        name: name.into(),
    };
    let (work, home) = (space("s1", "Work"), space("s2", "Home"));
    let access = KeyAccess {
        permission: Permission::ReadWrite,
        restricted: true,
        spaces: [
            (work.id.clone(), Permission::Read),
            (home.id.clone(), Permission::ReadWrite),
        ]
        .into_iter()
        .collect(),
    };
    for (source, target) in [(&work, &home), (&home, &work)] {
        let error = refuse_read_only(&access, source, target).unwrap_err();
        assert!(error.to_string().contains("only read \"Work\""), "{error}");
    }
    assert!(refuse_read_only(&access, &home, &home).is_ok());
    assert!(refuse_read_only(&KeyAccess::default(), &work, &home).is_ok());
}
