use ratatui::widgets::{BorderSet, Borders, border};

pub fn get_border_set(advanced_unicode_borders: bool) -> BorderSet {
    if advanced_unicode_borders {
        BorderSet::Set(border::Set {
            top_left: "🭽",
            top_right: "🭾",
            bottom_left: "🭿",
            bottom_right: "🮀",
            horizontal: "─",
            vertical: "│",
        })
    } else {
        Borders::ALL.into()
    }
}
