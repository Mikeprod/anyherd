use super::*;

use anyherd_core::ObjectId;

use ratatui::{backend::TestBackend, Terminal};

#[test]
pub(super) fn focused_selector_is_reverse_video_and_unfocused_is_cyan_text() {
    // Reverse video takes the terminal's own colours, so the bar stays visible
    // on any palette (a fixed cyan background vanished in PowerShell).
    let focused = selector_style(true);
    assert_eq!(focused.bg, None);
    assert_eq!(focused.fg, None);
    assert!(focused.add_modifier.contains(Modifier::REVERSED));
    assert!(focused.add_modifier.contains(Modifier::BOLD));

    let unfocused = selector_style(false);
    assert_eq!(unfocused.bg, None);
    assert_eq!(unfocused.fg, Some(Color::Cyan));
}

#[test]
pub(super) fn selected_row_of_the_focused_pane_is_bold_and_underlined() {
    let mut state = loaded();
    state.focus = Pane::Objects;
    let mut terminal = Terminal::new(TestBackend::new(80, 14)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    // Row 2 of the objects pane (x=17..) is the first object: row 0 is the border, row 1 the filter bar.
    let cell = &terminal.backend().buffer()[(22, 2)];
    assert!(cell
        .modifier
        .contains(Modifier::BOLD | Modifier::UNDERLINED));
    assert!(!cell.modifier.contains(Modifier::REVERSED));
}

#[test]
pub(super) fn a_selected_typed_row_keeps_its_type_colour() {
    let mut state = loaded();
    state.focus = Pane::Objects;
    if let Load::Ready(objects) = &mut state.objects {
        objects[0].type_key = "query".into();
    }
    let mut terminal = Terminal::new(TestBackend::new(80, 14)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    // The badge letter sits after the two-character selector and the 4-character mark.
    let cell = &terminal.backend().buffer()[(23, 2)];
    assert_eq!(cell.symbol(), "[");
    assert_eq!(cell.fg, Color::Indexed(213));
    assert!(!cell.modifier.contains(Modifier::REVERSED));
}

#[test]
pub(super) fn unavailable_preview_says_there_is_no_text_preview() {
    let mut state = loaded();
    state.detail = Load::Unavailable("API returned 500: server error".into());
    assert!(draw(&state).contains("No text preview"));
}

#[test]
pub(super) fn a_task_row_has_a_green_t_badge_and_an_untyped_row_has_none() {
    let task = object_line("[ ] ", "task", "Write", None, false);
    assert_eq!(task.spans[1].content, "[T] ");
    assert_eq!(task.spans[1].style.fg, Some(Color::LightGreen));
    assert_eq!(task.spans[2].style.fg, Some(Color::LightGreen));
    let other = object_line("[ ] ", "unknown_kind", "Write", None, false);
    assert_eq!(other.to_string(), "[ ]     Write");
}

#[test]
pub(super) fn a_template_row_has_a_second_badge_for_the_type_it_applies_to() {
    let row = object_line("[ ] ", "template", "Weekly", Some("task"), false);
    assert_eq!(row.to_string(), "[ ] [E] [T] Weekly");
    assert_eq!(row.spans[2].content, "[T] ");
    assert_eq!(row.spans[2].style.fg, Some(Color::LightGreen));
    assert_eq!(row.spans[3].content, "Weekly");
    assert_eq!(
        row.spans[3].style.fg,
        Some(Color::LightGreen),
        "name takes the type's colour"
    );
    let unknown = object_line("[ ] ", "template", "Weekly", Some("custom_kind"), false);
    assert_eq!(unknown.spans[2].content, "[C] ");
    assert_eq!(unknown.spans[2].style.fg, Some(Color::Gray));
    assert_eq!(unknown.spans[3].style.fg, Some(Color::Gray));
}

#[test]
pub(super) fn a_default_template_row_ends_with_a_grey_default_marker() {
    let row = object_line("[ ] ", "template", "Weekly", Some("task"), true);
    assert_eq!(row.to_string(), "[ ] [E] [T] Weekly (default)");
    assert_eq!(row.spans[3].content, "Weekly");
    assert_eq!(
        row.spans[3].style.fg,
        Some(Color::LightGreen),
        "the name keeps the type's colour"
    );
    assert_eq!(row.spans[4].content, " (default)");
    assert_eq!(row.spans[4].style.fg, Some(Color::DarkGray));
    let plain = object_line("[ ] ", "template", "Weekly", Some("task"), false);
    assert_eq!(plain.to_string(), "[ ] [E] [T] Weekly");
}

#[test]
pub(super) fn a_default_template_is_marked_in_the_objects_pane() {
    let mut state = loaded();
    if let Load::Ready(objects) = &mut state.objects {
        objects[0].type_key = "template".into();
        objects[0].name = "Weekly".into();
        objects[0].template_for = Some("task".into());
        objects[0].template_default = true;
    }
    let screen = draw(&state);
    assert!(
        screen.contains("[E] [T] Weekly (default)"),
        "screen was:\n{screen}"
    );
}

#[test]
pub(super) fn a_query_row_is_drawn_with_its_badge_and_name() {
    let mut state = loaded();
    if let Load::Ready(objects) = &mut state.objects {
        objects[0].type_key = "query".into();
        objects[0].name = "Open tasks".into();
    }
    let screen = draw(&state);
    assert!(screen.contains("[Q] Open tasks"), "screen was:\n{screen}");
}

#[test]
pub(super) fn each_listed_type_has_its_badge_letter() {
    assert_eq!(type_badge("image"), Some(('I', Color::LightGreen)));
    assert_eq!(type_badge("note"), Some(('N', Color::LightYellow)));
    assert_eq!(type_badge("bookmark"), Some(('B', Color::LightRed)));
    assert_eq!(type_badge("audio"), Some(('A', Color::Indexed(218))));
    assert_eq!(type_badge("page"), Some(('P', Color::Indexed(117))));
    assert_eq!(type_badge("project"), Some(('J', Color::Indexed(214))));
    assert_eq!(type_badge("query"), Some(('Q', Color::Indexed(213))));
    assert_eq!(type_badge("unknown_kind"), None);
}

#[test]
pub(super) fn unavailable_file_preview_says_no_preview_available() {
    let mut state = loaded();
    if let Load::Ready(objects) = &mut state.objects {
        objects[0].type_key = "file".into();
    }
    state.detail = Load::Unavailable("API returned 500: server error".into());
    let screen = draw(&state);
    assert!(screen.contains("No preview available."));
    assert!(!screen.contains("API returned"));
}

#[test]
pub(super) fn focused_pane_has_a_double_border_so_focus_shows_without_colour() {
    let mut state = loaded();
    let mut terminal = Terminal::new(TestBackend::new(80, 14)).unwrap();
    // Columns: spaces 0..16, objects 16..48, preview 48..80 (20/40/40 split).
    state.focus = Pane::Preview;
    terminal.draw(|frame| render(frame, &state)).unwrap();
    assert_eq!(terminal.backend().buffer()[(48, 0)].symbol(), "╔");
    assert_eq!(terminal.backend().buffer()[(16, 0)].symbol(), "┌");

    state.focus = Pane::Objects;
    terminal.draw(|frame| render(frame, &state)).unwrap();
    assert_eq!(terminal.backend().buffer()[(16, 0)].symbol(), "╔");
    assert_eq!(terminal.backend().buffer()[(48, 0)].symbol(), "┌");
}

fn types_screen(state: &AppState) -> String {
    let mut terminal = Terminal::new(TestBackend::new(100, 20)).unwrap();
    terminal.draw(|frame| render(frame, state)).unwrap();
    terminal.backend().to_string()
}

#[test]
pub(super) fn nothing_is_marked_in_types_at_startup() {
    let state = loaded();
    let screen = types_screen(&state);
    assert!(!screen.contains("> Bin"), "{screen}");
    assert!(!screen.contains("> Task"), "{screen}");
}

#[test]
pub(super) fn types_marks_the_bin_only_while_it_is_the_filter() {
    let mut state = loaded();
    state.filter = anyherd_core::parse_filter("archived").unwrap();
    assert!(types_screen(&state).contains("> Bin"));
}

#[test]
pub(super) fn types_marks_the_filtered_type() {
    let mut state = loaded();
    state.type_filter = state.types.ready().and_then(|types| types.first()).cloned();
    let screen = types_screen(&state);
    assert!(screen.contains("> Task"), "{screen}");
    assert!(!screen.contains("> Bin"), "{screen}");
}

/// The modifiers of the Types row that shows `text`. The Types column is the first
/// 20 columns, so the search stops there, before the Preview pane's text.
fn types_row_modifier(state: &AppState, text: &str) -> Modifier {
    let mut terminal = Terminal::new(TestBackend::new(100, 20)).unwrap();
    terminal.draw(|frame| render(frame, state)).unwrap();
    let buffer = terminal.backend().buffer().clone();
    for y in 0..buffer.area.height {
        let line: String = (0..buffer.area.width)
            .map(|x| buffer[(x, y)].symbol())
            .collect();
        let found = line
            .match_indices(text)
            .find(|(byte, _)| line[..*byte].chars().count() < 20);
        if let Some((byte, _)) = found {
            let x = line[..byte].chars().count() as u16;
            return buffer[(x, y)].modifier;
        }
    }
    panic!("{text} is not in the Types column");
}

#[test]
pub(super) fn cursor_is_a_reversed_bar_while_focused_and_not_marked() {
    let mut state = loaded();
    state.focus = Pane::Types;
    state.selected_type = 1;
    let screen = types_screen(&state);
    assert!(!screen.contains("> Task"), "{screen}");
    assert!(types_row_modifier(&state, "Task").contains(Modifier::REVERSED));
}

#[test]
pub(super) fn no_cursor_bar_while_types_is_unfocused() {
    let state = loaded();
    assert!(!types_row_modifier(&state, "Task").contains(Modifier::REVERSED));
}

#[test]
pub(super) fn the_filter_stays_marked_while_the_cursor_is_elsewhere() {
    let mut state = loaded();
    state.type_filter = state.types.ready().and_then(|types| types.first()).cloned();
    state.focus = Pane::Types;
    state.selected_type = 2;
    let screen = types_screen(&state);
    assert!(screen.contains("> Task"), "{screen}");
    assert!(types_row_modifier(&state, "Note").contains(Modifier::REVERSED));
}

#[test]
pub(super) fn type_names_do_not_shift_when_the_cursor_moves() {
    // The names keep the two columns the marker takes, marked or not, so they line up.
    let unmarked = types_screen(&loaded());
    assert!(unmarked.contains("│  Task"), "{unmarked}");
    let mut state = loaded();
    state.focus = Pane::Types;
    state.selected_type = 1;
    let focused = types_screen(&state);
    // The focused pane has a double border, so its rows start after "║".
    assert!(focused.contains("║  Task"), "{focused}");
}

#[test]
pub(super) fn centered_clamps_to_area() {
    let area = Rect::new(0, 0, 10, 4);
    let rect = centered(area, 60, 20);
    assert_eq!(rect, area);
}

#[test]
pub(super) fn a_nameless_object_shows_its_label_in_the_list() {
    let mut state = loaded();
    state
        .labels
        .insert(ObjectId::new("o2"), "Milk, eggs, bread".to_owned());
    let screen = draw(&state);
    assert!(screen.contains("Milk, eggs, bread"), "{screen}");
    assert!(!screen.contains("(untitled)"), "{screen}");
}

#[test]
pub(super) fn the_preview_scrolls_and_stops_once_its_last_row_is_shown() {
    let mut state = loaded();
    state.focus = Pane::Preview;
    let body: String = (1..=40).map(|n| format!("line {n:02}\n\n")).collect();
    state.detail = Load::Ready(Detail {
        done: false,
        links: vec![],
        backlinks: vec![],
        description: None,
        body,
        ..Detail::default()
    });
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let top = terminal.backend().to_string();
    assert!(top.contains("line 01"), "{top}");
    assert!(!top.contains("line 40"), "{top}");

    state.preview_scroll = 10_000;
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let bottom = terminal.backend().to_string();
    assert!(
        bottom.contains("line 40"),
        "the last row is not shown:\n{bottom}"
    );
    assert!(
        !bottom.contains("line 01"),
        "the scroll was not clamped:\n{bottom}"
    );
}

#[test]
pub(super) fn a_task_shows_its_done_box() {
    let mut state = loaded();
    state.detail = Load::Ready(Detail {
        links: vec![],
        backlinks: vec![],
        description: None,
        done: true,
        body: String::new(),
        ..Detail::default()
    });
    assert!(draw(&state).contains("Done: [x]"));
    state.detail = Load::Ready(Detail {
        links: vec![],
        backlinks: vec![],
        description: None,
        done: false,
        body: String::new(),
        ..Detail::default()
    });
    assert!(draw(&state).contains("Done: [ ]"));
}

#[test]
pub(super) fn an_object_that_is_not_a_task_shows_no_done_line() {
    let mut state = loaded();
    if let Load::Ready(objects) = &mut state.objects {
        objects[0].type_key = "note".into();
    }
    state.detail = Load::Ready(Detail {
        links: vec![],
        backlinks: vec![],
        description: None,
        done: true,
        body: String::new(),
        ..Detail::default()
    });
    assert!(!draw(&state).contains("Done:"));
}

/// The preview's text, one line per row, before it is wrapped to the pane.
fn preview_text(state: &AppState) -> Vec<String> {
    preview_lines(state).iter().map(Line::to_string).collect()
}

#[test]
pub(super) fn the_ids_view_shows_the_type_the_property_keys_and_the_linked_ids() {
    let mut state = loaded();
    state.show_ids = true;
    let text = preview_text(&state);
    for line in [
        "o1  ·  space s1",
        "Type: task  ·  id bafytype",
        "Property keys: done, linked_projects",
        "Links to: Task two (o3)",
        "Linked from: Project Alpha (o4)",
    ] {
        assert!(
            text.iter().any(|row| row == line),
            "no {line:?} in {text:#?}"
        );
    }
}

#[test]
pub(super) fn the_type_and_linked_ids_are_hidden_when_the_view_is_off() {
    let text = preview_text(&loaded()).join("\n");
    for id in ["bafytype", "Property keys", "o3", "o4"] {
        assert!(!text.contains(id), "{id} shown in {text}");
    }
}

#[test]
pub(super) fn a_type_id_that_could_not_be_read_says_so() {
    let mut state = loaded();
    state.show_ids = true;
    state.detail = Load::Ready(Detail::default());
    let text = preview_text(&state);
    assert!(
        text.contains(&"Type: task  ·  id unknown".to_owned()),
        "{text:#?}"
    );
    assert!(
        text.contains(&"Property keys: none".to_owned()),
        "{text:#?}"
    );
}

#[test]
pub(super) fn the_type_key_shows_when_the_object_has_no_text_preview() {
    let mut state = loaded();
    state.show_ids = true;
    state.detail = Load::Unavailable("HTTP 500".into());
    let text = preview_text(&state);
    assert!(text.contains(&"Type: task".to_owned()), "{text:#?}");
}

fn with_access() -> AppState {
    use crate::access_flow::SpaceAccess;
    use anyherd_core::access::Permission;

    let mut state = loaded();
    let entry = |id: &str, permission, role: Option<&str>| {
        let role = role.map(str::to_owned);
        (SpaceId::new(id), SpaceAccess { permission, role })
    };
    state.access = [
        entry("s1", Permission::ReadWrite, None),
        entry("s2", Permission::Read, Some("owner")),
    ]
    .into_iter()
    .collect();
    state
}

#[test]
fn the_spaces_pane_shows_the_permission_as_a_badge_before_the_name() {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| render(frame, &with_access()))
        .unwrap();
    let screen = terminal.backend().to_string();
    assert!(screen.contains("[W] Work"), "{screen}");
    assert!(screen.contains("[R] Personal"), "{screen}");
    assert!(!screen.contains("read/write"), "{screen}");
    assert!(!screen.contains("read and write"), "{screen}");
}

#[test]
fn the_spaces_pane_keeps_the_role_on_its_own_line() {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| render(frame, &with_access()))
        .unwrap();
    let screen = terminal.backend().to_string();
    assert!(screen.contains("│  role: owner │"), "{screen}");
}
