use super::*;

fn plain(id: &str) -> IdLine {
    IdLine {
        space: None,
        id: id.to_owned(),
    }
}

fn row(space: &str, id: &str) -> IdLine {
    IdLine {
        space: Some(space.to_owned()),
        id: id.to_owned(),
    }
}

#[test]
fn plain_ids_are_read_one_per_line() {
    let lines = parse_lines("obj-1\nobj-2\n").unwrap();
    assert_eq!(lines, vec![plain("obj-1"), plain("obj-2")]);
}

#[test]
fn blank_and_comment_lines_are_skipped_and_crlf_is_trimmed() {
    let text = "# picked by hand\r\n\r\n  obj-1  \r\n\r\nobj-2\r\n";
    let lines = parse_lines(text).unwrap();
    assert_eq!(lines, vec![plain("obj-1"), plain("obj-2")]);
}

#[test]
fn a_list_row_gives_its_space_and_id() {
    let lines = parse_lines("Work\tobj-1\tQuarterly review\n").unwrap();
    assert_eq!(lines, vec![row("Work", "obj-1")]);
}

#[test]
fn a_name_with_a_tab_keeps_the_rest_of_the_line() {
    // The name is not used, so it may hold anything after the second tab.
    let lines = parse_lines("Work\tobj-1\tA\tname\n").unwrap();
    assert_eq!(lines, vec![row("Work", "obj-1")]);
}

#[test]
fn a_line_with_two_tab_fields_is_refused_with_its_number() {
    let error = parse_lines("obj-1\nWork\tobj-2\n").unwrap_err();
    assert!(error.contains("line 2"), "{error}");
}

#[test]
fn a_list_row_with_an_empty_id_is_refused() {
    let error = parse_lines("Work\t\tno id\n").unwrap_err();
    assert!(error.contains("line 1"), "{error}");
}

#[test]
fn rows_of_the_source_space_are_kept_by_name_or_by_id() {
    let lines = vec![row("Work", "obj-1"), row("ws-id", "obj-2")];
    let by_name = select(&lines, "Work", "ws-id");
    assert_eq!(by_name.ids, vec!["obj-1", "obj-2"]);
    assert_eq!(by_name.other_space, 0);
}

#[test]
fn rows_of_another_space_are_counted_and_left_out() {
    let lines = vec![
        row("Work", "obj-1"),
        row("Personal", "obj-2"),
        row("Personal", "obj-3"),
    ];
    let picked = select(&lines, "Work", "ws-id");
    assert_eq!(picked.ids, vec!["obj-1"]);
    assert_eq!(picked.other_space, 2);
}

#[test]
fn plain_ids_are_kept_whatever_space_the_source_is() {
    let lines = vec![plain("obj-1"), row("Personal", "obj-2")];
    let picked = select(&lines, "Work", "ws-id");
    assert_eq!(picked.ids, vec!["obj-1"]);
    assert_eq!(picked.other_space, 1);
}

#[test]
fn an_id_given_twice_is_moved_once_in_first_order() {
    let lines = vec![plain("obj-2"), plain("obj-1"), plain("obj-2")];
    let picked = select(&lines, "Work", "ws-id");
    assert_eq!(picked.ids, vec!["obj-2", "obj-1"]);
}

#[test]
fn positional_ids_come_first_and_duplicates_are_dropped() {
    let positional = vec!["obj-1".to_owned(), "obj-3".to_owned()];
    let merged = merge(&positional, vec!["obj-2".to_owned(), "obj-1".to_owned()]);
    assert_eq!(merged, vec!["obj-1", "obj-3", "obj-2"]);
}
