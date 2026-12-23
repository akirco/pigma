use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    widgets::{Scrollbar, ScrollbarOrientation, ScrollbarState},
};

/// Keep the selected row inside a symmetric margin without moving the viewport
/// while it remains in the middle. At list boundaries the margin is relaxed.
pub(super) fn calc_scroll_offset(
    selected: usize,
    visible_height: usize,
    total: usize,
    current_offset: usize,
) -> usize {
    if total <= visible_height || visible_height == 0 {
        return 0;
    }

    let selected = selected.min(total - 1);
    let margin = 3.min((visible_height - 1) / 2);
    let max_scroll = total - visible_height;
    let first_allowed = selected
        .saturating_sub(visible_height - 1 - margin)
        .min(max_scroll);
    let last_allowed = selected.saturating_sub(margin).min(max_scroll);
    current_offset.clamp(first_allowed, last_allowed)
}

pub(super) fn render_scrollbar(
    f: &mut Frame,
    total: usize,
    selected: usize,
    area: Rect,
    fg: Color,
) {
    let mut state = ScrollbarState::new(total).position(selected);
    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(None)
        .end_symbol(None)
        .thumb_symbol(crate::icons::SCROLLBAR_THUMB)
        .thumb_style(Style::default().fg(fg))
        .track_symbol(None);
    f.render_stateful_widget(scrollbar, area, &mut state);
}

#[cfg(test)]
mod tests {
    use super::calc_scroll_offset;

    #[test]
    fn scrolling_preserves_context_symmetrically() {
        let mut offset = 0;
        for selected in 0..=7 {
            offset = calc_scroll_offset(selected, 10, 30, offset);
        }
        assert_eq!(offset, 1, "show three rows below the selection");

        offset = calc_scroll_offset(6, 10, 30, offset);
        assert_eq!(offset, 1, "reversing direction keeps the viewport stable");
        offset = calc_scroll_offset(3, 10, 30, offset);
        assert_eq!(offset, 0, "scroll up to show three preceding rows");
    }

    #[test]
    fn scrolling_respects_list_edges_and_small_viewports() {
        assert_eq!(calc_scroll_offset(0, 10, 30, 20), 0);
        assert_eq!(calc_scroll_offset(29, 10, 30, 0), 20);
        assert_eq!(calc_scroll_offset(2, 10, 3, 2), 0);
        assert_eq!(calc_scroll_offset(0, 0, 30, 5), 0);
        assert_eq!(calc_scroll_offset(8, 1, 30, 0), 8);
        assert_eq!(calc_scroll_offset(8, 2, 30, 0), 7);
        assert_eq!(calc_scroll_offset(29, 20, 30, 20), 10);
        assert_eq!(calc_scroll_offset(29, 10, 8, 20), 0);
    }
}
