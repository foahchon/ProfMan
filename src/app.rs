use crate::{
    AppEvent, Profile, ProfileListItem, ProfileService, app_state::AppState,
    deletion_report::DeletionReport, profile_list::ProfileList,
    profile_scan_entry::ProfileScanEntry, sort_mode::SortMode, utils::get_human_readable_size,
};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal,
    prelude::{Buffer, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize, palette::tailwind::SLATE},
    text::{Line, Text},
    widgets::{
        Block, Borders, Clear, List, ListItem, ListState, Paragraph, Scrollbar,
        ScrollbarOrientation, ScrollbarState, StatefulWidget, Widget,
    },
};
use std::io;
use std::sync::mpsc;
use std::thread;

pub struct App {
    should_exit: bool,
    profile_list: ProfileList,
    state: AppState,
    sort_mode: SortMode,
    list_scroll_state: ScrollbarState,
    data_scroll_state: ScrollbarState,
    data_scroll_position: usize,
    list_len: usize,
    data_len: usize,
    list_area_height: u16,
    data_area_height: u16,
}

impl Default for App {
    fn default() -> Self {
        Self {
            should_exit: false,
            profile_list: ProfileList::default(),
            state: AppState::MainScreen,
            sort_mode: SortMode::Alphabetic,
            list_scroll_state: ScrollbarState::default(),
            data_scroll_state: ScrollbarState::default(),
            data_scroll_position: 0,
            list_len: 0,
            data_len: 0,
            list_area_height: 0,
            data_area_height: 0,
        }
    }
}

impl App {
    pub fn run(
        mut self,
        mut terminal: DefaultTerminal,
        tx: mpsc::Sender<AppEvent>,
        rx: mpsc::Receiver<AppEvent>,
    ) -> io::Result<()> {
        self.profile_list.state.select_first();

        while !self.should_exit {
            if let Ok(app_event) = rx.recv() {
                match app_event {
                    AppEvent::AppKeyEvent(event) => {
                        self.handle_key_event(event, tx.clone());
                    }
                    AppEvent::StartedDeletingProfile(profile_list_item) => {
                        self.state = AppState::Deleting(profile_list_item);
                    }
                    AppEvent::FinishedDeletingProfile(index, _profile_list_item) => {
                        self.profile_list.items.remove(index);
                    }
                    AppEvent::FinishedDeleting(deletion_report) => {
                        self.state = AppState::ShowingDeletionReport(deletion_report);
                    }
                    AppEvent::DataScrollDown => {
                        if self.data_scroll_position + usize::from(self.data_area_height)
                            < self.data_len - 1
                        {
                            self.data_scroll_position = self.data_scroll_position.saturating_add(1);
                            self.data_scroll_state =
                                self.data_scroll_state.position(self.data_scroll_position);
                        }
                    }
                    AppEvent::DataScrollUp => {
                        self.data_scroll_position = self.data_scroll_position.saturating_sub(1);
                        self.data_scroll_state =
                            self.data_scroll_state.position(self.data_scroll_position);
                    }
                    AppEvent::HelpRequested => self.state = AppState::ShowingHelp,
                    AppEvent::HelpCanceled => self.state = AppState::MainScreen,
                    AppEvent::SortModeChanged(new_sort_mode) => {
                        if new_sort_mode == SortMode::Alphabetic {
                            self.profile_list.items.sort_by(|a, b| {
                                a.profile
                                    .path
                                    .to_lowercase()
                                    .cmp(&b.profile.path.to_lowercase())
                            });
                        } else {
                            self.profile_list.items.sort_by(|a, b| {
                                b.profile.last_use_time.cmp(&a.profile.last_use_time)
                            });
                        }

                        self.sort_mode = new_sort_mode;
                    }
                    AppEvent::ListScrollUp => {
                        if self.state == AppState::MainScreen {
                            self.profile_list.state.select_previous();
                            if let Some(selected_index) = self.profile_list.state.selected() {
                                self.list_scroll_state =
                                    self.list_scroll_state.position(selected_index);
                            }
                        }
                    }
                    AppEvent::ListScrollDown => {
                        if self.state == AppState::MainScreen {
                            self.profile_list.state.select_next();
                            if let Some(selected_index) = self.profile_list.state.selected() {
                                self.list_scroll_state =
                                    self.list_scroll_state.position(selected_index);
                            }
                        }
                    }
                    AppEvent::DeletionReportCanceled => self.state = AppState::MainScreen,
                }
                terminal.draw(|frame| frame.render_widget(&mut self, frame.area()))?;
            }
        }

        Ok(())
    }

