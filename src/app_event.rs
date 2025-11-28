use crossterm::event::KeyEvent;

use crate::{
    deletion_report::DeletionReport, profile_list_item::ProfileListItem, sort_mode::SortMode,
};

pub enum AppEvent {
    AppKeyEvent(KeyEvent),
    SortModeChanged(SortMode),
    StartedDeletingProfile(ProfileListItem),
    FinishedDeletingProfile(usize, ProfileListItem),
    FinishedDeleting(DeletionReport),
    ListScrollDown,
    ListScrollUp,
    DataScrollDown,
    DataScrollUp,
    HelpRequested,
    HelpCanceled,
    DeletionReportCanceled,
}
