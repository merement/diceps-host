use std::time::{Duration, Instant};

//use color_eyre;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
//use crossterm::ExecutableCommand;
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Paragraph},
};

//use serialport::new;
use tui_input::Input;
use tui_input::backend::crossterm::EventHandler;

mod dmc_is;
mod command_parser;
use command_parser::Parser;
mod communicator;
use communicator::Communicator;
use crate::command_parser::Command;

/// TUI caches to speed up rendering
//#[derive(Debug)]
struct Panel<'a> {
    content: Vec<Line<'a>>,
}

/// Exchange packet
pub struct Message {
    tx: String,
    rx: String,
    log: String,
    err: String,
}

impl Default for Message {
    fn default() -> Self {
        Self::new()
    }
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

/// Message with the destination Panel (cmd, msg)
enum DstPanel {
    Cmd(Message),
    Msg(Message),
}

impl<'a> Panel<'a> {
    pub fn new() -> Self {
        Self {
            content: vec![Line::raw("".to_string())],
        }
    }

    pub fn register_tx(&mut self, msg: String) {
        if !msg.is_empty() {
            self.content.push(Line::from(vec![
                Span::styled("TX: ", Style::new().fg(Color::Magenta)),
                Span::raw(msg.clone()),
            ]));
        }
    }

    pub fn register_rx(&mut self, msg: String) {
        if !msg.is_empty() {
            self.content.push(Line::from(vec![
                Span::styled("RX: ", Style::new().fg(Color::Yellow)),
                Span::raw(msg.clone()),
            ]));
        }
    }

    pub fn register_log(&mut self, msg: String) {
        if !msg.is_empty() {
            self.content.push(Line::from(vec![
                Span::styled("LOG: ", Style::new().fg(Color::Green)),
                Span::raw(msg.clone()),
            ]));
        }
    }

    pub fn register_err(&mut self, msg: String) {
        if !msg.is_empty() {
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
    msg_history: Vec<String>,
    /// Device commander instance
    channel: Communicator,
    lexer: Parser,
    /// Flag indicating whether to listen for incoming messages
    to_listen: bool,
    /// TUI panels content
    cmd_panel: Panel<'a>,
    msg_panel: Panel<'a>,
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
            msg_history: vec!["".to_string()],
            cmd_panel: Panel::new(),
            msg_panel: Panel::new(),
            to_listen: false,
            channel: Communicator::new(),
            lexer: Parser::new(),
        }
    }

    /// Application's main loop
    pub fn run(mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        self.running = true;

        let tick_rate = Duration::from_millis(50);
        let mut last_tick = Instant::now();
        while self.running {
            terminal.draw(|frame| self.render(frame))?;

            let timeout = tick_rate.saturating_sub(last_tick.elapsed());
            if event::poll(timeout)? {
                let event = event::read()?;
                if let Event::Key(key) = event {
                    if key.kind != KeyEventKind::Press { continue; }

                    match key.code {
                        KeyCode::Esc => self.quit(),
                        KeyCode::Enter => self.process_command(),
                        _ => {
                            self.cmd_buffer.handle_event(&event);
                        }
                    }
                }
            }

            if last_tick.elapsed() >= tick_rate {
                last_tick = Instant::now();
                if !self.to_listen { continue }

                if let Err(err) = self.on_tick() {
                    self.msg_panel.register_err(err);
                    self.to_listen = false;
                }
            }
        }
        Ok(())
    }

    /// Renders the UI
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
        self.render_cmd(frame, control_layout[1]);
        self.render_msg(frame, content_layout[1]);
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

    fn render_cmd(&self, frame: &mut Frame, area: Rect) {
        // TODO: Implement scrolling functionality
        // let width = area.width.max(3) - 3;
        // let scroll = self.command_buffer.visual_scroll(width as usize);
        let style = Style::default().fg(Color::White);

        let input = Paragraph::new(self.cmd_panel.content.clone())
            .style(style)
            //.scroll((0, scroll as u16))
            .block(
                Block::bordered()
                    .light_blue()
                    .title(" Control History ".blue()),
            );
        frame.render_widget(input, area);
    }

