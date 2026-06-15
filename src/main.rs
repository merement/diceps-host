use std::time::{Duration, Instant};

//use color_eyre;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
//use crossterm::ExecutableCommand;
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState,},
};

//use serialport::new;
use tui_input::Input;
use tui_input::backend::crossterm::EventHandler;

mod dmc_is;
mod command_parser;
use command_parser::{Parser, Command};
mod communicator;
use communicator::Communicator;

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

//#[derive(Clone, Copy)]
#[derive(PartialEq, Eq)]
enum ActivePanel {
    Cmd,
    Msg,
}

/// Panel's content for TUI caches and logging
struct Panel {
    content: Vec<Line<'static>>,
    scroll: usize,
    // stay pinned to the bottom with new messages
    follow_tail: bool,
}

// TODO: Implement Line registration for logging
// (line-id (timestamp ?), Line)
// for future logging
// struct LogEntry {
//     timestamp: Instant,
//     kind: LogKind,
//     text: String,
// }

// conf const
const MAX_PANEL_LINES: usize = 1_000;

impl Panel {
    pub fn new() -> Self {
        Self {
            content: vec![Line::raw("".to_string())],
            // /// When the panel (log) is created
            // self.line_id.push(Instant::now());
            scroll: 0,
            follow_tail: true,
        }
    }

    pub fn max_scroll(&self, viewport_height: u16) -> usize {
        let viewport_height = viewport_height as usize;
        self.content.len().saturating_sub(viewport_height)
    }

    pub fn scroll_offset(&mut self, viewport_height: u16) -> usize {
        let max_scroll = self.max_scroll(viewport_height);

        if self.follow_tail {
            self.scroll = max_scroll;
        } else {
            self.scroll = self.scroll.min(max_scroll);
        }

        self.scroll
    }

    pub fn scroll_up(&mut self, amount: usize) {
        self.scroll = self.scroll.saturating_sub(amount);
        self.follow_tail = false;
    }

    pub fn scroll_down(&mut self, amount: usize, viewport_height: u16) {
        let max_scroll = self.max_scroll(viewport_height);
        self.scroll = self.scroll.saturating_add(amount).min(max_scroll);
        self.follow_tail = self.scroll == max_scroll;
    }

    pub fn scroll_top(&mut self) {
        self.scroll = 0;
        self.follow_tail = false;
    }

    pub fn scroll_bottom(&mut self, viewport_height: u16) {
        self.scroll = self.max_scroll(viewport_height);
        self.follow_tail = true;
    }
    fn push_line(&mut self, line: Line<'static>) {
        self.content.push(line);

        if self.content.len() > MAX_PANEL_LINES {
            let excess = self.content.len() - MAX_PANEL_LINES;
            self.content.drain(0..excess);
            self.scroll = self.scroll.saturating_sub(excess);
        }
    }
    
    // conf TX_COLOR = Color::Magenta
    pub fn register_tx(&mut self, msg: String) {
        if msg.is_empty() { return }

        self.push_line(Line::from(vec![
            Span::styled("TX: ", Style::new().fg(Color::Magenta)),
            Span::raw(msg.clone()),
        ]));
    }

    // conf RX_COLOR = Color::Yellow
    pub fn register_rx(&mut self, msg: String) {
        if msg.is_empty() { return }

        self.push_line(Line::from(vec![
            Span::styled("RX: ", Style::new().fg(Color::Yellow)),
            Span::raw(msg.clone()),
        ]));
    }

    // conf LOG_COLOR = Color::Green
    pub fn register_log(&mut self, msg: String) {
        if msg.is_empty() { return }

        self.push_line(Line::from(vec![
            Span::styled("LOG: ", Style::new().fg(Color::Green)),
            Span::raw(msg.clone()),
        ]));
    }

    // conf ERR_COLOR = Color::Red
    pub fn register_err(&mut self, msg: String) {
        if msg.is_empty() { return }

        self.content.push(Line::from(vec![
            Span::styled("ERR: ", Style::new().fg(Color::Red)),
            Span::raw(msg.clone()),
        ]));
        // self.line_id.push(Instant::now());
    }

    // Register full Message in order: TX, RX, LOG, ERR
    pub fn register_msg(&mut self, msg: &Message) {
        self.register_tx(msg.tx.clone());
        self.register_rx(msg.rx.clone());
        self.register_log(msg.log.clone());
        self.register_err(msg.err.clone());
    }
}

