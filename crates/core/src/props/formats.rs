/// A property definition, from `GET /v2/spaces/{space_id}/properties`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Property {
    pub key: String,
    pub name: String,
    pub format: String,
}

/// Formats whose value shape is confirmed, so the editor may write them.
#[must_use]
pub fn is_writable_format(format: &str) -> bool {
    matches!(
        format,
        "text" | "url" | "email" | "phone" | "number" | "checkbox"
    )
}

/// True for the built-in properties the API sets itself (`docs/API-NOTES.md`,
/// "Read"). A new object gets its own value, so a copy cannot keep the original's:
/// `origin` is `import` on an imported original and `api` on every copy.
#[must_use]
pub fn is_api_owned_property(key: &str) -> bool {
    const API_OWNED: [&str; 6] = [
        "origin",
        "creator",
        "created_date",
        "last_modified_by",
        "last_modified_date",
        "resolved_layout",
    ];
    API_OWNED.contains(&key)
}

/// True for the `objects` format, which holds object IDs (`docs/API-NOTES.md`).
#[must_use]
pub fn is_reference_format(format: &str) -> bool {
    format == "objects"
}

/// The keys of `objects` properties whose values are outgoing references.
/// `backlinks` is inbound and filled by the server. `creator` and
/// `last_modified_by` name participants, not objects in the space. `type` names
/// the object's type, and a search on it is read as a type reference, so it is
/// not a link either (`docs/API-NOTES.md`, "Backlinks by search, live").
#[must_use]
pub fn reference_keys(definitions: &[Property]) -> std::collections::BTreeSet<String> {
    const NOT_OUTGOING: [&str; 4] = ["backlinks", "creator", "last_modified_by", "type"];
    definitions
        .iter()
        .filter(|p| is_reference_format(&p.format) && !NOT_OUTGOING.contains(&p.key.as_str()))
        .map(|p| p.key.clone())
        .collect()
}

/// The properties of the space that can be written, in their original order.
#[must_use]
pub fn writable_properties(properties: &[Property]) -> Vec<Property> {
    properties
        .iter()
        .filter(|property| is_writable_format(&property.format))
        .cloned()
        .collect()
}

/// The writable properties that every type defines, in the order of the first
/// type's list. `type_lists` holds one list of defined keys per type. With no
/// types nothing is defined.
#[must_use]
pub fn type_properties(properties: &[Property], type_lists: &[Vec<String>]) -> Vec<Property> {
    let Some((first, rest)) = type_lists.split_first() else {
        return Vec::new();
    };
    first
        .iter()
        .filter(|key| rest.iter().all(|list| list.contains(key)))
        .filter_map(|key| {
            properties
                .iter()
                .find(|property| &property.key == key && is_writable_format(&property.format))
                .cloned()
        })
        .collect()
}
