//! UTR, channel/protocol and cable tables: the same data/*.csv files the Python app ships, built into the exe.

use std::cmp::Ordering;
use std::collections::HashSet;

pub const RTU_HEADERS: [&str; 8] = [
    "UTR",
    "SOM",
    "Logic",
    "Link",
    "Localização",
    "Unidade",
    "Cota [m]",
    "Eixo",
];
pub const CHANNEL_HEADERS: [&str; 10] = [
    "UTR",
    "Logic",
    "Canal",
    "Canal alternativo",
    "Endereço no canal",
    "Protocolo",
    "Tipo do canal",
    "Baud",
    "IP",
    "Porta",
];
/// Lines under the channel table (owner 20/11: the IEC 104 note moved here from the UTR tab; its UTRs get a "*").
pub const CHANNEL_NOTES: [&str; 2] = [
    "Fonte: database SCADA NMR5 (RANGER_SORTU + RANGER_SOPCP).",
    "Obs. UTR-506 e UTR-506-1 utilizam o protocolo IEC 60870-5-104 atualmente.",
];

pub const CABLE_HEADERS: [&str; 6] = ["Cor", "P&B", "Par", "Fio", "Anilha", "Cor Anilha"];
pub const CABLE_TITLE: &str = "Código e Cores dos Cabos de UTRs (6006-DC-7199-E R1)";
/// Columns of the cable table that hold a color name (Cor, P&B, Cor Anilha): a small square of the color comes
/// before it.
pub const CABLE_COLOR_COLUMNS: [usize; 3] = [0, 1, CABLE_RING_COLOR];

/// Sober tone of a cable color name, for the square beside it (owner 19/11: few, serious colors).
pub fn color_swatch(name: &str) -> Option<u32> {
    Some(match name {
        "Azul" => 0x3d5a80,
        "Vermelho" => 0x9b3b3b,
        "Cinza" => 0x8a9099,
        "Amarelo" => 0xc9a43a,
        "Verde" => 0x4f7f5a,
        "Marrom" => 0x6e4f3a,
        "Preto" => 0x2b2b2b,
        "Branco" => 0xffffff,
        "Ciano" => 0x4f97a3,
        "Rosa" => 0xc48b9f,
        "Laranja" => 0xc27a3a,
        "Violeta" => 0x6d5c94,
        _ => return None,
    })
}
/// Ring colors whose rows stand for a group of 9 conductors (4 pairs + Ciano).
pub const CABLE_GROUP_RINGS: [&str; 2] = ["Laranja", "Violeta"];

const RTU_CSV: &str = include_str!("../data/rtu_rows.csv");
const CHANNEL_CSV: &str = include_str!("../data/rtu_channel_rows.csv");
const CABLE_CSV: &str = include_str!("../data/cable_rows.csv");

pub type Rows = Vec<Vec<String>>;

/// Data rows of a table CSV (header line dropped). Quoted fields may hold commas ("127,6"); fields are
/// trimmed and blank lines skipped, like the Python reader.
pub fn parse_csv(text: &str) -> Rows {
    let mut rows = Vec::new();
    for line in text.trim_start_matches('\u{feff}').lines().skip(1) {
        let mut fields = vec![String::new()];
        let mut quoted = false;
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '"' if quoted && chars.peek() == Some(&'"') => {
                    chars.next();
                    fields.last_mut().unwrap().push('"');
                }
                '"' => quoted = !quoted,
                ',' if !quoted => fields.push(String::new()),
                _ => fields.last_mut().unwrap().push(c),
            }
        }
        let fields: Vec<String> = fields.iter().map(|f| f.trim().to_string()).collect();
        if fields.iter().any(|f| !f.is_empty()) {
            rows.push(fields);
        }
    }
    rows
}

pub fn rtu_rows() -> Rows {
    parse_csv(RTU_CSV)
}