struct App {
    /// Run/Quit flag
    running: bool,
    /// Buffer holding the current command
    cmd_buffer: Input,
    channel: Communicator,
    lexer: Parser,
    /// Flag indicating whether to listen for incoming messages
    to_listen: bool,
    /// TUI panels content
    cmd_panel: Panel,
    msg_panel: Panel,
    active_panel: ActivePanel,
    last_cmd_viewport_height: u16,
    last_msg_viewport_height: u16,
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let app = App::new();
    let result = app.run(&mut terminal);
    ratatui::restore();
    result
}

//impl<'a> App<'a> {
impl App {
    pub fn new() -> Self {
        App {
            running: true,
            cmd_buffer: Input::default(),
            cmd_panel: Panel::new(),
            msg_panel: Panel::new(),
            to_listen: false,
            channel: Communicator::new(),
            lexer: Parser::new(),
            active_panel: ActivePanel::Cmd,
            last_cmd_viewport_height: 1,
            last_msg_viewport_height: 1,
        }
    }

    fn toggle_active_panel(&mut self) {
        self.active_panel = match self.active_panel {
            ActivePanel::Cmd => ActivePanel::Msg,
            ActivePanel::Msg => ActivePanel::Cmd,
        };
    }

    fn scroll_active_up(&mut self) {
        match self.active_panel {
            ActivePanel::Cmd => {
                let amount = self.last_cmd_viewport_height.max(1) as usize;
                self.cmd_panel.scroll_up(amount);
            }
            ActivePanel::Msg => {
                let amount = self.last_msg_viewport_height.max(1) as usize;
                self.msg_panel.scroll_up(amount);
            }
        }
    }

    fn scroll_active_down(&mut self) {
        match self.active_panel {
            ActivePanel::Cmd => {
                let amount = self.last_cmd_viewport_height.max(1) as usize;
                self.cmd_panel
                    .scroll_down(amount, self.last_cmd_viewport_height);
            }
            ActivePanel::Msg => {
                let amount = self.last_msg_viewport_height.max(1) as usize;
                self.msg_panel
                    .scroll_down(amount, self.last_msg_viewport_height);
            }
        }
    }

    fn scroll_active_top(&mut self) {
        match self.active_panel {
            ActivePanel::Cmd => self.cmd_panel.scroll_top(),
            ActivePanel::Msg => self.msg_panel.scroll_top(),
        }
    }

    fn scroll_active_bottom(&mut self) {
        match self.active_panel {
            ActivePanel::Cmd => {
                self.cmd_panel.scroll_bottom(self.last_cmd_viewport_height);
            }
            ActivePanel::Msg => {
                self.msg_panel.scroll_bottom(self.last_msg_viewport_height);
            }
        }
    }

