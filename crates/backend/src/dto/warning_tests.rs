use super::*;

use serde_json::json;

#[test]
fn object_warnings_show_their_message_not_the_json() {
    let warning = json!({"message": "property \"x\" is not on type", "hint": "add it"});
    assert_eq!(warning_text(&warning), "property \"x\" is not on type");
}

#[test]
fn string_warnings_are_used_as_they_are() {
    assert_eq!(warning_text(&json!("careful")), "careful");
}