pub fn channel_rows() -> Rows {
    parse_csv(CHANNEL_CSV)
}

pub fn cable_rows() -> Rows {
    parse_csv(CABLE_CSV)
}

/// Channel columns on screen: IP and Porta leave the table and become the hover text of their rows.
pub const CHANNEL_SHOWN: usize = 8;

/// After a value that a note under the table explains (the IEC 104 UTRs): on screen only, never copied.
pub const NOTE_MARK: char = '*';

/// (IP, port) of a channel row with an IEC 104 address (UTR506, UTR506-1), None for serial rows.
pub fn channel_address(row: &[String]) -> Option<(&str, &str)> {
    let (ip, port) = (row.get(CHANNEL_SHOWN)?, row.get(CHANNEL_SHOWN + 1)?);
    (!ip.is_empty()).then_some((ip.as_str(), port.as_str()))
}

/// Hover text of a channel row with an IEC 104 address.
pub fn channel_tip((ip, port): (&str, &str)) -> String {
    format!("IEC 104 (TCP): IP {ip}, porta {port}")
}

/// Entries of the copy menus (right click, Editar), the same in the five apps.
pub const COPY: &str = "Copiar";
pub const COPY_VALUE: &str = "Copiar valor";
pub const COPY_ROW: &str = "Copiar linha";
pub const COPY_TABLE: &str = "Copiar tabela";
pub const COPY_HEADER: &str = "Copiar cabeçalho";
pub const COPY_ADDRESS: &str = "Copiar IP e porta";

/// Line end of copied text: the system's, the one its spreadsheets and editors expect (as the Python os.linesep;
/// GPUI and Qt put the text on the clipboard as is).
pub const LINE_END: &str = if cfg!(windows) { "\r\n" } else { "\n" };

/// Tab-separated lines (Excel pastes them as cells). Tabs and line breaks inside a cell become spaces.
pub fn tsv<'a>(rows: impl IntoIterator<Item = &'a [String]>) -> String {
    rows.into_iter()
        .map(|row| {
            row.iter()
                .map(|c| c.replace(['\t', '\r', '\n'], " "))
                .collect::<Vec<_>>()
                .join("\t")
        })
        .collect::<Vec<_>>()
        .join(LINE_END)
}

/// The cells (row, column) of `rows` laid out by row, as the Python app copies the cells "Ir" marked: one line per
/// row, its cells tab-separated, in table order.
pub fn cells_tsv(rows: &[Vec<String>], cells: &HashSet<(usize, usize)>) -> String {
    let mut marks: Vec<(usize, usize)> = cells.iter().copied().collect();
    marks.sort_unstable();
    let lines: Rows = marks
        .chunk_by(|a, b| a.0 == b.0)
        .map(|line| line.iter().map(|&(r, c)| rows[r][c].clone()).collect())
        .collect();
    tsv(lines.iter().map(Vec::as_slice))
}

/// Marks of a cable group row, closed and open, before its Par value: on screen only, never copied (as the Python
/// CABLE_GROUP_CLOSED/OPEN).
pub const CABLE_GROUP_CLOSED: &str = "\u{25b8}";
pub const CABLE_GROUP_OPEN: &str = "\u{25be}";
/// Hover text of a group row, closed and open; a click, Enter or Espaço toggles it.
pub const CABLE_GROUP_TIPS: [&str; 2] = ["Abrir os 9 condutores do grupo", "Fechar o grupo"];
/// Columns of a cable row read by the group rules (Par, Fio, Anilha, Cor Anilha).
pub const CABLE_PAIR: usize = 2;
pub const CABLE_WIRE: usize = 3;
pub const CABLE_RING: usize = 4;
pub const CABLE_RING_COLOR: usize = 5;

pub fn is_cable_group(row: &[String]) -> bool {
    CABLE_GROUP_RINGS.contains(&row[CABLE_RING_COLOR].as_str())
}

