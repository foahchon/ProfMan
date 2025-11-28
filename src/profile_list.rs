use crate::ProfileListItem;
use ratatui::widgets::ListState;

pub struct ProfileList {
    pub items: Vec<ProfileListItem>,
    pub state: ListState,
}

impl Default for ProfileList {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            state: ListState::default(),
        }
    }
}
