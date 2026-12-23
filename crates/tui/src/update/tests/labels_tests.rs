use super::*;

use anyherd_core::{ObjectId, SpaceId};

pub(super) fn labels_loaded(space: &str, labels: Vec<(&str, &str)>) -> Msg {
    Msg::LabelsLoaded {
        space: SpaceId::new(space),
        labels: labels
            .into_iter()
            .map(|(id, label)| (ObjectId::new(id), label.to_owned()))
            .collect(),
    }
}

#[test]
pub(super) fn the_objects_without_a_name_ask_for_a_label() {
    let mut state = with_types();
    state.type_filter = None;
    let cmds = update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s1"),
            type_key: None,
            generation: 1,
            offset: 0,
            result: Ok(ObjectPage::whole(vec![
                object("n1", "s1", ""),
                object("o2", "s1", "Named"),
            ])),
        },
    );
    assert!(
        cmds.contains(&Cmd::LoadLabels {
            space: SpaceId::new("s1"),
            ids: vec![ObjectId::new("n1")],
        }),
        "only the nameless object asks for a label: {cmds:?}"
    );
}

#[test]
pub(super) fn a_label_reply_names_the_nameless_object_in_the_list() {
    let mut state = with_types();
    state.type_filter = None;
    update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s1"),
            type_key: None,
            generation: 1,
            offset: 0,
            result: Ok(ObjectPage::whole(vec![object("n1", "s1", "")])),
        },
    );
    update(&mut state, labels_loaded("s1", vec![("n1", "Milk, eggs")]));
    assert_eq!(state.object_name(&object("n1", "s1", "")), "Milk, eggs");
    assert_eq!(state.object_name(&object("o2", "s1", "Named")), "Named");
}

#[test]
pub(super) fn a_label_reply_for_another_space_is_ignored() {
    let mut state = with_types();
    update(&mut state, labels_loaded("s2", vec![("n1", "Elsewhere")]));
    assert!(state.labels.is_empty());
}