    fn render_msg(&mut self, frame: &mut Frame, area: Rect) {
        // TODO: Implement scrolling functionality
        // let width = area.width.max(3) - 3;
        // let scroll = self.command_buffer.visual_scroll(width as usize);
        let style = Style::default().fg(Color::White);

        let device = format!(" Device: {} ", self.channel.get_id());
        let device_status = format!(" Synced: {}", self.channel.get_device_status());
        let monitor_state = if self.to_listen {
            "Listen".to_string()
        } else {
            "Idle".to_string()
        };
        let monitor = format!(" Monitor: {monitor_state} ");
        let status_title = Line::from(format!("{}{}{}", &device, &device_status, &monitor));

        frame.render_widget(
            Paragraph::new(self.msg_panel.content.clone())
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

    fn on_tick(&mut self) -> Result<(), String> {
        match self.channel.is_incoming() {
            Err(err) => return Err(err),
            Ok(incoming) => {
                if !incoming { return Ok(()); }

                match self.channel.receive() {
                    Err(err) => return Err(err),
                    Ok(mut msg) => {
                        msg.rx.push_str(" (on_tick)");
                        self.msg_panel.register_msg(&msg)
                    }
                }
            }
        }
        Ok(())
    }

    fn process_command(&mut self) {
        let current_cmd = self.cmd_buffer.value_and_reset();

        self.cmd_history.push(current_cmd.clone());
        self.cmd_panel.register_log(current_cmd.clone());

        if current_cmd.is_empty() {
            self.cmd_panel.register_msg(&Message::from_err("Empty command".to_string()));
            return;
        }

        let program  = self.lexer.process(&current_cmd);
        if let Err(err) = program {
            return self.cmd_panel.register_err(err);
        }
        let program = program.unwrap();
        if program.is_empty() {
            self.cmd_panel.register_log("Instruction registered".to_string());
        }
        // we need to detach the executed program from self
        for cmd in program.clone() {
            match cmd {
                Command::Host(insts) => self.execute_host(&insts),
                Command::Communicator(insts) => self.execute_comm(&insts),
                Command::Device(insts) => self.execute_dev(&insts),
            }
        }
    }
    
    fn process_response(&mut self, response: &DstPanel) {
        match response {
            DstPanel::Msg(msg) => {self.msg_panel.register_msg(msg)},
            DstPanel::Cmd(msg) => {self.cmd_panel.register_msg(msg)},
        }
    } 
    fn execute_host(&mut self, instructions: &Vec<dmc_is::HostIS>) {
        for inst in instructions {
            let status = match inst {
                dmc_is::HostIS::Listen => self.cmd_host_listen(),
                dmc_is::HostIS::Stop => self.cmd_host_stop(),
            };
            self.process_response(&status);
        }
    }
    
    fn execute_comm(&mut self, instructions: &Vec<dmc_is::CommIS>) {
        for inst in instructions {
            let status = self.channel.execute(inst);
            match status {
                Ok(msg) => self.msg_panel.register_msg(&msg),
                Err(err) => self.cmd_panel.register_err(err),
            }
        }
    }

    fn execute_dev(&mut self, instructions: &Vec<dmc_is::DeviceIS>) {
        for inst in instructions {
            let status = self.channel.execute_pass(inst);
            match status {
                Ok(messages) => {
                    for msg in messages {
                        self.msg_panel.register_msg(&msg);
                    }
                },
                Err(err) => self.cmd_panel.register_err(err),
            }
        }
    }
    
    fn cmd_host_listen(&mut self) -> DstPanel {
        self.to_listen = true;
        DstPanel::Msg(Message::from_log("Listening...".to_string()))
    }

    fn cmd_host_stop(&mut self) -> DstPanel {
        self.to_listen = false;
        DstPanel::Msg(Message::from_log("Stopped listening".to_string()))
    }
    
    // fn cmd_da_select(&mut self, tokens: &[&str]) -> DstPanel {
    //     return match self.channel.select(tokens) {
    //         Err(err) => DstPanel::Msg(Message::from_err(err)),
    //         Ok(msg) => DstPanel::Msg(msg),
    //     };
    // }
}
