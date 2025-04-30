use std::{
    //io::stdout,
    time::{Duration, Instant},
};

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
//use itertools::Itertools;
use ratatui::{
    DefaultTerminal,
    Frame, //
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Paragraph},
};

use tui_input::Input;
use tui_input::backend::crossterm::EventHandler;

/// The main application which holds the state and logic of the application.
#[derive(Debug, Default)]
struct App<'a> {
    /// Is the application running?
    running: bool,
    /// Buffer holding the current command
    command_buffer: Input,
    /// Current processed command
    current_command: String,
    /// History of previous commands held in a single string to speed up rendering
    command_cache: Vec<Line<'a>>,
    /// History of previous commands held in a vector for future logging
    command_history: Vec<String>,
    /// The content of the output window as a single string
    messages_cache: Vec<Line<'a>>,
    /// History of previous messages held in a vector for future logging
    messages_history: Vec<String>,
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let result = App::default().run(&mut terminal);
    ratatui::restore();
    result
}

impl<'a> App<'a> {
    /// Application's main loop.
    pub fn run(mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        self.running = true;

        let tick_rate = Duration::from_millis(50);
        let mut last_tick = Instant::now();
        while self.running {
            terminal.draw(|frame| self.render(frame))?;

            let timeout = tick_rate.saturating_sub(last_tick.elapsed());
            if event::poll(timeout)? {
                let event = event::read()?;
                if let Event::Key(key) = event {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
                    match key.code {
                        KeyCode::Esc => self.quit(),
                        KeyCode::Enter => self.process_command(),
                        _ => {
                            self.command_buffer.handle_event(&event);
                        }
                    }
                }
            }

            if last_tick.elapsed() >= tick_rate {
                self.on_tick();
                last_tick = Instant::now();
            }
        }
        Ok(())
    }

    /// Renders the user interface.
    ///
    fn render(&mut self, frame: &mut Frame) {
        let title = Text::from(" Diceps Control Panel ").green();

        let app_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(title.height() as u16),
                Constraint::Min(3),
            ])
            .split(frame.area());

        let content_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(app_layout[1]);

        let control_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Percentage(100)])
            .split(content_layout[0]);

        // Render the app header
        frame.render_widget(
            Paragraph::new(title).alignment(Alignment::Center),
            app_layout[0],
        );

        self.render_control(frame, control_layout[0]);
        self.render_history(frame, control_layout[1]);
        self.render_response(frame, content_layout[1]);
    }

    fn render_control(&self, frame: &mut Frame, area: Rect) {
        let comm_instructions = Line::from(vec![
            " Help: ".into(),
            "'help'".blue().bold(),
            ", ".into(),
            "'?'".blue().bold(),
            " Quit: ".into(),
            "<Esc>".blue().bold(),
        ]);
        // let text = "Enter instructions for Diceps\n\
        //     For help type 'help' or '?'\n";

        let width = area.width.max(3) - 3; // borders and cursor
        let scroll = self.command_buffer.visual_scroll(width as usize);
        let style = Style::default().fg(Color::White);

        let input = Paragraph::new(self.command_buffer.value())
            .style(style)
            .scroll((0, scroll as u16))
            .block(
                Block::bordered()
                    .light_blue()
                    .title(" Enter instruction ".blue())
                    .title_bottom(comm_instructions),
            );
        frame.render_widget(input, area);
        // ratatui hides the cursor, so it should be explicitly shown
        // in the input widget
        let x = self.command_buffer.visual_cursor().max(scroll) - scroll + 1;
        frame.set_cursor_position((area.x + x as u16, area.y + 1));
    }

    fn render_history(&self, frame: &mut Frame, area: Rect) {
        // TODO: Implement scrolling functionality
        // let width = area.width.max(3) - 3;
        // let scroll = self.command_buffer.visual_scroll(width as usize);
        let style = Style::default().fg(Color::White);

        let input = Paragraph::new(self.command_cache.clone())
            .style(style)
            //.scroll((0, scroll as u16))
            .block(
                Block::bordered()
                    .light_blue()
                    .title(" Control History ".blue()),
            );
        frame.render_widget(input, area);
    }

    fn render_response(&self, frame: &mut Frame, area: Rect) {
        // TODO: Implement scrolling functionality
        // let width = area.width.max(3) - 3;
        // let scroll = self.command_buffer.visual_scroll(width as usize);
        let style = Style::default().fg(Color::White);
        frame.render_widget(
            Paragraph::new(self.messages_cache.clone())
                .style(style)
                //.scroll((0, scroll as u16))
                .block(
                    Block::bordered()
                        .light_yellow()
                        .title(" Response ".yellow()),
                ),
            area,
        );
    }

    /// Set running to false to quit the application.
    /// TODO: Implement cleanups and logging
    fn quit(&mut self) {
        self.running = false;
    }

    fn on_tick(&mut self) {
        // some recurring task
        //todo!()
    }

    fn process_command(&mut self) {
        self.current_command = self.command_buffer.value_and_reset();

        // save the command to history for logging
        self.command_history.push(self.current_command.clone());

        // append the command to the content of the history window
        self.command_cache.push(Line::from(vec![
            Span::styled("CMD: ", Style::new().fg(Color::Green)),
            Span::raw(self.current_command.clone()),
        ]));

        // add the command to the messages windows for context
        // the keyword TX signifies data transmitted to the device
        self.messages_cache.push(Line::from(vec![
            Span::styled("TX: ", Style::new().fg(Color::Blue)),
            Span::raw(self.current_command.clone()),
        ]));

        // mocking response
        let response = String::from("Sample text for the response ");

        // save the response to messages history for logging
        self.messages_history.push(response.clone());

        // add the response to the messages windows
        // the keyword RX signifies data received from the device
        self.messages_cache.push(Line::from(vec![
            Span::styled("RX: ", Style::new().fg(Color::Green)),
            Span::raw(response),
        ]));
    }
}
