//! Search of the Localização das UTRs table, the same rule as the Python app (search.fold, matching_rows): the
//! typed text in any column, ignoring case and accents ("forca" finds "Casa de Força" and the other way round).

use std::collections::HashSet;

/// Search form of a text: lower case, no accents.
pub fn fold(text: &str) -> String {
    // shortcut: only the accented letters of Portuguese and Spanish, the ones the tables use; a full Unicode
    // decomposition would need a crate.
    text.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            'ñ' | 'Ñ' => 'n',
            c => c,
        })
        .flat_map(char::to_lowercase)
        .collect()
}

/// The search rule: `cell` holds the folded `needle`.
fn holds(cell: &str, needle: &str) -> bool {
    fold(cell).contains(needle)
}

/// Indexes of the rows with the (trimmed) text in any cell; every row for an empty text.
pub fn matching_rows(rows: &[Vec<String>], text: &str) -> Vec<usize> {
    let needle = fold(text.trim());
    rows.iter()
        .enumerate()
        .filter(|(_, row)| needle.is_empty() || row.iter().any(|cell| holds(cell, &needle)))
        .map(|(i, _)| i)
        .collect()
}

/// "Ir": the cells (row, column) holding the (trimmed) text; none for an empty text.
pub fn matching_cells(rows: &[Vec<String>], text: &str) -> HashSet<(usize, usize)> {
    let needle = fold(text.trim());
    if needle.is_empty() {
        return HashSet::new();
    }
    rows.iter()
        .enumerate()
        .flat_map(|(r, row)| row.iter().enumerate().map(move |(c, cell)| (r, c, cell)))
        .filter(|(_, _, cell)| holds(cell, &needle))
        .map(|(r, c, _)| (r, c))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data;

    fn row(cells: &[&str]) -> Vec<String> {
        cells.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn search_ignores_case_and_accents_both_ways() {
        assert_eq!(fold("Força Ação"), "forca acao");
        let rows = [
            row(&["UTR501", "Casa de Força"]),
            row(&["UTR520", "GIS"]),
            row(&["SEMD1", "-"]),
        ];
        assert_eq!(matching_rows(&rows, "forca"), [0]);
        assert_eq!(matching_rows(&rows, " FORÇA "), [0]);
        assert_eq!(matching_rows(&rows, "utr5"), [0, 1]);
        assert_eq!(matching_rows(&rows, ""), [0, 1, 2]);
        assert!(matching_rows(&rows, "forte").is_empty());
        assert!(matching_cells(&rows, " ").is_empty());
    }

    // The real UTR table: "Ir" marks only the cells that hold the text, and the copy of the marks keeps the rows.
    #[test]
    fn marks_and_their_copy_on_the_utr_table() {
        let rtu = data::rtu_rows();
        let location = data::RTU_HEADERS.iter().position(|h| *h == "Localização").unwrap();
        let marks = matching_cells(&rtu, "forca");
        assert!(!marks.is_empty() && marks.iter().all(|&(_, c)| c == location), "{marks:?}");
        // Two marks in one row are one line, tab-separated.
        let rows = [row(&["UTR501", "a", "x", "b"]), row(&["UTR502", "a", "y", "z"])];
        let marks = matching_cells(&rows, "a");
        assert_eq!(marks.len(), 2);
        let both = HashSet::from([(0, 1), (0, 3), (1, 1)]);
        assert_eq!(data::cells_tsv(&rows, &both), format!("a\tb{}a", data::LINE_END));
        // Filter after a sort ("--sort 6" with a search): the rows found keep the order of the column.
        let order = data::sorted(&rtu, Some(data::Sort { col: 6, descending: false }));
        let sorted: Vec<Vec<String>> = order.into_iter().map(|i| rtu[i].clone()).collect();
        let found: Vec<&str> = matching_rows(&sorted, "UTR5").into_iter().map(|i| sorted[i][6].as_str()).collect();
        assert!(found.len() > 2);
        assert!(found.is_sorted_by(|a, b| data::compare_cells(a, b).is_le()), "{found:?}");
    }
}
