use crate::api::{Movie, Torrent, YtsClient};
use crate::config::CineCliConfig;
use crate::magnets::{build_magnet, download_torrent, open_magnet};

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Row, Table, Wrap};
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum Screen {
    Search,
    MovieList,
    TorrentList,
}

pub struct App {
    pub screen: Screen,
    pub search_query: String,

    pub movies: Vec<Movie>,
    pub selected_movie: usize,

    pub torrents: Vec<Torrent>,
    pub selected_torrent: usize,

    pub status: String,
    pub current_movie_title: String,
    pub current_movie_summary: String,

    yts: YtsClient,
}

impl App {
    pub fn new(cfg: CineCliConfig) -> Self {
        let _api_key = cfg.api_key.as_deref(); // YTS doesn't require an API key
        let timeout_secs = cfg.timeout.unwrap_or(10);
        Self {
            screen: Screen::Search,
            search_query: String::new(),
            movies: Vec::new(),
            selected_movie: 0,
            torrents: Vec::new(),
            selected_torrent: 0,
            status: "Type to search • Enter to search • Esc to quit".to_string(),
            current_movie_title: String::new(),
            current_movie_summary: String::new(),
            yts: YtsClient::new_with_timeout(Duration::from_secs(timeout_secs)),
        }
    }

    pub async fn handle_key(&mut self, key: KeyEvent) -> color_eyre::Result<bool> {
        // global quit
        if key.code == KeyCode::Char('q') {
            return Ok(true);
        }

        match self.screen {
            Screen::Search => self.handle_key_search(key).await,
            Screen::MovieList => self.handle_key_movie_list(key).await,
            Screen::TorrentList => self.handle_key_torrent_list(key).await,
        }
    }

