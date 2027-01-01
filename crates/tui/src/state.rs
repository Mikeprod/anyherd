use std::collections::{BTreeMap, BTreeSet};

use ratatui::layout::Rect;

use anyherd_core::{
    Filter, ObjectId, ObjectSummary, ObjectType, Property, PropertyValue, SetPlan, Space, SpaceId,
};

use crate::copy_flow::CopyScreen;
use crate::log_flow::LogScreen;
use crate::move_flow::{MoveLoad, MoveTarget};
use crate::review::Review;
use crate::schema_flow::SchemaScreen;

/// What an object with neither a name nor a label is called on screen.
pub const UNTITLED: &str = "(untitled)";

/// Panes that can take focus. Types sits under Spaces on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Spaces,
    Types,
    Objects,
    Preview,
}

/// Tab cycles Spaces, Objects, Preview. Types is not in the cycle: `t` focuses it.
/// From Types, Tab and shift-tab go to the neighbouring panes in the cycle.
impl Pane {
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Pane::Spaces => Pane::Objects,
            Pane::Types => Pane::Objects,
            Pane::Objects => Pane::Preview,
            Pane::Preview => Pane::Spaces,
        }
    }

    #[must_use]
    pub fn prev(self) -> Self {
        match self {
            Pane::Spaces => Pane::Preview,
            Pane::Types => Pane::Spaces,
            Pane::Objects => Pane::Spaces,
            Pane::Preview => Pane::Objects,
        }
    }
}

/// What the preview shows for one object. The name is not here: the preview
/// shows it from the object list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Detail {
    /// The id of the object's type. None when it could not be read.
    pub type_id: Option<String>,
    /// The keys of the properties set on the object.
    pub property_keys: Vec<String>,
    /// The objects this one links to, in the order of its properties.
    pub links: Vec<Related>,
    /// The objects that link to this one.
    pub backlinks: Vec<Related>,
    /// The object's `description` property, when it has one.
    pub description: Option<String>,
    /// Whether the `done` checkbox is ticked. An object without the property is not done.
    pub done: bool,
    /// The Markdown body, without the title line and the description line.
    pub body: String,
}

/// An object the previewed one is linked with: its id, and the name shown for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Related {
    pub id: ObjectId,
    pub name: String,
}

/// State of one asynchronous load.
#[derive(Debug, Clone, PartialEq)]
pub enum Load<T> {
    Idle,
    Loading,
    Ready(T),
    Failed(String),
    /// The server could not produce this value for a reason that is not a
    /// failure of the request, e.g. it cannot render the object as text.
    Unavailable(String),
}

impl<T> Load<T> {
    pub fn ready(&self) -> Option<&T> {
        match self {
            Load::Ready(value) => Some(value),
            _ => None,
        }
    }
}

/// A property edit (`e` or `g`) in progress. The targets are fixed when it opens.
#[derive(Debug, Clone, PartialEq)]
pub struct BulkEdit {
    pub targets: Vec<ObjectId>,
    pub stage: BulkStage,
}

/// Each stage either waits for the user or for a backend reply. Writes happen
/// only from `Preview`, after the typed count matches (`docs/DESIGN.md` section 8).
#[derive(Debug, Clone, PartialEq)]
pub enum BulkStage {
    /// Waiting for the properties that the targets' types define.
    Loading,
    /// The list to pick from. `on_type` holds the writable properties the targets'
    /// types define. `everything` holds every writable property of the space, and
    /// `expanded` shows the rest greyed out. `message` says why the last Enter did nothing.
    Choosing {
        on_type: Vec<Property>,
        everything: Vec<Property>,
        expanded: bool,
        cursor: usize,
        message: Option<String>,
    },
    /// Typing the value of `property`. `error` is why the last try was refused.
    Value {
        property: Property,
        draft: String,
        error: Option<String>,
    },
    /// Waiting for the current values of the targets.
    Reading {
        property: Property,
        value: PropertyValue,
    },
    /// The dry run. Nothing is written until `typed` equals the number of writes.
    Preview {
        plan: SetPlan,
        typed: String,
        error: Option<String>,
    },
    /// Writes in flight.
    Writing { key: String, total: usize },
}

/// One profile the TUI can switch to (`p`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileInfo {
    pub name: String,
    /// Marks a profile that talks to the real instance. Switching to it asks for its name.
    pub prod: bool,
    /// False when no key is saved for the profile, so it cannot be switched to yet.
    pub usable: bool,
    /// What the key may do. From the last pairing until the app has read it from Anytype.
    pub permission: anyherd_core::access::Permission,
}

