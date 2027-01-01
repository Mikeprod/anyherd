use super::*;

use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, HighlightSpacing, List, ListItem, ListState, Paragraph},
    Frame,
};

use anyherd_core::access::Permission;

use crate::state::{AppState, Load, Pane};

/// A focused pane has a double, bold, yellow border. The shape is what shows
/// focus on terminals that draw yellow as white; the colour is a bonus.
pub(super) fn pane_block(title: &str, focused: bool) -> Block<'static> {
    let block = Block::bordered().title(format!(" {title} "));
    if focused {
        block
            .border_type(BorderType::Double)
            .border_style(Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD))
    } else {
        block
    }
}

pub(super) fn render_spaces(frame: &mut Frame, area: Rect, state: &AppState) {
    let block = pane_block("Spaces", state.focus == Pane::Spaces);
    match &state.spaces {
        Load::Idle => frame.render_widget(Paragraph::new("").block(block), area),
        Load::Loading => frame.render_widget(Paragraph::new("Loading...").block(block), area),
        Load::Failed(error) | Load::Unavailable(error) => {
            frame.render_widget(error_paragraph(error).block(block), area)
        }
        Load::Ready(spaces) => {
            let items = spaces.iter().map(|space| {
                let access = state.access.get(&space.id);
                // The gap after the badge is not reversed with the selected row.
                let gap = Span::styled(" ", Style::new().remove_modifier(Modifier::REVERSED));
                let mut spans = match access {
                    Some(access) => {
                        let (letter, color) = permission_badge(access.permission);
                        vec![
                            Span::styled(format!("[{letter}]"), Style::new().fg(color)),
                            gap,
                        ]
                    }
                    None => vec![gap.clone(), gap.clone(), gap.clone(), gap],
                };
                spans.push(Span::raw(display_name(&space.name, "(unnamed space)")));
                let mut lines = vec![Line::from(spans)];
                if let Some(role) = access.and_then(|access| access.role.as_ref()) {
                    lines.push(Line::styled(
                        format!("role: {role}"),
                        Style::new().fg(Color::DarkGray),
                    ));
                }
                ListItem::new(lines)
            });
            let focused = state.focus == Pane::Spaces;
            render_list(
                frame,
                area,
                block,
                items.collect(),
                Some(state.selected_space),
                selector_style(focused),
            );
        }
    }
}

/// The letter and colour of a space's permission, shown before its name in the
/// Spaces pane: `[R]` for read, `[W]` for read and write, `[?]` when unknown.
fn permission_badge(permission: Permission) -> (char, Color) {
    match permission {
        Permission::Read => ('R', Color::LightYellow),
        Permission::ReadWrite => ('W', Color::LightGreen),
        Permission::Unknown => ('?', Color::Gray),
    }
}

/// The Types pane. Row 0 is the Bin, which is always there. The types follow once
/// they are loaded. A loading message or an error is shown below the list, wrapped.
pub(super) fn render_types(frame: &mut Frame, area: Rect, state: &AppState) {
    let block = pane_block("Types", state.focus == Pane::Types);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let mut items = vec![ListItem::new("Bin")];
    let mut note: Option<Paragraph<'static>> = None;
    match &state.types {
        Load::Idle => {}
        Load::Loading => note = Some(Paragraph::new("Loading...")),
        Load::Failed(error) | Load::Unavailable(error) => note = Some(error_paragraph(error)),
        Load::Ready(types) if types.is_empty() => note = Some(Paragraph::new("No types")),
        Load::Ready(types) => {
            items.extend(types.iter().map(|object_type| {
                ListItem::new(display_name(&object_type.name, &object_type.key))
            }))
        }
    }
    let (list_area, note_area) = if note.is_some() {
        let [list, note_row] =
            Layout::vertical([Constraint::Min(1), Constraint::Length(4)]).areas(inner);
        (list, Some(note_row))
    } else {
        (inner, None)
    };
    let items = style_cursor_row(items, cursor_row(state));
    render_list(
        frame,
        list_area,
        Block::default(),
        items,
        active_filter_row(state),
        selector_style(false),
    );
    if let (Some(paragraph), Some(area)) = (note, note_area) {
        frame.render_widget(paragraph, area);
    }
}

