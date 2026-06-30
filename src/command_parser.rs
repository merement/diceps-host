use crate::communicator::serial::PortParameters;
use crate::dmc_is;
use crate::dmc_is::{CommIS, DeviceIS, HostIS};

#[derive(Clone)]
pub enum Command {
    Host(Vec<HostIS>),
    Communicator(Vec<CommIS>),
    Device(Vec<DeviceIS>),
}

pub struct Parser {
    //buffer :String,
    //program :Vec<Command>,
    execute_list: Vec<Command>,
}

impl Parser {
    pub fn new() -> Parser {
        Parser {
            //buffer : "".to_string(),
            //program : Vec::new(),
            execute_list: Vec::new(),
        }
    }

    /// Process command passed in a non-empty string `command`
    pub fn process(&mut self, command: &str) -> Result<&Vec<Command>, String> {
        self.execute_list.clear();
        let tokens: Vec<&str> = command.split_whitespace().collect();
        if tokens.is_empty() {
            return Ok(&self.execute_list);
        }
        let first_token_upper = tokens[0].to_uppercase();
        if let Err(err) = match first_token_upper.as_bytes() {
            // Host
            dmc_is::LISTEN => self.cmd_listen(),
            dmc_is::STOP => self.cmd_stop(),
            dmc_is::QUIT => self.cmd_quit(),
            // Communicator
            dmc_is::INIT => self.cmd_init(&tokens[1..]),
            dmc_is::SELECT => self.cmd_select(&tokens[1..]),
            // Device
            dmc_is::IDENTIFY | dmc_is::IDENTIFY_STR => self.cmd_identify(),
            dmc_is::ATTN | dmc_is::ATTN_STR => self.cmd_attn(),
            dmc_is::FINI | dmc_is::FINI_STR => self.cmd_finish(),
            // dmc_is::WAIT => self.cmd_wait(),
            // dmc_is::DATA => self.cmd_data(tokens[1..]),
            // dmc_is::DEND => self.cmd_dend(),
            _ => return Err("Unrecognized command".to_string()),
        } {
            return Err(format!("Error while parsing '{command}': {err}"));
        }
        Ok(&self.execute_list)
    }

    fn cmd_listen(&mut self) -> Result<(), String> {
        self.execute_list.push(Command::Host(vec![HostIS::Listen]));
        Ok(())
    }

    fn cmd_stop(&mut self) -> Result<(), String> {
        self.execute_list.push(Command::Host(vec![HostIS::Stop]));
        Ok(())
    }

    fn cmd_quit(&mut self) -> Result<(), String> {
        self.execute_list.push(Command::Host(vec![HostIS::Quit]));
        Ok(())
    }

    fn cmd_identify(&mut self) -> Result<(), String> {
        self.execute_list
            .push(Command::Device(vec![DeviceIS::Identify]));
        // TODO: push IDFY to host
        Ok(())
    }

    fn cmd_attn(&mut self) -> Result<(), String> {
        self.execute_list
            .push(Command::Device(vec![DeviceIS::Attention]));
        Ok(())
    }

    fn cmd_finish(&mut self) -> Result<(), String> {
        self.execute_list
            .push(Command::Device(vec![DeviceIS::Finish]));
        Ok(())
    }

    fn cmd_init(&mut self, tokens: &[&str]) -> Result<(), String> {
        if tokens.len() % 2 != 0 {
            return Err("Wrong number of arguments".to_string());
        }
        let mut parameters = PortParameters::new();
        for pair in tokens.chunks(2) {
            match pair[0].to_uppercase().as_str() {
                "PORT" => {
                    parameters = parameters.port(pair[1]);
                }
                "BAUDERATE" => {
                    let rate = match pair[1].parse() {
                        Ok(rate) => rate,
                        Err(_) => return Err("Invalid baudrate".to_string()),
                    };

                    parameters = parameters.baudrate(rate);
                }
                "TIMEOUT" => {
                    let timeout = match pair[1].parse() {
                        Ok(timeout) => timeout,
                        Err(_) => return Err("Invalid timeout".to_string()),
                    };

                    parameters = parameters.timeout(timeout);
                }
                _ => return Err("Invalid parameters of INIT".to_string()),
            }
        }

        self.execute_list
            .push(Command::Communicator(vec![CommIS::Init(parameters)]));
        Ok(())
    }

    fn cmd_select(&mut self, tokens: &[&str]) -> Result<(), String> {
        if tokens.is_empty() {
            return Err("Channel name is missing".to_string());
        }
        self.execute_list
            .push(Command::Communicator(vec![CommIS::Select(
                tokens[0].to_string(),
            )]));
        Ok(())
    }
}