/// The profile picker, while it is open. `cursor` is the row highlighted. `confirm` is
/// set once a prod profile has been chosen: the name typed so far, which must equal
/// the profile's name before the switch happens.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProfilePicker {
    pub cursor: usize,
    pub confirm: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AppState {
    /// The profiles of the config, in picker order. Empty only in tests.
    pub profiles: Vec<ProfileInfo>,
    /// The index in `profiles` of the profile in use.
    pub active_profile: usize,
    /// The picker, while it is open. It is modal.
    pub profile_picker: Option<ProfilePicker>,
    /// A switch the user asked for, for the runtime to perform. Set by the picker and
    /// taken by the runtime, which refuses it while a load or a write is running.
    pub profile_request: Option<usize>,
    pub spaces: Load<Vec<Space>>,
    /// What the key may do in each space. Empty until it is read.
    pub access: BTreeMap<SpaceId, crate::access_flow::SpaceAccess>,
    /// Spaces whose objects were listed this session. A mention in one of them
    /// may point at an object in another, so these are where it is looked for.
    pub opened: BTreeSet<SpaceId>,
    /// Whether a copy also archives its originals into the source Bin (step 9, M6).
    pub selected_space: usize,
    pub types: Load<Vec<ObjectType>>,
    pub selected_type: usize,
    /// Type the object list is filtered by, set with `f` in the Types pane.
    pub type_filter: Option<ObjectType>,
    pub objects: Load<Vec<ObjectSummary>>,
    /// Counts the object lists asked for. A page that carries an older number is
    /// from a list the user has left, and is dropped.
    pub objects_generation: u64,
    /// The offset of the next page of `objects`, while more pages are coming.
    pub objects_next: Option<usize>,
    /// Originals a move has deleted for good. The API can keep listing them for a
    /// moment after the delete, so they stay out of every reloaded page until a
    /// complete list no longer has them.
    pub removed_objects: BTreeSet<ObjectId>,
    /// The removed objects the current list load has seen so far.
    pub removed_seen: BTreeSet<ObjectId>,
    /// The label of each object without a name, from the start of its body
    /// (`anyherd_core::snippet`). Notes have no name in the API.
    pub labels: BTreeMap<ObjectId, String>,
    pub selected_object: usize,
    /// The selected object's preview: its description and its body.
    pub detail: Load<Detail>,
    /// Counts each selection change. A delayed preview load is for one count only, so a
    /// load that is due after another move does nothing.
    pub detail_request: u64,
    /// The first row of the preview shown, counted from its top. Back to 0 when the selection changes.
    pub preview_scroll: usize,
    /// Whether the preview shows the type, property and linked object ids (`i`).
    pub show_ids: bool,
    /// The terminal's area, set by the event loop before each message, so the
    /// preview can stop its scroll at the end of the text.
    pub screen: Rect,
    pub focus: Pane,
    pub help_open: bool,
    pub quit: bool,
    /// Last error, shown in the status bar until the next successful load.
    pub notice: Option<String>,
    /// A warning, shown in yellow: the action did not fail, but the user should read it.
    pub warning: Option<String>,
    /// Set when `r` in the Bin has shown its hint. A second `r` right after confirms the reload.
    pub bin_reload_asked: bool,
    /// The filter as the user typed it, shown in the bar.
    pub filter_text: String,
    /// `filter_text` parsed. Its type term is already applied to `type_filter`.
    pub filter: Filter,
    /// Text being typed in the bar, or `None` while the bar is closed.
    pub filter_draft: Option<String>,
    /// Why the last draft was not applied. Cleared on the next edit or apply.
    pub filter_error: Option<String>,
    /// Objects marked with `space`. Always a subset of the visible objects.
    pub selected: BTreeSet<ObjectId>,
    /// The property edit in progress, if any. It is modal: other keys wait.
    pub bulk: Option<BulkEdit>,
    /// Restore or permanent delete of Bin objects, if open. It is modal.
    pub bin: Option<crate::bin_flow::BinAction>,
    /// The move review in progress, if any. It is modal, like `bulk`.
    pub review: Option<Review>,
    /// The target picker for `m`, while it is open.
    pub move_target: Option<MoveTarget>,
    /// A move being set up: reads in flight. Only Esc acts until they arrive.
    pub move_load: Option<MoveLoad>,
    /// Step 0 approval of a move, opened from the review. It is modal.
    pub schema: Option<SchemaScreen>,
    /// The copy of a move, after step 0. It is modal.
    pub copy: Option<CopyScreen>,
    /// The move log screen (`L`), while it is open. It is modal.
    pub log: Option<LogScreen>,
    /// The last successful action, shown in the status bar until the next one.
    pub info: Option<String>,
    /// Where the last copy's move log was written. Shown on the status bar.
    pub move_log: Option<String>,
    /// The backup taken before the last copy, when one was written. Shown on the status
    /// bar as one line, so the result line stays short.
    pub move_backup: Option<String>,
}

