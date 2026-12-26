//! Layout rules the other NMR5 apps copy: table column widths and the spacing of chart axis labels.

use crate::data::{self, Align};

/// Width and alignment of a table column.
pub type Col = (f32, Align);

/// Characters a bold text of `n` characters takes in regular ones: about 10% more (headers of the tables).
pub fn bold_chars(n: usize) -> usize {
    n * 11 / 10 + 1
}

/// Column widths that fit the longest text (no cut field, e.g. IP), and the alignment of each column's cells:
/// 8 px per character of 14 px text plus 28 px of padding; a bold header counts as `bold_chars`.
pub fn column_widths<'a>(headers: &[&str], rows: impl Iterator<Item = &'a Vec<String>>) -> Vec<Col> {
    let mut chars: Vec<usize> = headers.iter().map(|h| bold_chars(h.chars().count())).collect();
    let mut kinds = vec![data::CellKind::Empty; headers.len()];
    for row in rows {
        for ((c, k), cell) in chars.iter_mut().zip(kinds.iter_mut()).zip(row) {
            *c = (*c).max(cell.chars().count());
            *k = (*k).max(data::cell_kind(cell));
        }
    }
    chars
        .into_iter()
        .zip(kinds)
        .map(|(c, k)| (c as f32 * 8. + 28., k.align()))
        .collect()
}

/// Widths of the columns of a table `total` px wide. Owner 19/11: columns are spaced by their centers, so they are
/// equal; a column whose text needs more than its share keeps what it needs and the others split the rest equally.
/// In a window too narrow for every text, each column gives back in proportion.
pub fn fit_widths(need: &[f32], total: f32) -> Vec<f32> {
    let sum: f32 = need.iter().sum();
    if sum >= total {
        return need.iter().map(|n| n * total / sum).collect();
    }
    let mut share = total / need.len() as f32;
    // Each pass fixes the columns wider than the share; n passes reach the end.
    for _ in 0..need.len() {
        let (wide, rest) = need
            .iter()
            .fold((0., 0), |(w, r), &n| if n > share { (w + n, r) } else { (w, r + 1) });
        share = (total - wide) / rest as f32;
    }
    need.iter().map(|&n| n.max(share)).collect()
}

/// Which labels at positions `pos` (pixels along one axis) stay: none closer than `gap` to another. The last one
/// always stays, the first too unless it is the only one near the last; intermediate ones go first.
pub fn spaced(pos: &[f32], gap: f32) -> Vec<bool> {
    let mut order: Vec<usize> = (0..pos.len()).collect();
    order.sort_by(|&a, &b| pos[a].total_cmp(&pos[b]));
    let mut keep = vec![false; pos.len()];
    let Some(&last) = order.last() else {
        return keep;
    };
    let mut prev: Option<f32> = None;
    for &i in &order {
        let clear = prev.is_none_or(|p| pos[i] - p >= gap) && (i == last || pos[last] - pos[i] >= gap);
        if clear || i == last {
            keep[i] = true;
            prev = Some(pos[i]);
        }
    }
    keep
}

/// Bottom of the screen kept for the taskbar, and the title and borders a window adds around its content (half on each
/// side, as GPUI places it), in logical px.
const TASKBAR: f32 = 48.;
const FRAME: f32 = 40.;

/// [x, y, width, height] of the content of a new window asked with `w` x `h` on `screen` (same order): centered, and no
/// larger than what the taskbar and the frame leave (1920x1080 at 150% is 1280x720).
// shortcut: GPUI 0.2.2 gives the whole screen, not its work area; a taller panel or one on another side needs the system call.
pub fn window_rect(screen: [f32; 4], w: f32, h: f32) -> [f32; 4] {
    let [left, top, width, height] = screen;
    let usable = height - TASKBAR;
    let (w, h) = (w.min(width - FRAME), h.min(usable - FRAME));
    let y = ((height - h) / 2.).min(usable - FRAME / 2. - h);
    [left + (width - w) / 2., top + y, w, h]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_window_never_opens_larger_than_the_screen() {
        // 1920x1080 at 100%: size asked for, in the middle.
        assert_eq!(
            window_rect([0., 0., 1920., 1080.], 1060., 760.),
            [430., 160., 1060., 760.]
        );
        // At 150% the content, its 40 px frame and the 48 px taskbar fill the 720 px.
        assert_eq!(
            window_rect([0., 0., 1280., 720.], 1060., 760.),
            [110., 20., 1060., 632.]
        );
        // At 125% it fits, a little above the middle to clear the taskbar.
        assert_eq!(
            window_rect([0., 0., 1536., 864.], 1060., 760.),
            [238., 36., 1060., 760.]
        );
        // A narrow screen that does not start at 0.
        assert_eq!(
            window_rect([100., 50., 1024., 768.], 1060., 760.),
            [120., 70., 984., 680.]
        );
    }

    // The rule the ports copy (PORTE_POC: "caracteres x 8 + 28, cabecalho x 1,1 + 1"), with the widths of the channel
    // table on screen: in the native capture of 2.0.0 (1060 px window) a selected cell of UTR is 100 px wide and one
    // of Canal alternativo 180 px; both keep what they need (fit_widths gives the narrow columns 90 px).
    #[test]
    fn column_width_rule_of_every_port() {
        let rows = [vec!["UTR506-1*".to_string(), "201".to_string()]];
        assert_eq!(
            column_widths(&["UTR", "Canal alternativo"], rows.iter()),
            [(100., Align::Left), (180., Align::Center)]
        );
        // The 8 columns in the 1026 px inside the table: UTR starts at x 17 and Canal alternativo at 297 on screen.
        assert_eq!(
            fit_widths(&[100., 76., 76., 180., 180., 148., 148., 68.], 1026.),
            [100., 90., 90., 180., 180., 148., 148., 90.]
        );
    }

    #[test]
    fn columns_are_equal_unless_a_text_needs_more() {
        assert_eq!(fit_widths(&[50., 80., 60.], 600.), [200., 200., 200.]);
        // The 356 px equation keeps its width; the others share the rest equally.
        assert_eq!(
            fit_widths(&[150., 60., 110., 90., 356.], 1000.),
            [161., 161., 161., 161., 356.]
        );
        // 170 > 161: a second pass fixes it too.
        assert_eq!(
            fit_widths(&[170., 60., 110., 90., 356.], 1000.),
            [170., 158., 158., 158., 356.]
        );
        // Two columns wider than the first share (250): the rest split what they leave.
        assert_eq!(fit_widths(&[300., 400., 50., 50.], 1000.), [300., 400., 150., 150.]);
        // Too narrow for every text: in proportion.
        assert_eq!(fit_widths(&[100., 300.], 200.), [50., 150.]);
    }

    #[test]
    fn axis_labels_never_overlap_and_keep_the_ends() {
        assert_eq!(spaced(&[0., 10., 30., 100.], 16.), [true, false, true, true]);
        // Unsorted input, last two too close: the intermediate one goes, the end stays.
        assert_eq!(spaced(&[100., 0., 90., 50.], 16.), [true, true, false, true]);
        assert_eq!(spaced(&[5.], 16.), [true]);
        assert!(spaced(&[], 16.).is_empty());
    }
}
