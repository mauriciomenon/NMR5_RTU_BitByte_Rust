//! Search of the Localização das UTRs table, the same rule as the Python app (table_copy.fold, row_matches): the
//! typed text in any column, ignoring case and accents ("forca" finds "Casa de Força" and the other way round).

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

/// Indexes of the rows with the (trimmed) text in any cell; every row for an empty text.
pub fn matching_rows(rows: &[Vec<String>], text: &str) -> Vec<usize> {
    let needle = fold(text.trim());
    rows.iter()
        .enumerate()
        .filter(|(_, row)| needle.is_empty() || row.iter().any(|cell| fold(cell).contains(&needle)))
        .map(|(i, _)| i)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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
    }
}
