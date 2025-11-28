use std::{
    fs::read_dir,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};

use chrono::DateTime;
use windows::{
    Win32::System::{
        Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
        Variant::{VARIANT, VariantGetBooleanElem, VariantGetStringElem},
        Wmi::{
            IWbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_WBEM_COMPLETE, WBEM_INFINITE,
            WbemLocator,
        },
    },
    core::{BSTR, w},
};

use crate::{
    profile::Profile, profile_scan_entry::ProfileScanEntry, profile_scan_result::ProfileScanResult,
};

pub struct ProfileService {}

impl ProfileService {
    pub fn get_profiles() -> std::io::Result<Vec<Profile>> {
        let mut results: Vec<Profile> = vec![];

        unsafe {
            let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
            let server = locator.ConnectServer(
                &BSTR::from("root\\cimv2"),
                &BSTR::new(),
                &BSTR::new(),
                &BSTR::new(),
                0,
                &BSTR::new(),
                None,
            )?;

            let query = server.ExecQuery(
                &BSTR::from("WQL"), &BSTR::from("SELECT LocalPath, SID, LastUseTime, Loaded FROM Win32_UserProfile WHERE Special = FALSE"),
                WBEM_FLAG_FORWARD_ONLY,
                None
            )?;
            loop {
                let mut row = [None; 1];
                let mut returned = 0;
                query.Next(WBEM_INFINITE, &mut row, &mut returned).ok()?;

                if let Some(row) = &row[0] {
                    let mut path = VARIANT::default();
                    let mut sid = VARIANT::default();
                    let mut last_use_time = VARIANT::default();
                    let mut loaded = VARIANT::default();

                    row.Get(w!("LocalPath"), 0, &mut path, None, None)?;
                    row.Get(w!("SID"), 0, &mut sid, None, None)?;
                    row.Get(w!("LastUseTime"), 0, &mut last_use_time, None, None)?;
                    row.Get(w!("Loaded"), 0, &mut loaded, None, None)?;

                    let path = VariantGetStringElem(&path, 0)?.to_string();
                    let sid = VariantGetStringElem(&sid, 0)?.to_string();
                    let last_use_time = VariantGetStringElem(&last_use_time, 0)?.to_string();
                    let loaded = VariantGetBooleanElem(&loaded, 0)?.as_bool();

                    if let Ok(last_use_time) = last_use_time {
                        let last_use_time_result = DateTime::parse_from_str(
                            // WMI returns dates formatted with a three-digit offset ("+000"),
                            // which chrono cannot parse. Tack on an extra zero to make chrono's
                            // formatter happy.
                            &format!("{}0", last_use_time),
                            "%Y%m%d%H%M%S%.6f%z",
                        );

                        if let Ok(last_use_time_result) = last_use_time_result {
                            if let Ok(path) = path
                                && let Ok(sid) = sid
                            {
                                results.push(Profile {
                                    path,
                                    sid,
                                    last_use_time: last_use_time_result.into(),
                                    loaded,
                                });
                            }
                        }
                    }
                } else {
                    break;
                }
            }
        }

        Ok(results)
    }

    pub fn scan_profile_path(profile_path: &Path) -> Result<ProfileScanResult, String> {
        if !profile_path.exists() {
            return Err(match profile_path.to_str() {
                Some(str) => format!("{} does not exist", str),
                None => "Path does not exist".to_string(),
            });
        }

        let desktop_path_buf = PathBuf::from(profile_path).join("Desktop");
        let documents_path_buf = PathBuf::from(profile_path).join("Documents");
        let downloads_path_buf = PathBuf::from(profile_path).join("Downloads");
        let music_path_buf = PathBuf::from(profile_path).join("Music");
        let pictures_path_buf = PathBuf::from(profile_path).join("Pictures");
        let videos_path_buf = PathBuf::from(profile_path).join("Videos");

        Ok(ProfileScanResult {
            desktop: ProfileService::scan_directory(&desktop_path_buf),
            documents: ProfileService::scan_directory(&documents_path_buf),
            downloads: ProfileService::scan_directory(&downloads_path_buf),
            music: ProfileService::scan_directory(&music_path_buf),
            pictures: ProfileService::scan_directory(&pictures_path_buf),
            videos: ProfileService::scan_directory(&videos_path_buf),
        })
    }

    pub fn scan_profile(profile: &Profile) -> Result<ProfileScanResult, String> {
        ProfileService::scan_profile_path(Path::new(&profile.path))
    }

    pub fn scan_directory(path: &Path) -> Result<Vec<ProfileScanEntry>, String> {
        if !path.exists() {
            return Err("Path does not exist".to_string());
        }

        // Scans directories for recently accessed files.
        fn scan_directory_inner(path: &Path, base_path: &Path) -> Vec<ProfileScanEntry> {
            let mut results: Vec<ProfileScanEntry> = vec![];
            if let Ok(paths) = read_dir(path) {
                for current_path in paths.flatten() {
                    if let Ok(metadata) = current_path.metadata() {
                        if !metadata.is_dir() {
                            // If file is not hidden
                            if metadata.file_attributes() & 2 == 0 {
                                if let Some(relative_path) = current_path.path().to_str() {
                                    if let Some(base_path_result) = base_path.to_str() {
                                        if let Some(relative_path) =
                                            relative_path.strip_prefix(base_path_result)
                                        {
                                            if let Ok(last_accessed) = metadata.accessed() {
                                                results.push(ProfileScanEntry {
                                                    relative_path: relative_path.to_string(),
                                                    last_accessed: last_accessed.into(),
                                                    size: metadata.len(),
                                                });
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            results
                                .append(&mut scan_directory_inner(&current_path.path(), base_path));
                        }
                    }
                }
            }

            results.sort_by(|a, b| b.last_accessed.cmp(&a.last_accessed));
            results
        }

        Ok(scan_directory_inner(path, path))
    }

    pub fn delete_profile(profile: Profile) -> std::io::Result<()> {
        unsafe {
            let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
            let server = locator.ConnectServer(
                &BSTR::from("root\\cimv2"),
                &BSTR::new(),
                &BSTR::new(),
                &BSTR::new(),
                0,
                &BSTR::new(),
                None,
            )?;
            server.DeleteInstance(
                &BSTR::from(format!("Win32_UserProfile.SID='{}'", profile.sid)),
                WBEM_FLAG_RETURN_WBEM_COMPLETE,
                None,
                None,
            )?;
        }

        Ok(())
    }
}
