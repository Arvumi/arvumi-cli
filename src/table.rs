//! Plain-text tables whose columns are sized to fit their contents.

/// Space between adjacent columns.
const GAP: &str = "  ";

/// Renders `headers` and `rows` as aligned columns, each as wide as its
/// widest cell, followed by a dashed rule under the header. The last column is
/// not padded, so lines carry no trailing whitespace.
pub fn render<S: AsRef<str>>(headers: &[&str], rows: &[Vec<S>]) -> String {
    let mut widths: Vec<usize> = headers.iter().map(|h| h.chars().count()).collect();
    for row in rows {
        for (width, cell) in widths.iter_mut().zip(row) {
            *width = (*width).max(cell.as_ref().chars().count());
        }
    }

    let mut out = String::new();
    push_line(&mut out, &widths, headers.iter().copied());
    let rule = widths.iter().sum::<usize>() + GAP.len() * widths.len().saturating_sub(1);
    out.push_str(&"-".repeat(rule));
    out.push('\n');
    for row in rows {
        push_line(&mut out, &widths, row.iter().map(AsRef::as_ref));
    }
    out
}

fn push_line<'a>(out: &mut String, widths: &[usize], cells: impl Iterator<Item = &'a str>) {
    let last = widths.len().saturating_sub(1);
    for (i, (cell, width)) in cells.zip(widths).enumerate() {
        if i > 0 {
            out.push_str(GAP);
        }
        if i == last {
            out.push_str(cell);
        } else {
            out.push_str(&format!("{cell:<width$}"));
        }
    }
    out.push('\n');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_fit_their_widest_cell() {
        let rows = vec![
            vec![
                "ready",
                "0193a5e2-7c1f-7d3a-9b2e-4f5a6b7c8d9e",
                "a.arvumi.app",
            ],
            vec!["failed", "x", "a-very-long-subdomain-name.arvumi.app"],
        ];
        assert_eq!(
            render(&["STATUS", "ID", "DOMAIN"], &rows),
            "\
STATUS  ID                                    DOMAIN
-----------------------------------------------------------------------------------
ready   0193a5e2-7c1f-7d3a-9b2e-4f5a6b7c8d9e  a.arvumi.app
failed  x                                     a-very-long-subdomain-name.arvumi.app
"
        );
    }

    #[test]
    fn header_sets_width_when_cells_are_shorter() {
        let rows = vec![vec!["a", "b"]];
        assert_eq!(
            render(&["LONGER", "X"], &rows),
            "LONGER  X\n---------\na       b\n"
        );
    }

    #[test]
    fn empty_table_has_header_only() {
        let rows: Vec<Vec<String>> = Vec::new();
        assert_eq!(render(&["A", "B"], &rows), "A  B\n----\n");
    }
}
