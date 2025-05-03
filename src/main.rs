use std::{
    //io::stdout,
    time::{Duration, Instant},
};

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use device_commander::DeviceCommander;
use ratatui::{
    DefaultTerminal,
    Frame, //
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Paragraph},
};

//use serialport::new;
use tui_input::Input;
use tui_input::backend::crossterm::EventHandler;

mod device_commander;
mod dmc_is;

/// TUI caches to speed up rendering
//#[derive(Debug)]
struct OutPannel<'a> {
    content: Vec<Line<'a>>,
}

/// Exchange packet
pub struct Message {
    tx: String,
    rx: String,
    log: String,
    err: String,
}

impl Message {
    pub fn new() -> Self {
        Message {
            tx: "".to_string(),
            rx: "".to_string(),
            log: "".to_string(),
            err: "".to_string(),
        }
    }

    pub fn from_tx(ext: String) -> Self {
        let mut msg = Self::new();
        msg.tx = ext;
        msg
    }
    pub fn from_rx(ext: String) -> Self {
        let mut msg = Self::new();
        msg.rx = ext;
        msg
    }
    pub fn from_log(ext: String) -> Self {
        let mut msg = Self::new();
        msg.log = ext;
        msg
    }
    pub fn from_err(ext: String) -> Self {
        let mut msg = Self::new();
        msg.err = ext;
        msg
    }
}

impl<'a> OutPannel<'a> {
    pub fn new() -> Self {
        Self {
            content: vec![Line::raw("".to_string())],
        }
    }

    pub fn register_tx(&mut self, msg: String) {
        if msg.len() != 0 {
            self.content.push(Line::from(vec![
                Span::styled("TX: ", Style::new().fg(Color::Magenta)),
                Span::raw(msg.clone()),
            ]));
        }
    }

    pub fn register_rx(&mut self, msg: String) {
        if msg.len() != 0 {
            self.content.push(Line::from(vec![
                Span::styled("RX: ", Style::new().fg(Color::Yellow)),
                Span::raw(msg.clone()),
            ]));
        }
    }

    pub fn register_log(&mut self, msg: String) {
        if msg.len() != 0 {
            self.content.push(Line::from(vec![
                Span::styled("LOG: ", Style::new().fg(Color::Green)),
                Span::raw(msg.clone()),
            ]));
        }
    }

    pub fn register_err(&mut self, msg: String) {
        if msg.len() != 0 {
            self.content.push(Line::from(vec![
                Span::styled("ERR: ", Style::new().fg(Color::Red)),
                Span::raw(msg.clone()),
            ]));
        }
    }

    pub fn register_msg(&mut self, msg: &Message) {
        self.register_tx(msg.tx.clone());
        self.register_rx(msg.rx.clone());
        self.register_log(msg.log.clone());
        self.register_err(msg.err.clone());
    }
}

/// The state of the UI component of the application and interfacing
/// data structures
//#[derive(Default)]
struct App<'a> {
    /// Run/Quit flag
    running: bool,
    /// Buffer holding the current command
    cmd_buffer: Input,
    /// History of commands and messages in a vector for logging
    cmd_history: Vec<String>,
    msgs_history: Vec<String>,
    /// Device commander instance
    device: device_commander::DeviceCommander,
    /// Flag indicating whether to listen for incoming messages
    to_listen: bool,
    /// TUI pannels content
    cmd_pannel: OutPannel<'a>,
    msg_pannel: OutPannel<'a>,
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let app = App::new();
    let result = app.run(&mut terminal);
    ratatui::restore();
    result
}

impl<'a> App<'a> {
    pub fn new() -> Self {
        App {
            running: true,
            cmd_buffer: Input::default(),
            cmd_history: vec!["".to_string()],
            msgs_history: vec!["".to_string()],
            device: DeviceCommander::new(),
            to_listen: false,
            cmd_pannel: OutPannel::new(),
            msg_pannel: OutPannel::new(),
        }
    }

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
                        KeyCode::Enter => {
                            self.process_command();
                        }
                        _ => {
                            self.cmd_buffer.handle_event(&event);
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
        let comm_help = Line::from(vec![
            " Help: ".into(),
            "'help'".blue().bold(),
            ", ".into(),
            "'?'".blue().bold(),
            " Quit: ".into(),
            "<Esc>".blue().bold(),
            ", ".into(),
            "'exit'".blue().bold(),
        ]);

        let width = area.width.max(3) - 3; // borders and cursor
        let scroll = self.cmd_buffer.visual_scroll(width as usize);
        let style = Style::default().fg(Color::White);

        let input = Paragraph::new(self.cmd_buffer.value())
            .style(style)
            .scroll((0, scroll as u16))
            .block(
                Block::bordered()
                    .light_blue()
                    .title(" Enter instruction ".blue())
                    .title_bottom(comm_help),
            );
        frame.render_widget(input, area);
        // ratatui hides the cursor, so it should be explicitly shown
        // in the input widget
        let x = self.cmd_buffer.visual_cursor().max(scroll) - scroll + 1;
        frame.set_cursor_position((area.x + x as u16, area.y + 1));
    }

