use super::{Filter, FilterError, Key, Op, Term};

use crate::{ObjectSummary, ObjectType};

pub(super) fn text_matches(haystack: &str, op: Op, needle: &str) -> bool {
    match op {
        Op::Contains => haystack.contains(needle),
        Op::Equals => haystack == needle,
        Op::Flag => false,
    }
}

/// Types a type term can mean, most specific first. An exact key always wins,
/// because keys are unique in a space. Names come next, then (for `:` only)
/// substrings of the key or name. The first rule with any match decides.
pub(super) fn ranked_types<'a>(
    types: &'a [ObjectType],
    op: Op,
    needle: &str,
) -> Vec<&'a ObjectType> {
    let by = |matches: &dyn Fn(&ObjectType) -> bool| -> Vec<&'a ObjectType> {
        types
            .iter()
            .filter(|object_type| matches(object_type))
            .collect()
    };
    let exact_key = by(&|t| t.key.to_lowercase() == needle);
    if !exact_key.is_empty() {
        return exact_key;
    }
    let exact_name = by(&|t| t.name.to_lowercase() == needle);
    if !exact_name.is_empty() || op == Op::Equals {
        return exact_name;
    }
    by(&|t| {
        text_matches(&t.key.to_lowercase(), op, needle)
            || text_matches(&t.name.to_lowercase(), op, needle)
    })
}

/// `Some(result)` for terms the object can be checked against, `None` otherwise.
pub(super) fn local_match(term: &Term, object: &ObjectSummary, space_name: &str) -> Option<bool> {
    let haystack = match term.key {
        Key::Name => object.name.as_str(),
        Key::Space => space_name,
        _ => return None,
    };
    Some(text_matches(
        &haystack.to_lowercase(),
        term.op,
        &term.value.to_lowercase(),
    ))
}

impl Filter {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    fn type_term(&self) -> Option<&Term> {
        self.terms.iter().find(|term| term.key == Key::Type)
    }

    #[must_use]
    pub fn has_type_term(&self) -> bool {
        self.type_term().is_some()
    }

    /// True when the filter lists the Bin: a positive `archived` term.
    #[must_use]
    pub fn shows_bin(&self) -> bool {
        self.terms
            .iter()
            .any(|term| term.key == Key::Archived && !term.negated)
    }

    /// Fails on the first term the current backend cannot evaluate, and on a Bin
    /// filter with a type term, which the backend cannot combine yet.
    pub fn check_supported(&self) -> Result<(), FilterError> {
        if let Some(term) = self.terms.iter().find(|term| !term.key.is_supported()) {
            return Err(FilterError::NotAvailable(term.key.name()));
        }
        if self.shows_bin() && self.has_type_term() {
            return Err(FilterError::BinWithType);
        }
        Ok(())
    }

    /// The type key the backend query should use, or `None` without a type term.
    /// A type term must match exactly one loaded type, by key or name.
    pub fn type_key(&self, types: &[ObjectType]) -> Result<Option<String>, FilterError> {
        let Some(term) = self.type_term() else {
            return Ok(None);
        };
        let needle = term.value.to_lowercase();
        let matched = ranked_types(types, term.op, &needle);
        match matched.as_slice() {
            [] => Err(FilterError::NoType(term.value.clone())),
            [only] => Ok(Some(only.key.clone())),
            many => Err(FilterError::AmbiguousType {
                value: term.value.clone(),
                keys: many
                    .iter()
                    .map(|object_type| object_type.key.clone())
                    .collect(),
            }),
        }
    }

    /// Checks an object against the local terms (`name`, `space`). Type terms
    /// were applied by the server query, and terms the backend cannot evaluate
    /// are skipped, so callers run `check_supported` first.
    #[must_use]
    pub fn matches(&self, object: &ObjectSummary, space_name: &str) -> bool {
        self.terms
            .iter()
            .all(|term| match local_match(term, object, space_name) {
                Some(found) => found != term.negated,
                None => true,
            })
    }
}