/// The 9 conductor rows of a Laranja/Violeta group, as in document 6006-DC-7199-E: colors repeat the first
/// 9 (Rosa) rows; pairs and wires count from the first of the group ranges ("17-20", "51-59").
pub fn cable_group_rows(cables: &Rows, group: &[String]) -> Rows {
    let first = |s: &str| s.split('-').next().and_then(|p| p.parse::<u32>().ok()).unwrap_or(0);
    let (first_pair, first_wire) = (first(&group[CABLE_PAIR]), first(&group[CABLE_WIRE]));
    cables[..9]
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let pair = if i == 8 {
                "-".to_string()
            } else {
                (first_pair + i as u32 / 2).to_string()
            };
            let mut conductor = vec![
                row[0].clone(),
                row[1].clone(),
                pair,
                format!("{:02}", first_wire + i as u32),
            ];
            conductor.extend_from_slice(&group[CABLE_RING..]);
            conductor
        })
        .collect()
}

/// Cable rows as shown, in the order of `sort`: group rows (with their index in `cables`) and, under an open group,
/// its 9 conductors in their own order. A group sorts by its own values and its conductors follow it both ways.
pub fn cable_shown(cables: &Rows, sort: Option<Sort>, open: &HashSet<usize>) -> Vec<(Option<usize>, Vec<String>)> {
    let mut shown = Vec::new();
    for i in sorted(cables, sort) {
        let row = &cables[i];
        shown.push((is_cable_group(row).then_some(i), row.clone()));
        if open.contains(&i) {
            shown.extend(cable_group_rows(cables, row).into_iter().map(|r| (None, r)));
        }
    }
    shown
}

/// A table sorted by a click on a header: the column and its direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    pub col: usize,
    pub descending: bool,
}

/// Value of a number cell: ASCII digits, sign, point and exponent only (f64 alone also takes "inf" and "nan").
fn number(cell: &str) -> Option<f64> {
    cell.bytes()
        .all(|b| b.is_ascii_digit() || b"+-.e".contains(&b))
        .then(|| cell.parse().ok())
        .flatten()
}

/// Order of two cells, as the Python app's sort_key: numbers (decimal comma or point, "127,6") first, by value;
/// then text, ignoring case.
pub fn compare_cells(a: &str, b: &str) -> Ordering {
    let number = |s: &str| number(&s.trim().replace(',', "."));
    match (number(a), number(b)) {
        (Some(x), Some(y)) => x.total_cmp(&y),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.trim().to_lowercase().cmp(&b.trim().to_lowercase()),
    }
}

/// Indexes of `rows` in the order of `sort` (the data order without one). Stable both ways: equal cells keep the
/// data order.
pub fn sorted(rows: &[Vec<String>], sort: Option<Sort>) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    if let Some(Sort { col, descending }) = sort {
        order.sort_by(|&a, &b| {
            let o = compare_cells(&rows[a][col], &rows[b][col]);
            if descending { o.reverse() } else { o }
        });
    }
    order
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
}

/// What a table cell holds; a column takes the highest kind of its cells (one text cell makes it a text column).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CellKind {
    /// "", "-" or "--" (no value): does not decide the column.
    Empty,
    Number,
    /// Range (0-2047), hex (0x4ccc) or IP address.
    Code,
    Text,
}

impl CellKind {
    /// Owner 19/11 (REGRA_VISUAL.md updated): numbers, ranges and short codes centered, text left.
    pub fn align(self) -> Align {
        match self {
            CellKind::Number | CellKind::Code => Align::Center,
            CellKind::Empty | CellKind::Text => Align::Left,
        }
    }
}