    fn render_history(&self, frame: &mut Frame, area: Rect) {
        // TODO: Implement scrolling functionality
        // let width = area.width.max(3) - 3;
        // let scroll = self.command_buffer.visual_scroll(width as usize);
        let style = Style::default().fg(Color::White);

        let input = Paragraph::new(self.cmd_pannel.content.clone())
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

        let device = format!(" Device: {} ", self.device.get_id());
        let state = if self.to_listen {
            "Listen".to_string()
        } else {
            "Idle".to_string()
        };
        let state = format!(" Status: {} ", state);
        let status_title = Line::from(format!("{}{}", device, state));

        frame.render_widget(
            Paragraph::new(self.msg_pannel.content.clone())
                .style(style)
                //.scroll((0, scroll as u16))
                .block(
                    Block::bordered()
                        .light_yellow()
                        .title(" Response ".yellow())
                        .title_bottom(status_title),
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
        if !self.to_listen {
            return;
        }
        match self.device.is_incoming() {
            Ok(incoming) => {
                if incoming {
                    match self.device.receive() {
                        Ok(msg) => {
                            self.msg_pannel.register_msg(&msg);
                            return;
                        }
                        Err(err) => {
                            self.msg_pannel.register_err(err);
                            self.to_listen = false;
                            return;
                        }
                    }
                }
            }
            Err(err) => {
                self.msg_pannel.register_err(err);
                self.to_listen = false;
            }
        }
    }

    fn process_command(&mut self) {
        let current_cmd = self.cmd_buffer.value_and_reset();

        self.cmd_history.push(current_cmd.clone());
        self.cmd_pannel.register_log(current_cmd.clone());

        let status = self.process_cmd(&current_cmd);
        match status {
            Ok(msg) => {
                self.msg_pannel.register_msg(&msg);
            }
            Err(err) => {
                self.msg_pannel.register_err(err);
            }
        }
    }

    /// Process the command
    /// process_cmd(cmd) -> Result<(TX_String, RX_String, LOG_String), String>
    pub fn process_cmd(&mut self, command: &String) -> Result<Message, String> {
        if command.len() == 0 {
            return Err("Command cannot be empty".to_string());
        }
        let tokens: Vec<&str> = command.split_whitespace().collect();
        match tokens[0].to_ascii_uppercase().as_str() {
            "INIT" => return self.cmd_init(&tokens[1..]),
            "LISTEN" => return self.cmd_listen(),
            "STOP" => return self.cmd_stop(&tokens[1..]),
            "SEND" => return self.cmd_send(&tokens[1..]),
            "IDENTIFY" => return self.cmd_identify(),
            "WAIT" => return self.cmd_wait(&tokens[1..]),
            "DATA" => return self.cmd_data(&tokens[1..]),
            "FINISH" => return self.cmd_finish(),
            _ => Err(format!("Unknown command: {}", tokens[0])),
        }
    }

    fn cmd_init(&mut self, toks: &[&str]) -> std::result::Result<Message, String> {
        if toks.len() % 2 != 0 {
            return Err("Invalid number of arguments for INIT".to_string());
        }
        return self.device.process_init(toks);
    }

    fn cmd_listen(&mut self) -> std::result::Result<Message, String> {
        self.to_listen = true;
        Ok(Message::from_log("Receiving...".to_string()))
    }

    fn cmd_stop(&mut self, _: &[&str]) -> std::result::Result<Message, String> {
        self.to_listen = false;
        Ok(Message::from_tx("STOP".to_string()))
    }

    fn cmd_send(&mut self, toks: &[&str]) -> std::result::Result<Message, String> {
        if toks.is_empty() {
            return Err("No SEND data provided".to_string());
        }
        let tx_string = toks.join(" ");
        if let Err(err) = self.device.send(&tx_string) {
            return Err(err);
        }
        Ok(Message::from_tx(tx_string))
    }

    fn cmd_identify(&mut self) -> std::result::Result<Message, String> {
        match self.device.process_identify() {
            Ok(msg) =>
            // let mut msg = Message::default();
            // msg.tx = cmd;
            // msg.rx = name;
            {
                Ok(msg)
            }
            Err(err) => Err(err),
        }
    }

    fn cmd_finish(&mut self) -> std::result::Result<Message, String> {
        return self.device.process_finish();
    }

    fn cmd_wait(&self, _: &[&str]) -> std::result::Result<Message, String> {
        todo!()
    }

    fn cmd_data(&self, _: &[&str]) -> std::result::Result<Message, String> {
        todo!()
    }
}