    pub fn from_profiles(profiles: Vec<Profile>) -> Self {
        let profile_list_items = profiles
            .into_iter()
            .map(|p| ProfileListItem {
                profile: p,
                marked_for_deletion: false,
            })
            .collect();

        App {
            profile_list: ProfileList {
                items: profile_list_items,
                state: ListState::default(),
            },
            should_exit: false,
            state: AppState::MainScreen,
            sort_mode: SortMode::Alphabetic,
            list_scroll_state: ScrollbarState::default(),
            data_scroll_state: ScrollbarState::default(),
            data_scroll_position: 0,
            list_len: 0,
            data_len: 0,
            list_area_height: 0,
            data_area_height: 0,
        }
    }
}

impl Widget for &mut App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let main_block = Block::new()
            .borders(Borders::ALL)
            .title_top("ProfMan")
            .title_bottom(Line::from("F1 = Help").right_aligned());
        main_block.clone().render(area, buf);

        let [list_area, data_area] =
            Layout::horizontal([Constraint::Percentage(30), Constraint::Fill(1)])
                .areas(main_block.inner(area));

        self.render_list_area(list_area, buf);
        self.render_data_area(data_area, buf);

        if let AppState::Deleting(profile_list_item) = &self.state {
            self.draw_popup(
                "Deleting...".to_string(),
                vec![Line::from(format!(
                    "Deleting {}",
                    profile_list_item.profile.path
                ))],
                60,
                "".to_string(),
                area,
                buf,
            );
        }

        if self.state == AppState::ShowingHelp {
            self.show_help(area, buf);
        } else if let AppState::ShowingDeletionReport(deletion_report) = &self.state {
            self.show_deletion_report(deletion_report.clone(), area, buf);
        }
    }
}

impl App {
    fn render_list_area(&mut self, area: Rect, buf: &mut Buffer) {
        let list_block = Block::new()
            .borders(Borders::ALL)
            .title("Available profiles")
            .title_bottom(Line::from(if self.sort_mode == SortMode::Alphabetic {
                "Sorted alphabetically"
            } else {
                "Sorted by most recent use"
            }));

        let list_items: Vec<ListItem> = self
            .profile_list
            .items
            .iter()
            .map(|p| ListItem::from(p))
            .collect();
        self.list_len = list_items.len();

        let list = List::new(list_items.clone())
            .block(list_block.clone())
            .highlight_style(Style::new().bg(SLATE.c800).add_modifier(Modifier::BOLD));

        self.list_area_height = list_block.inner(area).height;
        self.list_scroll_state = self.list_scroll_state.content_length(
            if self.list_len > usize::from(self.list_area_height) {
                self.list_len
            } else {
                0
            },
        );

        StatefulWidget::render(list, area, buf, &mut self.profile_list.state);
        Scrollbar::new(ScrollbarOrientation::VerticalRight).render(
            list_block.inner(area),
            buf,
            &mut self.list_scroll_state,
        );
    }

