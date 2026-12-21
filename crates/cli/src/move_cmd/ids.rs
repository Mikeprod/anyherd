//! Object ids for `anyterm move --ids-file`. A line is either an id, or a row of
//! `anyterm list` (space, id, name, tab-separated). A row keeps only the ids of
//! the source space; the rest are counted and left out. Pure: no reads here.

use std::collections::HashSet;

#[cfg(test)]
mod tests;

/// One line of the input: its space when it is a list row, and the object id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdLine {
    pub space: Option<String>,
    pub id: String,
}

/// The ids the source space keeps, and how many rows named another space.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub ids: Vec<String>,
    pub other_space: usize,
}

/// Reads the input text. Blank lines and lines starting with `#` are skipped.
/// A line that is neither an id nor a three-field list row is an error.
pub fn parse_lines(text: &str) -> Result<Vec<IdLine>, String> {
    let mut lines = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        lines.push(parse_line(line, index + 1)?);
    }
    Ok(lines)
}

fn parse_line(line: &str, number: usize) -> Result<IdLine, String> {
    let fields: Vec<&str> = line.splitn(3, '\t').collect();
    let (space, id) = match fields.as_slice() {
        [id] => (None, id.trim()),
        [space, id, _] => (Some(space.trim().to_owned()), id.trim()),
        _ => {
            return Err(format!(
                "line {number}: expected an object id, or an `anyterm list` row with three tab-separated fields"
            ))
        }
    };
    if id.is_empty() {
        return Err(format!("line {number}: the object id is empty"));
    }
    Ok(IdLine {
        space,
        id: id.to_owned(),
    })
}

/// Keeps the ids of the source space. A row names its space by name or by id.
/// A line with no space is kept as it is.
pub fn select(lines: &[IdLine], source_name: &str, source_id: &str) -> Selection {
    let mut picked = Selection::default();
    for line in lines {
        match &line.space {
            Some(space) if space != source_name && space != source_id => {
                picked.other_space += 1;
            }
            _ => picked.ids.push(line.id.clone()),
        }
    }
    picked.ids = dedupe(picked.ids);
    picked
}

/// The ids named on the command line, then the ids from the file, each once.
pub fn merge(positional: &[String], from_file: Vec<String>) -> Vec<String> {
    let all = positional.iter().cloned().chain(from_file).collect();
    dedupe(all)
}

/// Keeps the first occurrence of each id, in order.
fn dedupe(ids: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    ids.into_iter()
        .filter(|id| seen.insert(id.clone()))
        .collect()
}
