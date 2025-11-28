use crate::profile_scan_entry::ProfileScanEntry;

pub struct ProfileScanResult {
    pub desktop: Result<Vec<ProfileScanEntry>, String>,
    pub documents: Result<Vec<ProfileScanEntry>, String>,
    pub downloads: Result<Vec<ProfileScanEntry>, String>,
    pub pictures: Result<Vec<ProfileScanEntry>, String>,
    pub music: Result<Vec<ProfileScanEntry>, String>,
    pub videos: Result<Vec<ProfileScanEntry>, String>,
}
