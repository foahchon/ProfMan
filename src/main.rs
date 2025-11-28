mod app;
mod app_event;
mod app_state;
mod deletion_report;
mod profile;
mod profile_list;
mod profile_list_item;
mod profile_scan_entry;
mod profile_scan_result;
mod profile_service;
mod sort_mode;
mod utils;

use windows::Win32::System::Com::{
    COINIT_MULTITHREADED, CoInitializeEx, CoInitializeSecurity, EOAC_NONE,
    RPC_C_AUTHN_LEVEL_DEFAULT, RPC_C_IMP_LEVEL_IMPERSONATE,
};

use crate::{
    app::App, app_event::AppEvent, profile::Profile, profile_list_item::ProfileListItem,
    profile_service::ProfileService, sort_mode::SortMode,
};

use std::{
    io,
    sync::mpsc::{self},
    thread,
};

use crossterm::event::Event;

fn main() -> io::Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        CoInitializeSecurity(
            None,
            -1,
            None,
            None,
            RPC_C_AUTHN_LEVEL_DEFAULT,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
            None,
        )?;
    }

    let terminal = ratatui::init();
    let (tx, rx) = mpsc::channel::<AppEvent>();
    let tx_clone = tx.clone();
    thread::spawn(move || {
        dispatch_key_events(tx_clone);
    });

    let _ = tx.send(AppEvent::SortModeChanged(SortMode::Alphabetic));
    let app_result = App::from_profiles(ProfileService::get_profiles()?).run(terminal, tx, rx);
    ratatui::restore();

    app_result
}

fn dispatch_key_events(tx: mpsc::Sender<AppEvent>) {
    loop {
        let _ = match crossterm::event::read() {
            Ok(Event::Key(key_event)) => tx.send(AppEvent::AppKeyEvent(key_event)),
            _ => Ok(()),
        };
    }
}
