use crate::{deletion_report::DeletionReport, profile_list_item::ProfileListItem};

#[derive(PartialEq)]
pub enum AppState {
    MainScreen,
    Deleting(ProfileListItem),
    ShowingHelp,
    ShowingDeletionReport(DeletionReport),
}