pub fn cell_kind(cell: &str) -> CellKind {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    // A range may group thousands with a dot (10.000-11.023).
    let range = cell
        .split_once('-')
        .is_some_and(|(a, b)| digits(&a.replace('.', "")) && digits(&b.replace('.', "")));
    let hex = cell
        .strip_prefix("0x")
        .is_some_and(|h| !h.is_empty() && h.bytes().all(|b| b.is_ascii_hexdigit()));
    let ip = cell.split('.').count() == 4 && cell.split('.').all(digits);
    match cell {
        "" | "-" | "--" => CellKind::Empty,
        _ if range || hex || ip => CellKind::Code,
        // A decimal comma ("127,6") is text here; sorting reads it as a number.
        _ if number(cell).is_some() => CellKind::Number,
        _ => CellKind::Text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(cells: &[&str]) -> Vec<String> {
        cells.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn tsv_pastes_as_cells() {
        let rows = [row(&["UTR501", "1"]), row(&["a\tb", "c\nd"])];
        assert_eq!(
            tsv(rows.iter().map(Vec::as_slice)),
            format!("UTR501\t1{LINE_END}a b\tc d")
        );
    }

    #[test]
    fn only_the_iec_104_rows_get_an_address_tip() {
        let rows = channel_rows();
        let tips: Vec<String> = rows
            .iter()
            .filter_map(|r| channel_address(r))
            .map(channel_tip)
            .collect();
        assert_eq!(
            tips,
            [
                "IEC 104 (TCP): IP 172.31.93.14, porta 2404",
                "IEC 104 (TCP): IP 172.31.93.56, porta 2404"
            ]
        );
        assert_eq!(CHANNEL_HEADERS[CHANNEL_SHOWN..], ["IP", "Porta"]);
    }

    #[test]
    fn cell_kinds_give_the_column_alignment() {
        for (cell, kind) in [
            ("6553", CellKind::Number),
            ("-0.00152593", CellKind::Number),
            ("1.23457e+06", CellKind::Number),
            ("0x4ccc", CellKind::Code),
            ("0-2047", CellKind::Code),
            ("10000-11023", CellKind::Code),
            ("10.0.0.1", CellKind::Code),
            ("--", CellKind::Empty),
            ("", CellKind::Empty),
            ("UTR501", CellKind::Text),
            ("C-D", CellKind::Text),
            ("inf", CellKind::Text),
            ("PNTNO = BITBYT", CellKind::Text),
        ] {
            assert_eq!(cell_kind(cell), kind, "{cell}");
        }
        assert_eq!(CellKind::Number.align(), Align::Center);
        assert_eq!(CellKind::Code.align(), Align::Center);
        assert_eq!(CellKind::Text.align(), Align::Left);
        // A column of ranges with one "-" (pseudo point) stays a centered code column.
        assert_eq!(cell_kind("-").max(cell_kind("0-2047")), CellKind::Code);
        assert_eq!(cell_kind("10.000-11.023"), CellKind::Code);
    }

    #[test]
    fn the_note_mark_is_on_the_rows_of_the_note() {
        // The "*" of the table marks exactly the rows the note is about (the IEC 104 ones).
        let marked: Vec<String> = channel_rows()
            .into_iter()
            .filter(|r| channel_address(r).is_some())
            .map(|r| r[0].clone())
            .collect();
        assert_eq!(marked, ["UTR506", "UTR506-1"]);
    }

    #[test]
    fn csv_headers_are_the_python_and_cpp_ones() {
        assert_eq!(
            RTU_CSV.lines().next(),
            Some("utr,som,logic,link,localizacao,unidade,cota,eixo")
        );
        assert_eq!(CABLE_CSV.lines().next(), Some("cor,pb,par,fio,anilha,corAnilha"));
        assert_eq!(
            CHANNEL_CSV.lines().next(),
            Some("utr,logic,canal,canal_alternativo,endereco,protocolo,tipo_canal,baud,ip,porta")
        );
    }

    #[test]
    fn rtu_table_has_66_rows_ending_with_semd() {
        let rtu = rtu_rows();
        assert_eq!(rtu.len(), 66);
        assert!(rtu.iter().all(|r| r.len() == 8));
        assert_eq!(rtu[64], row(&["SEMD1", "-", "102", "68", "-", "-", "-", "-"]));
        assert_eq!(rtu[65], row(&["SEMD3", "-", "105", "72", "-", "-", "-", "-"]));
        let names: std::collections::HashSet<_> = rtu.iter().map(|r| &r[0]).collect();
        assert_eq!(names.len(), 66);
        // Quoted decimal comma stays one field.
        assert_eq!(rtu.iter().find(|r| r[0] == "UTR532").unwrap()[6], "127,6");
    }

    #[test]
    fn channel_table_rows() {
        let ch = channel_rows();
        assert_eq!(ch.len(), 66);
        assert!(ch.iter().all(|r| r.len() == CHANNEL_HEADERS.len()));
        // Same UTRs and Logic, in the same order, as the UTR table.
        assert_eq!(
            ch.iter().map(|r| (&r[0], &r[1])).collect::<Vec<_>>(),
            rtu_rows().iter().map(|r| (&r[0], &r[2])).collect::<Vec<_>>()
        );
        let by = |u: &str| ch.iter().find(|r| r[0] == u).unwrap().clone();
        assert_eq!(
            by("UTR501"),
            row(&[
                "UTR501",
                "1",
                "1",
                "129",
                "1",
                "IEC 60870-5-101",
                "PCI",
                "19200",
                "",
                ""
            ])
        );
        let u506 = by("UTR506");
        assert_eq!(
            (&*u506[2], &*u506[4], &*u506[5], &*u506[6]),
            ("73", "1", "IEC 60870-5-104", "TCP")
        );
        assert_eq!(u506[7..], row(&["", "172.31.93.14", "2404"])[..]);
        assert_eq!(by("UTR506-1")[8], "172.31.93.56");
        assert_eq!(by("SEMD3")[1..3], row(&["105", "71"])[..]);
    }

    #[test]
    fn cable_groups_expand_to_the_document_rows() {
        let cables = cable_rows();
        assert_eq!(cables.len(), 42);
        let groups: Vec<_> = cables.iter().filter(|r| is_cable_group(r)).collect();
        let doc = [
            ["17-20", "51-59", "I", "Laranja"],
            ["21-24", "61-69", "II", "Laranja"],
            ["25-28", "71-79", "III", "Laranja"],
            ["29-32", "81-89", "IV", "Laranja"],
            ["33-36", "91-99", "I", "Violeta"],
            ["37-40", "01-09", "II", "Violeta"],
        ];
        assert_eq!(
            groups.iter().map(|g| g[2..6].to_vec()).collect::<Vec<_>>(),
            doc.map(|d| row(&d))
        );
        let rosa: Vec<_> = cables.iter().filter(|r| r[5] == "Rosa").collect();
        let numbers: Vec<u32> = rosa.iter().map(|r| r[3].parse().unwrap()).collect();
        assert_eq!(numbers, (11..50).filter(|n| n % 10 != 0).collect::<Vec<_>>());

        let mut wires = std::collections::HashMap::new();
        for g in &groups {
            let rows = cable_group_rows(&cables, g);
            assert_eq!(rows.len(), 9);
            assert_eq!(format!("{}-{}", rows[0][3], rows[8][3]), g[3]);
            for r in rows {
                wires.insert(r[3].clone(), r);
            }
        }
        assert_eq!(wires.len(), 54);
        assert_eq!(wires["95"], row(&["Verde", "Preto", "35", "95", "I", "Violeta"]));
        assert_eq!(wires["09"], row(&["Ciano", "-", "-", "09", "II", "Violeta"]));
        assert_eq!(wires["51"], row(&["Azul", "Preto", "17", "51", "I", "Laranja"]));
        // Same rule gives the Rosa rows the document prints one by one.
        let rosa_group = row(&["-", "-", "1-4", "11-19", "I", "Rosa"]);
        assert_eq!(cable_group_rows(&cables, &rosa_group), cables[..9].to_vec());
    }

    #[test]
    fn sort_puts_numbers_first_by_value_then_text_ignoring_case() {
        let by = |col, descending| Some(Sort { col, descending });
        let rows: Rows = ["b", "127,6", "-", "A", "124", "10.5", "utr5", "132"]
            .map(|c| row(&[c]))
            .to_vec();
        let texts = |order: Vec<usize>| -> Vec<String> { order.into_iter().map(|i| rows[i][0].clone()).collect() };
        let ascending = ["10.5", "124", "127,6", "132", "-", "A", "b", "utr5"];
        assert_eq!(texts(sorted(&rows, by(0, false))), ascending);
        assert_eq!(
            texts(sorted(&rows, by(0, true))),
            ascending.into_iter().rev().collect::<Vec<_>>()
        );
        assert_eq!(sorted(&rows, None), (0..rows.len()).collect::<Vec<_>>());
        // Stable both ways: "1,0" = "1" and "x" = "X" keep their data order.
        let ties: Rows = ["x", "1,0", "X", "1"].map(|c| row(&[c])).to_vec();
        assert_eq!(sorted(&ties, by(0, false)), [1, 3, 0, 2]);
        assert_eq!(sorted(&ties, by(0, true)), [0, 2, 1, 3]);
        // Cota [m] of the UTR table, as the Python test: by value (127,6 between 124 and 132), then "-".
        let rtu = rtu_rows();
        let cotas: Vec<&str> = sorted(&rtu, by(6, false))
            .into_iter()
            .map(|i| rtu[i][6].as_str())
            .collect();
        let values: Vec<f64> = cotas.iter().map_while(|c| c.replace(',', ".").parse().ok()).collect();
        assert!(values.is_sorted() && values.contains(&127.6), "{cotas:?}");
        assert!(cotas[values.len()..].iter().all(|c| *c == "-"), "{cotas:?}");
    }

    #[test]
    fn open_cable_groups_stay_together_when_sorted() {
        let cables = cable_rows();
        let groups = [("51-59", 51), ("91-99", 91), ("01-09", 1)];
        let open: HashSet<usize> = (0..cables.len())
            .filter(|&i| groups.iter().any(|(wires, _)| cables[i][3] == *wires))
            .collect();
        for col in [0, 2, 3, 5] {
            for descending in [false, true] {
                let shown = cable_shown(&cables, Some(Sort { col, descending }), &open);
                assert_eq!(shown.len(), 42 + 27);
                let wires: Vec<&str> = shown.iter().map(|(_, r)| r[3].as_str()).collect();
                for (group, first) in groups {
                    let start = wires.iter().position(|w| *w == group).unwrap();
                    let conductors: Vec<String> = (first..first + 9).map(|n| format!("{n:02}")).collect();
                    assert_eq!(
                        wires[start + 1..start + 10],
                        conductors,
                        "col {col}, descending {descending}"
                    );
                }
                // Group rows sort by their own values among the other rows (conductors aside).
                let tops: Vec<&str> = shown
                    .iter()
                    .filter(|(group, r)| group.is_some() || !is_cable_group(r))
                    .map(|(_, r)| r[col].as_str())
                    .collect();
                assert!(tops.is_sorted_by(|a, b| {
                    let o = compare_cells(a, b);
                    if descending { o.is_ge() } else { o.is_le() }
                }));
            }
        }
    }

    #[test]
    fn csv_parser_handles_bom_quotes_spaces_and_blank_lines() {
        let text = "\u{feff}a,b,c\nUTR9, X1 ,\"127,6\"\n\n\"say \"\"hi\"\"\",2,3\n";
        assert_eq!(
            parse_csv(text),
            vec![row(&["UTR9", "X1", "127,6"]), row(&["say \"hi\"", "2", "3"])]
        );
    }
}
