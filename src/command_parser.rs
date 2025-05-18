use crate::communicator::{DEFAULT_BAUDRATE, DEFAULT_PORT, DEFAULT_TIMEOUT};
use crate::dmc_is;
use crate::dmc_is::{HostIS, DeviceIS, CommIS};

#[derive(Clone)]
pub enum Command {
    Host(Vec<HostIS>),
    Communicator(Vec<CommIS>),
    Device(Vec<DeviceIS>),
}

pub struct Parser {
    //buffer :String,
    //program :Vec<Command>,
    execute_list :Vec<Command>
}

impl Parser {
    pub fn new() -> Parser {
        Parser {
            //buffer : "".to_string(),
            //program : Vec::new(),
            execute_list : Vec::new(),
        }
    }

    /// Process command passed in a non-empty string `command`
    pub fn process(&mut self, command :&str) -> Result<&Vec<Command>, String> {
        self.execute_list.clear();
        let command = command.to_uppercase();
        let tokens: Vec<&str> = command.split_whitespace().collect();
        if let Err(err) = match tokens[0].as_bytes() {
            dmc_is::LISTEN => self.cmd_listen(),
            dmc_is::STOP => self.cmd_stop(),
            dmc_is::IDENTIFY=> self.cmd_identify(),
            dmc_is::ATTN => self.cmd_attn(),
            dmc_is::FINI => self.cmd_finish(),
            dmc_is::INIT => self.cmd_init(&tokens[1..]),
            // dmc_is::WAIT => self.cmd_listen(tokens),
            // dmc_is::DATA => self.cmd_listen(tokens),
            // dmc_is::DEND => self.cmd_listen(tokens),
            _ => return Err("Unrecognized command".to_string()),
        } {
            return Err(format!("While parsing '{command}': {err}"));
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

    fn cmd_identify(&mut self) -> Result<(), String> {
        self.execute_list.push(Command::Device(vec![DeviceIS::Identify]));
        Ok(())
    }
    
    fn cmd_attn(&mut self) -> Result<(), String> {
        self.execute_list.push(Command::Device(vec![DeviceIS::Attention]));
        Ok(())
    }
    
    fn cmd_finish(&mut self) -> Result<(), String> {
        self.execute_list.push(Command::Device(vec![DeviceIS::Finish]));
        Ok(())
    }
    
    fn cmd_init(&mut self, tokens: &[&str]) -> Result<(), String> {
        if tokens.len() % 2 != 0 {
            return Err("Wrong number of arguments".to_string());
        }
        self.execute_list.push(Command::Communicator(vec![CommIS::Init(
            DEFAULT_PORT.to_string(), 
            DEFAULT_BAUDRATE, 
            DEFAULT_TIMEOUT)]));
        Ok(())
    }
}

// for constructing the init command
// let (port, baudrate, timeout) = {
// if tokens.len() == 0 {
// (DEFAULT_PORT.to_string(), DEFAULT_BAUDRATE, DEFAULT_TIMEOUT)
// } else {
// extract_init_params(tokens)
// }
// };

// TODO: implement full parsing of
// init port aaa baudrate bbb timeout ccc
// fn extract_init_params(tokens: &[&str]) -> (String, u32, u64) {
//     match tokens[0] {
//         "PORT" => {
//             let port = tokens[1];
//             (port.to_string(), DEFAULT_BAUDRATE, DEFAULT_TIMEOUT)
//         }
//         // let baudrate = tokens[2].parse().unwrap_or(DEFAULT_BAUDRATE);
//         // let timeout = tokens[3].parse().unwrap_or(DEFAULT_TIMEOUT);
//         _ => (DEFAULT_PORT.to_string(), DEFAULT_BAUDRATE, DEFAULT_TIMEOUT),
//     }
// }