impl AppState {
    /// The name of an object in the loaded list, for a notice. An object that is not in the
    /// list, or has no name, is described in words instead of by its id.
    #[must_use]
    pub fn name_of(&self, id: &ObjectId) -> String {
        self.objects
            .ready()
            .and_then(|objects| objects.iter().find(|object| &object.id == id))
            .map(|object| object.name.clone())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "an object without a name".to_owned())
    }

    /// `" on <name>"` for a failure on one object, and nothing for a failure on the whole space.
    #[must_use]
    pub fn on_object(&self, object: Option<&ObjectId>) -> String {
        object.map_or_else(String::new, |id| format!(" on {}", self.name_of(id)))
    }

    #[must_use]
    pub fn new() -> Self {
        Self {
            profiles: Vec::new(),
            active_profile: 0,
            profile_picker: None,
            profile_request: None,
            spaces: Load::Idle,
            access: BTreeMap::new(),
            opened: BTreeSet::new(),
            selected_space: 0,
            types: Load::Idle,
            selected_type: 0,
            type_filter: None,
            objects: Load::Idle,
            objects_generation: 0,
            objects_next: None,
            removed_objects: BTreeSet::new(),
            removed_seen: BTreeSet::new(),
            labels: BTreeMap::new(),
            selected_object: 0,
            detail: Load::Idle,
            detail_request: 0,
            preview_scroll: 0,
            show_ids: false,
            screen: Rect::new(0, 0, 80, 24),
            focus: Pane::Spaces,
            help_open: false,
            quit: false,
            notice: None,
            warning: None,
            bin_reload_asked: false,
            filter_text: String::new(),
            filter: Filter::default(),
            filter_draft: None,
            filter_error: None,
            selected: BTreeSet::new(),
            bulk: None,
            bin: None,
            review: None,
            move_target: None,
            move_load: None,
            schema: None,
            copy: None,
            log: None,
            info: None,
            move_log: None,
            move_backup: None,
        }
    }

    /// What to show for an object: its name, else its label, else nothing (the
    /// caller decides the fallback).
    #[must_use]
    pub fn object_name(&self, object: &ObjectSummary) -> String {
        if !object.name.is_empty() {
            return object.name.clone();
        }
        self.labels.get(&object.id).cloned().unwrap_or_default()
    }

    /// The opened spaces other than `current`, with their names, for finding an
    /// object a mention points at.
    #[must_use]
    pub fn probe_spaces(&self, current: &SpaceId) -> Vec<(SpaceId, String)> {
        self.opened
            .iter()
            .filter(|id| *id != current)
            .map(|id| {
                let name = match &self.spaces {
                    Load::Ready(spaces) => spaces
                        .iter()
                        .find(|space| &space.id == id)
                        .map_or_else(|| id.to_string(), |space| space.name.clone()),
                    _ => id.to_string(),
                };
                (id.clone(), name)
            })
            .collect()
    }

    #[must_use]
    pub fn active_space(&self) -> Option<&Space> {
        self.spaces.ready()?.get(self.selected_space)
    }

    /// The highlighted type. Row 0 of the Types pane is the Bin, which is not a type,
    /// so the types start at row 1.
    #[must_use]
    pub fn selected_type(&self) -> Option<&ObjectType> {
        self.types.ready()?.get(self.selected_type.checked_sub(1)?)
    }

    /// The loaded objects that pass the local part of the filter, in list order.
    pub fn visible_objects(&self) -> Vec<&ObjectSummary> {
        let space_name = self.active_space().map_or("", |space| space.name.as_str());
        self.objects.ready().map_or_else(Vec::new, |objects| {
            objects
                .iter()
                .filter(|object| self.filter.matches(object, space_name))
                .collect()
        })
    }

    /// The highlighted object, indexed into `visible_objects`.
    #[must_use]
    pub fn selected_object(&self) -> Option<&ObjectSummary> {
        self.visible_objects().into_iter().nth(self.selected_object)
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_cycles_spaces_objects_preview() {
        assert_eq!(Pane::Spaces.next(), Pane::Objects);
        assert_eq!(Pane::Objects.next(), Pane::Preview);
        assert_eq!(Pane::Preview.next(), Pane::Spaces);
        assert_eq!(Pane::Spaces.prev(), Pane::Preview);
        assert_eq!(Pane::Preview.prev(), Pane::Objects);
        assert_eq!(Pane::Objects.prev(), Pane::Spaces);
    }

    #[test]
    fn types_is_outside_the_tab_cycle() {
        // Types is reached with `t`. From it, Tab and shift-tab go to the neighbours.
        assert_eq!(Pane::Types.next(), Pane::Objects);
        assert_eq!(Pane::Types.prev(), Pane::Spaces);
    }

    #[test]
    fn no_active_space_until_spaces_are_ready() {
        let state = AppState::new();
        assert!(state.active_space().is_none());
        assert!(state.selected_type().is_none());
    }
}