/// The Types row the filter is on, marked with `>`: the Bin, or the filtered type.
/// None at startup, when nothing is filtered.
fn active_filter_row(state: &AppState) -> Option<usize> {
    if state.filter.shows_bin() {
        return Some(0);
    }
    let filter = state.type_filter.as_ref()?;
    let position = state
        .types
        .ready()?
        .iter()
        .position(|object_type| object_type.key == filter.key)?;
    Some(position + 1)
}

/// The cursor row, shown as a reversed bar only while the Types pane has focus.
fn cursor_row(state: &AppState) -> Option<usize> {
    (state.focus == Pane::Types).then_some(state.selected_type)
}

fn style_cursor_row(
    items: Vec<ListItem<'static>>,
    cursor: Option<usize>,
) -> Vec<ListItem<'static>> {
    items
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            if Some(index) == cursor {
                item.style(selector_style(true))
            } else {
                item
            }
        })
        .collect()
}

/// The letter and colour that mark an object's type in the Objects pane. Types
/// not listed here have no badge. The colours are light tints of the named hues:
/// the dark ANSI ones (dark magenta, dark blue) are hard to read on the dark blue
/// background of a PowerShell console.
pub(super) fn type_badge(type_key: &str) -> Option<(char, Color)> {
    let badge = match type_key {
        "image" => ('I', Color::LightGreen),
        "task" => ('T', Color::LightGreen),
        "note" => ('N', Color::LightYellow),
        "participant" => ('M', Color::Indexed(214)),
        "project" => ('J', Color::Indexed(214)),
        "chat_derived" => ('H', Color::Indexed(141)),
        "collection" => ('C', Color::Indexed(141)),
        "file" => ('F', Color::Indexed(141)),
        "video" => ('V', Color::Indexed(213)),
        "query" => ('Q', Color::Indexed(213)),
        "audio" => ('A', Color::Indexed(218)),
        "bookmark" => ('B', Color::LightRed),
        "page" => ('P', Color::Indexed(117)),
        "template" => ('E', Color::Indexed(117)),
        _ => return None,
    };
    Some(badge)
}

/// One row of the Objects pane: the selection mark, the type badge in the type's
/// colour (`[T] `), then for a template a second badge for the type it applies to,
/// then the name. A default template ends with a dark grey `(default)`.
/// An object without a type badge gets a blank badge slot, so names line up with
/// the badged rows.
pub(super) fn object_line(
    mark: &str,
    type_key: &str,
    name: &str,
    template_for: Option<&str>,
    is_default: bool,
) -> Line<'static> {
    let own = type_badge(type_key);
    let mut spans = vec![Span::raw(mark.to_owned())];
    match own {
        Some((letter, color)) => {
            spans.push(Span::styled(format!("[{letter}] "), Style::new().fg(color)));
        }
        None => spans.push(Span::raw("    ")),
    }
    // A template takes the colour of the type it applies to, so its name reads as
    // that type. A type without a badge of its own gets its first letter, in grey.
    let name_color = match template_for {
        Some(target) => {
            let (letter, color) = type_badge(target).unwrap_or_else(|| {
                let letter = target
                    .chars()
                    .next()
                    .map_or('?', |c| c.to_ascii_uppercase());
                (letter, Color::Gray)
            });
            spans.push(Span::styled(format!("[{letter}] "), Style::new().fg(color)));
            Some(color)
        }
        None => own.map(|(_, color)| color),
    };
    let name_style = name_color.map_or_else(Style::new, |color| Style::new().fg(color));
    spans.push(Span::styled(name.to_owned(), name_style));
    if is_default {
        spans.push(Span::styled(" (default)", Style::new().fg(Color::DarkGray)));
    }
    Line::from(spans)
}

