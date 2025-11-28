use crate::Profile;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::ListItem;

#[derive(Clone, PartialEq)]
pub struct ProfileListItem {
    pub profile: Profile,
    pub marked_for_deletion: bool,
}
impl From<&ProfileListItem> for ListItem<'_> {
    fn from(value: &ProfileListItem) -> Self {
        let line_style = Style::new();
        ListItem::new(Line::styled(
            format!(
                "{}{}{}",
                value.profile.path.to_string(),
                if value.profile.loaded { " [!]" } else { "" },
                if value.marked_for_deletion {
                    " (D)"
                } else {
                    ""
                }
            ),
            line_style,
        ))
    }
}