    pub fn run(mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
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

                        KeyCode::Tab => self.toggle_active_panel(),

                        KeyCode::PageUp => self.scroll_active_up(),
                        
                        KeyCode::PageDown=> self.scroll_active_down(),

                        KeyCode::Home if key.modifiers.contains(KeyModifiers::CONTROL) => self.scroll_active_top(),
                        
                        KeyCode::End if key.modifiers.contains(KeyModifiers::CONTROL) => self.scroll_active_bottom(),
                        
                        _ => { self.cmd_buffer.handle_event(&event); },
                    }
                }
            }

            if last_tick.elapsed() >= tick_rate {
                last_tick = Instant::now();
                if !self.to_listen { continue; }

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
            .constraints([
                Constraint::Percentage(50),
                Constraint::Percentage(50)])
            .split(app_layout[1]);

        let control_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Percentage(100)])
            .split(content_layout[0]);

        // The app header
        frame.render_widget(
            Paragraph::new(title).alignment(Alignment::Center),
            app_layout[0],
        );

        self.render_control(frame, control_layout[0]);
        self.render_cmd(frame, control_layout[1]);
        self.render_msg(frame, content_layout[1]);
    }

    fn render_scrollbar(
        &self,
        frame: &mut Frame,
        area: Rect,
        content_len: usize,
        max_scroll: usize,
        scroll: usize,
    ) {
        if content_len == 0 || max_scroll == 0 { return; }

        let mut scrollbar_state =
            ScrollbarState::new(max_scroll)
            .position(scroll);

        // keep in mind the alternative
        // Scrollbar::default().orientation(ScrollbarOrientation::VerticalRight)
        frame.render_stateful_widget(
            Scrollbar::new(ScrollbarOrientation::VerticalRight),
            area,
            &mut scrollbar_state,
        );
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
            "'quit'".blue().bold(),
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

    fn render_cmd(&mut self, frame: &mut Frame, area: Rect) {
        let style = Style::default().fg(Color::White);

        let title = if self.active_panel == ActivePanel::Cmd {
            " Control History [active]"
        } else {
            " Control History "
        };

        let block = Block::bordered()
            .light_blue()
            .title(title.blue());

        let inner = block.inner(area);
        self.last_cmd_viewport_height = inner.height.max(1);

        let scroll = self.cmd_panel.scroll_offset(inner.height);

        frame.render_widget(block, area);
        
        let paragraph = Paragraph::new(Text::from(self.cmd_panel.content.clone()))
            .style(style)
            .scroll((scroll as u16, 0));

        frame.render_widget(paragraph, inner);

        self.render_scrollbar(
            frame,
            area,
            self.cmd_panel.content.len(),
            self.cmd_panel.max_scroll(inner.height), scroll,
        );
    }

    fn render_msg(&mut self, frame: &mut Frame, area: Rect) {
        let style = Style::default().fg(Color::White);

        let device = format!(" Device: {} ", self.channel.get_id());
        let device_status = format!(" Synced: {}", self.channel.get_device_status());
        let monitor_state = if self.to_listen {
            "Listen"
        } else {
            "Idle"
        };
        let monitor = format!(" Monitor: {monitor_state} ");
        let status_title = Line::from(format!("{}{}{}", &device, &device_status, monitor));

        let title = if self.active_panel == ActivePanel::Msg {
            " Response [active] "
        } else {
            " Response "
        };

        let block = Block::bordered()
            .light_yellow()
            .title(title.yellow())
            .title_bottom(status_title);

        let inner = block.inner(area);
        self.last_msg_viewport_height = inner.height.max(1);

        let scroll = self.msg_panel.scroll_offset(inner.height);

        frame.render_widget(block, area);
        
        let paragraph =
            Paragraph::new(Text::from(self.msg_panel.content.clone()))
                .style(style)
                .scroll((scroll as u16, 0));

        frame.render_widget(paragraph, inner);

        self.render_scrollbar(
            frame,
            area,
            self.msg_panel.content.len(),
            self.msg_panel.max_scroll(inner.height),
            scroll
        );
    }

    /// Set running to false to quit the application.
    /// TODO: Implement cleanups and logging
    fn quit(&mut self) {
        let _ = self.cmd_host_quit();
    }

    fn cmd_host_quit(&mut self) -> DstPanel {
        self.running = false;
        DstPanel::Msg(Message::from_log("Exiting".to_string()))
    }


    fn on_tick(&mut self) -> Result<(), String> {
        match self.channel.is_incoming() {
            Err(err) => return Err(err),
            Ok(incoming) => {
                if !incoming {
                    return Ok(());
                }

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
        self.cmd_panel.register_log(current_cmd.clone());

        if current_cmd.trim().is_empty() {
            self.cmd_panel
                .register_msg(&Message::from_err("Empty command".to_string()));
            return;
        }

        let program =
            match self.lexer.process(&current_cmd) {
                Ok(program) => program,
                Err(err) => {
                    self.cmd_panel.register_err(err);
                    return;
                }
            };
        
        if program.is_empty() {
            self.cmd_panel
                .register_log("Instruction registered".to_string());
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
            DstPanel::Msg(msg) => self.msg_panel.register_msg(msg),
            DstPanel::Cmd(msg) => self.cmd_panel.register_msg(msg),
        }
    }

    fn execute_host(&mut self, instructions: &[dmc_is::HostIS]) {
        for inst in instructions {
            let status = match inst {
                dmc_is::HostIS::Listen => self.cmd_host_listen(),
                dmc_is::HostIS::Stop => self.cmd_host_stop(),
                dmc_is::HostIS::Quit => self.cmd_host_quit(),
                // TODO: dmc_is::HostIS:Identify =>
            };
            self.process_response(&status);
        }
    }

    fn execute_comm(&mut self, instructions: &[dmc_is::CommIS]) {
        for inst in instructions {
            let status = self.channel.execute(inst);
            match status {
                Ok(msg) => self.msg_panel.register_msg(&msg),
                Err(err) => self.cmd_panel.register_err(err),
            }
        }
    }

    fn execute_dev(&mut self, instructions: &[dmc_is::DeviceIS]) {
        for inst in instructions {
            let status = self.channel.execute_pass(inst);
            match status {
                Ok(messages) => {
                    for msg in messages {
                        self.msg_panel.register_msg(&msg);
                    }
                }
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

}

// /// History of commands and messages in a vector for logging
// cmd_history: Vec<String>,
// msg_history: Vec<String>,