    fn render_data_area(&mut self, area: Rect, buf: &mut Buffer) {
        let mut text_to_display = vec![];
        let data_block = Block::new()
            .borders(Borders::ALL)
            .title("Recently accessed files");

        if let Some(selected_index) = self.profile_list.state.selected() {
            if let Ok(result) =
                ProfileService::scan_profile(&self.profile_list.items[selected_index].profile)
            {
                Self::add_lines_for_entry("Desktop:", &mut text_to_display, &result.desktop);
                Self::add_lines_for_entry("Documents:", &mut text_to_display, &result.documents);
                Self::add_lines_for_entry("Downloads:", &mut text_to_display, &result.downloads);
                Self::add_lines_for_entry("Music:", &mut text_to_display, &result.music);
                Self::add_lines_for_entry("Pictures:", &mut text_to_display, &result.pictures);
                Self::add_lines_for_entry("Videos:", &mut text_to_display, &result.videos);
            }

            if text_to_display.is_empty() {
                text_to_display.push(Line::from("(No files found)").italic());
                self.data_len = 1;
            }
        } else {
            text_to_display.push(Line::from("No profile selected."));
        }

        self.data_len = text_to_display.len();
        self.data_area_height = data_block.inner(area).height;
        self.data_scroll_state = self
            .data_scroll_state
            .content_length(self.data_len.saturating_sub(self.data_area_height.into()))
            .viewport_content_length(self.data_len);

        Paragraph::new(Text::from(text_to_display))
            .block(data_block.clone())
            .scroll((self.data_scroll_position as u16, 0))
            .render(area, buf);
        Scrollbar::new(ScrollbarOrientation::VerticalRight).render(
            data_block.inner(area),
            buf,
            &mut self.data_scroll_state,
        );
    }

