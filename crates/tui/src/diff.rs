//! A line diff of two bodies, for the copy screen's comparison of a moved object
//! with an object already in the target. Pure: no IO.

/// One line of the comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffLine {
    /// In both bodies.
    Same(String),
    /// Only in the moved object.
    Moved(String),
    /// Only in the object already in the target.
    There(String),
}

/// Bodies are compared up to this many lines each. Longer bodies lose their tail.
const MAX_LINES: usize = 60;

/// The lines of `moved` and `there`, in order, with the lines they do not share
/// marked. Uses the longest common subsequence of the lines.
pub fn lines(moved: &str, there: &str) -> Vec<DiffLine> {
    let a: Vec<&str> = moved.lines().take(MAX_LINES).collect();
    let b: Vec<&str> = there.lines().take(MAX_LINES).collect();
    let common = common_table(&a, &b);
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            out.push(DiffLine::Same(a[i].to_owned()));
            i += 1;
            j += 1;
        } else if common[i + 1][j] >= common[i][j + 1] {
            out.push(DiffLine::Moved(a[i].to_owned()));
            i += 1;
        } else {
            out.push(DiffLine::There(b[j].to_owned()));
            j += 1;
        }
    }
    out.extend(
        a[i..]
            .iter()
            .map(|line| DiffLine::Moved((*line).to_owned())),
    );
    out.extend(
        b[j..]
            .iter()
            .map(|line| DiffLine::There((*line).to_owned())),
    );
    out
}

/// `common[i][j]`: the length of the longest common subsequence of `a[i..]` and
/// `b[j..]`.
fn common_table(a: &[&str], b: &[&str]) -> Vec<Vec<usize>> {
    let mut table = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            table[i][j] = if a[i] == b[j] {
                table[i + 1][j + 1] + 1
            } else {
                table[i + 1][j].max(table[i][j + 1])
            };
        }
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(text: &str) -> DiffLine {
        DiffLine::Same(text.into())
    }

    fn moved(text: &str) -> DiffLine {
        DiffLine::Moved(text.into())
    }

    fn there(text: &str) -> DiffLine {
        DiffLine::There(text.into())
    }

    #[test]
    fn equal_bodies_are_all_same() {
        assert_eq!(lines("a\nb", "a\nb"), vec![same("a"), same("b")]);
    }

    #[test]
    fn a_changed_line_is_moved_and_there() {
        assert_eq!(
            lines("a\nnew\nc", "a\nold\nc"),
            vec![same("a"), moved("new"), there("old"), same("c")]
        );
    }

    #[test]
    fn added_and_removed_lines_are_marked() {
        assert_eq!(
            lines("a\nb", "b\nc"),
            vec![moved("a"), same("b"), there("c")]
        );
    }

    #[test]
    fn an_empty_body_is_all_moved_or_all_there() {
        assert_eq!(lines("x", ""), vec![moved("x")]);
        assert_eq!(lines("", "y"), vec![there("y")]);
    }
}
