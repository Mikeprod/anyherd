//! Property edits (ADR-0028; milestone M3 in `docs/ROADMAP.md`). Pure: no IO, no serde.
//!
//! The user picks a property from a list, then types a value. The list is the
//! properties the objects' types define, or every writable property of the
//! space. The plan lists what would change; nothing is written here.
//!
//! Only formats whose value shape the API has confirmed are writable: text,
//! url, email, phone, number and checkbox (`docs/API-NOTES.md`, P13). Other
//! formats are shown in the list only if they are writable, so they never appear.

mod formats;
mod plan;
#[cfg(test)]
mod tests;
mod value;

pub use formats::is_api_owned_property;
pub use formats::is_reference_format;
pub use formats::is_writable_format;
pub use formats::reference_keys;
pub use formats::type_properties;
pub use formats::writable_properties;
pub use formats::Property;
pub use plan::plan_set;
pub use plan::PlanRow;
pub use plan::SetPlan;
pub use value::value_for_format;
pub use value::PropertyError;
pub use value::PropertyValue;