    fn add_lines_for_entry<'a>(
        label: &'a str,
        lines: &mut Vec<Line<'a>>,
        entry_results: &Result<Vec<ProfileScanEntry>, String>,
    ) {
        if let Ok(entries) = entry_results {
            if entries.len() > 0 {
                lines.push(Line::from(label).bold().white());

                for entry in entries.iter().take(5) {
                    lines.push(Line::from(format!(" {}", entry.relative_path)));
                    lines.push(Line::from(format!(
                        "    Size: {}",
                        get_human_readable_size(entry.size)
                    )));
                    lines.push(Line::from(format!(
                        "    Last accessed: {}",
                        entry.last_accessed.format("%m/%d/%Y %I:%M%p")
                    )));
                }

                if entries.len() > 5 {
                    lines.push(Line::from(
                        format!(" (...{} more...)", entries.len() - 5).italic(),
                    ));
                }

                lines.push(Line::from(""));
            }
        }
    }

    fn draw_popup(
        &mut self,
        title: String,
        message_lines: Vec<Line<'_>>,
        length: u16,
        exit_text: String,
        area: Rect,
        buf: &mut Buffer,
    ) {
        let vertical_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length((message_lines.len() + 2) as u16),
                Constraint::Fill(1),
            ])
            .split(area);

        let popup_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(length),
                Constraint::Fill(1),
            ])
            .split(vertical_layout[1])[1];

        Clear.render(popup_layout, buf);

        let popup_block = Block::bordered()
            .title(title)
            .style(Style::default().bg(Color::LightYellow).fg(Color::Black))
            .title_bottom(Line::from(exit_text).right_aligned());

        let popup_text_area = popup_block.inner(popup_layout);

        popup_block.render(popup_layout, buf);
        Paragraph::new(Text::from(message_lines)).render(popup_text_area, buf);
    }

    fn delete_marked_profiles(&self, tx: mpsc::Sender<AppEvent>) {
        let mut cloned_items = self
            .profile_list
            .items
            .clone()
            .into_iter()
            .enumerate()
            .filter(|(_, li)| li.marked_for_deletion)
            .collect::<Vec<(_, _)>>();

        // Items must be deleted backwards to prevent list index dislocation.
        cloned_items.sort_by(|a, b| b.0.cmp(&a.0));

        thread::spawn(move || {
            let mut profiles_deleted: usize = 0;
            let mut profiles_errored: usize = 0;

            for (index, item) in cloned_items.iter() {
                let _ = tx.send(AppEvent::StartedDeletingProfile(item.clone()));
                if ProfileService::delete_profile(item.profile.clone()).is_ok() {
                    profiles_deleted += 1;
                } else {
                    profiles_errored += 1;
                }
                let _ = tx.send(AppEvent::FinishedDeletingProfile(*index, item.clone()));
            }
            let _ = tx.send(AppEvent::FinishedDeleting(DeletionReport {
                profiles_deleted,
                profiles_errored,
            }));
        });
    }

    fn show_help(&mut self, area: Rect, buf: &mut Buffer) {
        self.draw_popup(
            "Help".to_string(),
            vec![
                Line::from(""),
                Line::from("(Q) = Quit the program"),
                Line::from("(S) = Sort profiles alphabetically or by last use time"),
                Line::from("(Up, Down) = Select next/previous profile"),
                Line::from("(J, K) = Scroll data area up and down, respectively"),
                Line::from("(D) = Mark selected profile for deletion"),
                Line::from("(F5) = Begin deleting marked profiles"),
                Line::from(""),
                Line::from("Profiles marked with [!] are loaded and cannot be marked"),
                Line::from("for deletion."),
                Line::from(""),
            ],
            60,
            "Press Esc to exit".to_string(),
            area,
            buf,
        );
    }

    fn show_deletion_report(
        &mut self,
        deletion_report: DeletionReport,
        area: Rect,
        buf: &mut Buffer,
    ) {
        self.draw_popup(
            "Deletion Report".to_string(),
            vec![
                Line::from(""),
                Line::from(format!(
                    "Total profiles deleted: {}",
                    deletion_report.profiles_deleted
                )),
                Line::from(format!(
                    "Total profiles errored: {}",
                    deletion_report.profiles_errored
                )),
                Line::from(""),
            ],
            60,
            "Press Esc to exit".to_string(),
            area,
            buf,
        );
    }

    fn handle_key_event(&mut self, key_event: KeyEvent, tx: mpsc::Sender<AppEvent>) {
        if key_event.kind != KeyEventKind::Press {
            return;
        }

        match key_event.code {
            KeyCode::Char('q') => {
                if self.state == AppState::MainScreen {
                    self.should_exit = true;
                }
            }
            KeyCode::Char('d') | KeyCode::Char('D') => {
                if let Some(selected_index) = self.profile_list.state.selected() {
                    if !self.profile_list.items[selected_index].profile.loaded {
                        self.profile_list.items[selected_index].marked_for_deletion =
                            !self.profile_list.items[selected_index].marked_for_deletion;
                    }
                }
            }
            KeyCode::Up => {
                let _ = tx.send(AppEvent::ListScrollUp);
            }
            KeyCode::Down => {
                let _ = tx.send(AppEvent::ListScrollDown);
            }
            KeyCode::F(1) => {
                let _ = tx.send(AppEvent::HelpRequested);
            }
            KeyCode::F(5) => {
                if self.state == AppState::MainScreen {
                    self.delete_marked_profiles(tx.clone());
                } else {
                    self.state = AppState::MainScreen;
                }
            }
            KeyCode::Char('s') | KeyCode::Char('S') => {
                if self.state == AppState::MainScreen {
                    let _ = tx.send(AppEvent::SortModeChanged(
                        if self.sort_mode == SortMode::Alphabetic {
                            SortMode::LastUseTime
                        } else {
                            SortMode::Alphabetic
                        },
                    ));
                }
            }
            KeyCode::Char('j') | KeyCode::Char('J') => {
                let _ = tx.send(AppEvent::DataScrollDown);
            }
            KeyCode::Char('k') | KeyCode::Char('K') => {
                let _ = tx.send(AppEvent::DataScrollUp);
            }
            KeyCode::Esc => {
                if self.state == AppState::ShowingHelp {
                    let _ = tx.send(AppEvent::HelpCanceled);
                } else if let AppState::ShowingDeletionReport(_) = self.state {
                    let _ = tx.send(AppEvent::DeletionReportCanceled);
                }
            }
            _ => (),
        }
    }
}
