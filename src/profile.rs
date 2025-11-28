use chrono::{DateTime, Local};

#[derive(Clone, PartialEq)]
pub struct Profile {
    pub path: String,
    pub sid: String,
    pub last_use_time: DateTime<Local>,
    pub loaded: bool,
}