    pub fn draw(&self, f: &mut Frame) {
        let area = f.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Min(0),
                Constraint::Length(1),
            ])
            .split(area);

        let header = Paragraph::new(Line::from(vec![
            Span::styled("cinecli-rs", Style::default().fg(Color::Cyan)),
            Span::raw("  "),
            Span::raw(match self.screen {
                Screen::Search => "Search",
                Screen::MovieList => "Movies",
                Screen::TorrentList => "Torrents",
            }),
        ]));
        f.render_widget(header, chunks[0]);

        match self.screen {
            Screen::Search => self.draw_search(f, chunks[1]),
            Screen::MovieList => self.draw_movies(f, chunks[1]),
            Screen::TorrentList => self.draw_torrents(f, chunks[1]),
        }

        let footer = Paragraph::new(self.status.clone()).wrap(Wrap { trim: true });
        f.render_widget(footer, chunks[2]);
    }

    async fn handle_key_search(&mut self, key: KeyEvent) -> color_eyre::Result<bool> {
        match key.code {
            KeyCode::Char(c) => self.search_query.push(c),
            KeyCode::Backspace => {
                self.search_query.pop();
            }
            KeyCode::Enter => {
                self.status = "Searching…".to_string();
                let movies = self.yts.search_movies(&self.search_query, 20).await?;
                self.movies = movies;
                self.selected_movie = 0;
                self.screen = Screen::MovieList;
                self.status = "↑/↓ select • Enter details • Esc back • q quit".to_string();
            }
            KeyCode::Esc => return Ok(true),
            _ => {}
        }
        Ok(false)
    }

    async fn handle_key_movie_list(&mut self, key: KeyEvent) -> color_eyre::Result<bool> {
        match key.code {
            KeyCode::Down => {
                if !self.movies.is_empty() {
                    self.selected_movie = (self.selected_movie + 1).min(self.movies.len() - 1);
                }
            }
            KeyCode::Up => {
                self.selected_movie = self.selected_movie.saturating_sub(1);
            }
            KeyCode::Enter => {
                if self.movies.is_empty() {
                    return Ok(false);
                }
                let movie_id = self.movies[self.selected_movie].id;
                self.status = "Loading details…".to_string();
                let movie = self.yts.get_movie_details(movie_id).await?;
                self.current_movie_title = movie.title.clone();
                self.current_movie_summary = movie.summary.clone().unwrap_or_default();
                self.torrents = movie.torrents;
                self.selected_torrent = 0;
                self.screen = Screen::TorrentList;
                self.status = "↑/↓ select • m magnet • t torrent • Esc back • q quit".to_string();
            }
            KeyCode::Esc => {
                self.screen = Screen::Search;
                self.status = "Type to search • Enter to search • Esc to quit".to_string();
            }
            _ => {}
        }
        Ok(false)
    }

    async fn handle_key_torrent_list(&mut self, key: KeyEvent) -> color_eyre::Result<bool> {
        match key.code {
            KeyCode::Down => {
                if !self.torrents.is_empty() {
                    self.selected_torrent =
                        (self.selected_torrent + 1).min(self.torrents.len() - 1);
                }
            }
            KeyCode::Up => {
                self.selected_torrent = self.selected_torrent.saturating_sub(1);
            }
            KeyCode::Char('m') => {
                if self.torrents.is_empty() {
                    return Ok(false);
                }
                let t = &self.torrents[self.selected_torrent];
                let name = if self.current_movie_title.is_empty() {
                    format!("torrent {}", t.quality)
                } else {
                    format!("{} {}", self.current_movie_title, t.quality)
                };
                let magnet = build_magnet(&t.hash, &name);
                open_magnet(&magnet)?;
            }
            KeyCode::Char('t') => {
                if self.torrents.is_empty() {
                    return Ok(false);
                }
                let t = &self.torrents[self.selected_torrent];
                download_torrent(&t.url)?;
            }
            KeyCode::Esc => {
                self.screen = Screen::MovieList;
                self.status = "↑/↓ select • Enter details • Esc back • q quit".to_string();
            }
            _ => {}
        }
        Ok(false)
    }

    fn draw_search(&self, f: &mut Frame, area: Rect) {
        let block = Block::default().title("Search (YTS)").borders(Borders::ALL);
        let inner = block.inner(area);
        f.render_widget(block, area);

        let input = Paragraph::new(self.search_query.as_str());
        f.render_widget(input, inner);

        let cursor_x = inner.x.saturating_add(self.search_query.len() as u16);
        let cursor_y = inner.y;
        f.set_cursor_position((cursor_x, cursor_y));
    }

    fn draw_movies(&self, f: &mut Frame, area: Rect) {
        let widths = [
            Constraint::Length(6),
            Constraint::Percentage(60),
            Constraint::Length(8),
            Constraint::Length(8),
        ];

        let rows = self.movies.iter().enumerate().map(|(i, m)| {
            let year = m
                .year
                .map(|y| y.to_string())
                .unwrap_or_else(|| "—".to_string());
            let rating = m
                .rating
                .map(|r| format!("{r:.1}"))
                .unwrap_or_else(|| "—".to_string());

            Row::new(vec![m.id.to_string(), m.title.clone(), year, rating]).style(
                if i == self.selected_movie {
                    Style::default().bg(Color::Blue).fg(Color::Black)
                } else {
                    Style::default()
                },
            )
        });

        let header = Row::new(vec!["ID", "Title", "Year", "Rating"])
            .style(Style::default().fg(Color::Yellow));

        let table = Table::new(rows, widths)
            .header(header)
            .block(
                Block::default()
                    .title("🎬 Search Results")
                    .borders(Borders::ALL),
            )
            .column_spacing(1);

        f.render_widget(table, area);
    }

    fn draw_torrents(&self, f: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(area);

        let widths = [
            Constraint::Length(8),
            Constraint::Length(8),
            Constraint::Min(10),
        ];

        let title = if self.current_movie_title.is_empty() {
            "🧲 Torrents".to_string()
        } else {
            format!("🧲 Torrents — {}", self.current_movie_title)
        };

        let rows = self.torrents.iter().enumerate().map(|(i, t)| {
            Row::new(vec![t.quality.clone(), t.seeds.to_string(), t.url.clone()]).style(
                if i == self.selected_torrent {
                    Style::default().bg(Color::Blue).fg(Color::Black)
                } else {
                    Style::default()
                },
            )
        });

        let header =
            Row::new(vec!["Quality", "Seeds", "URL"]).style(Style::default().fg(Color::Yellow));

        let table = Table::new(rows, widths)
            .header(header)
            .block(Block::default().title(title).borders(Borders::ALL))
            .column_spacing(1);

        f.render_widget(table, chunks[0]);

        let summary_title = if self.current_movie_title.is_empty() {
            "Summary".to_string()
        } else {
            format!("Summary — {}", self.current_movie_title)
        };
        let summary = if self.current_movie_summary.is_empty() {
            "No summary available.".to_string()
        } else {
            self.current_movie_summary.clone()
        };
        let summary_widget = Paragraph::new(summary)
            .wrap(Wrap { trim: true })
            .block(Block::default().title(summary_title).borders(Borders::ALL));
        f.render_widget(summary_widget, chunks[1]);
    }
}
