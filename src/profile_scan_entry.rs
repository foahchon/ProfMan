use chrono::{DateTime, Local};

pub struct ProfileScanEntry {
    pub relative_path: String,
    pub last_accessed: DateTime<Local>,
    pub size: u64,
}
