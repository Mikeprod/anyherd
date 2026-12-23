use anyherd_core::Property;

/// One line of the picker.
#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    /// A property the targets' types define: it can be picked.
    Pick(Property),
    /// A writable property of the space that the types do not define: shown, not pickable.
    Off(Property),
    /// Shows or hides the `Off` rows.
    Toggle { expanded: bool },
}

/// The picker's lines: the properties of the types, then (when expanded) the other
/// writable properties of the space, then the toggle.
pub fn choice_rows(on_type: &[Property], everything: &[Property], expanded: bool) -> Vec<Row> {
    let mut rows: Vec<Row> = on_type.iter().cloned().map(Row::Pick).collect();
    if expanded {
        rows.extend(
            everything
                .iter()
                .filter(|property| !on_type.iter().any(|t| t.key == property.key))
                .cloned()
                .map(Row::Off),
        );
    }
    rows.push(Row::Toggle { expanded });
    rows
}

/// `1 object`, `2 objects`.
pub fn objects_word(count: usize) -> String {
    if count == 1 {
        "1 object".to_owned()
    } else {
        format!("{count} objects")
    }
}
