use super::*;

use crate::{ObjectSummary, ObjectType};

use crate::{ObjectId, SpaceId};
mod match_tests;
mod parse_tests;
mod type_term_tests;

fn term(key: Key, op: Op, value: &str, negated: bool) -> Term {
    Term {
        key,
        op,
        value: value.into(),
        negated,
    }
}

fn object_type(key: &str, name: &str) -> ObjectType {
    ObjectType {
        key: key.into(),
        name: name.into(),
    }
}

fn object(name: &str) -> ObjectSummary {
    ObjectSummary {
        id: ObjectId::new("o1"),
        space: SpaceId::new("s1"),
        name: name.into(),
        type_key: String::new(),
        template_for: None,
        template_default: false,
    }
}

fn terms_of(input: &str) -> Vec<Term> {
    parse(input).unwrap().terms
}
