use super::{Filter, FilterError, Key, Op, Term};

/// Parses a filter string. An empty string is an empty filter.
pub fn parse(input: &str) -> Result<Filter, FilterError> {
    let terms = tokenize(input)?
        .iter()
        .map(|raw| parse_term(raw))
        .collect::<Result<Vec<_>, _>>()?;
    let filter = Filter { terms };
    if filter.terms.iter().filter(|t| t.key == Key::Type).count() > 1 {
        return Err(FilterError::MultipleTypes);
    }
    Ok(filter)
}

/// Splits on whitespace outside double quotes. Quotes stay in the token and
/// are removed later, so error messages show the term as typed.
pub(super) fn tokenize(input: &str) -> Result<Vec<String>, FilterError> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    for ch in input.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                current.push(ch);
            }
            c if c.is_whitespace() && !in_quotes => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if in_quotes {
        return Err(FilterError::UnclosedQuote);
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    Ok(tokens)
}

pub(super) fn parse_term(raw: &str) -> Result<Term, FilterError> {
    let (negated, body) = match raw.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, raw),
    };
    match body.find([':', '=']) {
        Some(at) => {
            let op = if body[at..].starts_with(':') {
                Op::Contains
            } else {
                Op::Equals
            };
            keyed_term(raw, negated, &body[..at], op, &body[at + 1..])
        }
        None => flag_term(raw, negated, body),
    }
}

pub(super) fn keyed_term(
    raw: &str,
    negated: bool,
    name: &str,
    op: Op,
    value: &str,
) -> Result<Term, FilterError> {
    let key = Key::from_name(name).ok_or_else(|| FilterError::UnknownKey(name.to_owned()))?;
    if key.is_flag() {
        return Err(FilterError::FlagWithValue(name.to_owned()));
    }
    let value = unquote(value);
    if value.is_empty() {
        return Err(FilterError::EmptyValue(raw.to_owned()));
    }
    if key == Key::Type && negated {
        return Err(FilterError::NegatedType);
    }
    Ok(Term {
        key,
        op,
        value: value.to_owned(),
        negated,
    })
}

pub(super) fn flag_term(raw: &str, negated: bool, name: &str) -> Result<Term, FilterError> {
    match Key::from_name(name) {
        Some(key) if key.is_flag() => Ok(Term {
            key,
            op: Op::Flag,
            value: String::new(),
            negated,
        }),
        _ => Err(FilterError::NotATerm(raw.to_owned())),
    }
}

pub(super) fn unquote(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .unwrap_or(value)
}
