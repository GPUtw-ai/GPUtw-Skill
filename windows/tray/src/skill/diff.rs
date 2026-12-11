//! Line differences between a local file and the packaged version, in unified format.

use std::fmt::Write;

const CONTEXT: usize = 3;
/// Above this many table cells the changed region is shown as one removal and one addition.
const MAX_CELLS: usize = 4_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line<'a> {
    Same(&'a str),
    Removed(&'a str),
    Added(&'a str),
}

/// An empty string when both sides have the same lines.
pub fn unified(old_label: &str, new_label: &str, old: &[u8], new: &[u8]) -> String {
    let (Ok(old), Ok(new)) = (std::str::from_utf8(old), std::str::from_utf8(new)) else {
        return format!("Binary files {old_label} and {new_label} differ\n");
    };
    let old: Vec<&str> = old.lines().collect();
    let new: Vec<&str> = new.lines().collect();
    let lines = compare(&old, &new);
    let mut output = String::new();
    for (start, end) in hunks(&lines) {
        if output.is_empty() {
            let _ = writeln!(output, "--- {old_label}\n+++ {new_label}");
        }
        let (old_before, new_before) = counts(&lines[..start]);
        let (old_count, new_count) = counts(&lines[start..end]);
        let _ = writeln!(
            output,
            "@@ -{} +{} @@",
            range(old_before, old_count),
            range(new_before, new_count)
        );
        for line in &lines[start..end] {
            let _ = match line {
                Line::Same(text) => writeln!(output, " {text}"),
                Line::Removed(text) => writeln!(output, "-{text}"),
                Line::Added(text) => writeln!(output, "+{text}"),
            };
        }
    }
    output
}

fn compare<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<Line<'a>> {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let suffix = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let mut lines: Vec<Line<'a>> = old[..prefix].iter().copied().map(Line::Same).collect();
    lines.extend(middle(
        &old[prefix..old.len() - suffix],
        &new[prefix..new.len() - suffix],
    ));
    lines.extend(old[old.len() - suffix..].iter().copied().map(Line::Same));
    lines
}

/// Longest common subsequence over the lines that differ.
fn middle<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<Line<'a>> {
    let columns = new.len() + 1;
    if (old.len() + 1).saturating_mul(columns) > MAX_CELLS {
        let removed = old.iter().copied().map(Line::Removed);
        return removed
            .chain(new.iter().copied().map(Line::Added))
            .collect();
    }
    let mut lengths = vec![0u32; (old.len() + 1) * columns];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            lengths[i * columns + j] = if old[i] == new[j] {
                lengths[(i + 1) * columns + j + 1] + 1
            } else {
                lengths[(i + 1) * columns + j].max(lengths[i * columns + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut lines = Vec::new();
    while i < old.len() && j < new.len() {
        if old[i] == new[j] {
            lines.push(Line::Same(old[i]));
            i += 1;
            j += 1;
        } else if lengths[(i + 1) * columns + j] >= lengths[i * columns + j + 1] {
            lines.push(Line::Removed(old[i]));
            i += 1;
        } else {
            lines.push(Line::Added(new[j]));
            j += 1;
        }
    }
    lines.extend(old[i..].iter().copied().map(Line::Removed));
    lines.extend(new[j..].iter().copied().map(Line::Added));
    lines
}

/// Ranges of `lines` to print, each change with up to three lines of context.
fn hunks(lines: &[Line]) -> Vec<(usize, usize)> {
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if matches!(line, Line::Same(_)) {
            continue;
        }
        let start = index.saturating_sub(CONTEXT);
        let end = (index + 1 + CONTEXT).min(lines.len());
        match ranges.last_mut() {
            Some(last) if start <= last.1 => last.1 = end,
            _ => ranges.push((start, end)),
        }
    }
    ranges
}

/// Lines on the old side and on the new side.
fn counts(lines: &[Line]) -> (usize, usize) {
    let old = lines
        .iter()
        .filter(|line| !matches!(line, Line::Added(_)))
        .count();
    let new = lines
        .iter()
        .filter(|line| !matches!(line, Line::Removed(_)))
        .count();
    (old, new)
}

fn range(before: usize, count: usize) -> String {
    match count {
        0 => format!("{before},0"),
        1 => format!("{}", before + 1),
        _ => format!("{},{count}", before + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::unified;

    #[test]
    fn identical_files_have_no_diff() {
        assert_eq!(unified("a", "b", b"x\ny\n", b"x\r\ny"), "");
    }

    #[test]
    fn changes_show_three_lines_of_context() {
        let old = "1\n2\n3\n4\n5\n6\n7\n8\n9\n";
        let new = "1\n2\n3\n4\nfive\n6\n7\n8\n9\n";
        assert_eq!(
            unified("local", "package", old.as_bytes(), new.as_bytes()),
            "--- local\n+++ package\n@@ -2,7 +2,7 @@\n 2\n 3\n 4\n-5\n+five\n 6\n 7\n 8\n"
        );
    }

    #[test]
    fn distant_changes_get_separate_hunks_and_insertions_count_from_zero() {
        let old = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\n";
        let new = "new\na\nb\nc\nd\ne\nf\ng\nh\ni\n";
        assert_eq!(
            unified("l", "p", old.as_bytes(), new.as_bytes()),
            "--- l\n+++ p\n@@ -1,3 +1,4 @@\n+new\n a\n b\n c\n@@ -7,4 +8,3 @@\n g\n h\n i\n-j\n"
        );
        assert_eq!(
            unified("l", "p", b"", b"x\n"),
            "--- l\n+++ p\n@@ -0,0 +1 @@\n+x\n"
        );
    }

    #[test]
    fn binary_files_are_not_shown() {
        assert_eq!(
            unified("l", "p", &[0xff, 0xfe], b"text"),
            "Binary files l and p differ\n"
        );
    }
}