/// Splits the inside of the Objects pane into the filter bar and the object rows.
pub(super) fn split_filter_bar(inner: Rect) -> [Rect; 2] {
    Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inner)
}

/// The Objects pane: the filter bar on the first row, then the visible objects.
pub(super) fn render_objects(frame: &mut Frame, area: Rect, state: &AppState) {
    let block = pane_block("Objects", state.focus == Pane::Objects);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let [bar, body] = split_filter_bar(inner);
    frame.render_widget(Paragraph::new(filter_bar_line(state)), bar);
    match &state.objects {
        Load::Idle => {}
        Load::Loading => frame.render_widget(Paragraph::new("Loading..."), body),
        Load::Failed(error) | Load::Unavailable(error) => {
            frame.render_widget(error_paragraph(error), body)
        }
        Load::Ready(_) => render_object_rows(frame, body, state),
    }
}

pub(super) fn render_object_rows(frame: &mut Frame, area: Rect, state: &AppState) {
    let visible = state.visible_objects();
    if visible.is_empty() {
        let text = if state.filter.is_empty() {
            "No objects in this space"
        } else {
            "No objects match the filter"
        };
        frame.render_widget(Paragraph::new(text), area);
        return;
    }
    let items: Vec<ListItem<'static>> = visible
        .iter()
        .map(|object| {
            let mark = if state.selected.contains(&object.id) {
                "[x] "
            } else {
                "[ ] "
            };
            let name = display_name(&state.object_name(object), "(untitled)");
            let target = object.template_for.as_deref();
            let is_default = object.template_default;
            ListItem::new(object_line(
                mark,
                &object.type_key,
                &name,
                target,
                is_default,
            ))
        })
        .collect();
    let focused = state.focus == Pane::Objects;
    render_list(
        frame,
        area,
        Block::default(),
        items,
        Some(state.selected_object),
        object_selector_style(focused),
    );
}

/// The bar's text: the draft with a cursor while typing, else the applied filter.
pub(super) fn filter_bar_line(state: &AppState) -> Line<'static> {
    match &state.filter_draft {
        Some(draft) => Line::from(vec![
            Span::styled("/ ", Style::new().fg(Color::Yellow)),
            Span::raw(format!("{draft}_")),
        ]),
        None if state.filter_text.is_empty() => {
            Line::styled("/ to filter", Style::new().fg(Color::DarkGray))
        }
        None => Line::from(format!("/ {}", state.filter_text)),
    }
}

/// The selector is reverse video in the focused pane, so the active row is
/// obvious at a glance. Reverse video swaps the terminal's own colours, so it
/// stays visible on any palette. In other panes it is only cyan text, so the
/// position is still visible without competing with the focused pane.
pub(crate) fn selector_style(focused: bool) -> Style {
    if focused {
        Style::new().add_modifier(Modifier::REVERSED | Modifier::BOLD)
    } else {
        Style::new().fg(Color::Cyan)
    }
}

/// The selected row of the Objects pane. Reversed colours would hide the type colour
/// of the row's text (the row is drawn in that colour), so it is bold and underlined.
pub(super) fn object_selector_style(focused: bool) -> Style {
    if focused {
        Style::new().add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
    } else {
        Style::new().fg(Color::Cyan)
    }
}

pub(super) fn render_list(
    frame: &mut Frame,
    area: Rect,
    block: Block<'static>,
    items: Vec<ListItem<'static>>,
    selected: Option<usize>,
    highlight: Style,
) {
    let has_items = !items.is_empty();
    // Always reserve the symbol's width, so the names do not shift when a row is marked or unmarked.
    let list = List::new(items)
        .block(block)
        .highlight_style(highlight)
        .highlight_symbol("> ")
        .highlight_spacing(HighlightSpacing::Always);
    let mut list_state = ListState::default();
    if has_items {
        list_state.select(selected);
    }
    frame.render_stateful_widget(list, area, &mut list_state);
}
