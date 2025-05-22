use std::time::{Duration, Instant};

// len("DMC53:" + b"000") = 9
pub const SIGNATURE_LENGTH: usize = 9;

//const MAX_ATTEMPTS: usize = 10;

mod serial;
pub use serial::PortParameters;
use serial::{DEFAULT_BAUDRATE, DEFAULT_PORT, DEFAULT_TIMEOUT};

use crate::Message;

use crate::dmc_is;
use crate::dmc_is::{CommIS, DeviceIS, MSG};
// /// Origin and the type of error
// enum ErrorKind {
//     /// Device-related error (not initialized, not ready ...)
//     Device,
//     /// Command-related error (invalid command, invalid arguments ...)
//     CommandForm,
//     /// Error due to execution on the terminal device
//     CommandDevice,
// }
//
pub enum Channel {
    Serial(PortParameters),
    Socket(String),
}

impl Channel {
    pub fn to_string(&self) -> String {
        match self {
            Self::Serial(parameters) => format!(
                "SERIAL (PORT {} BAUDRATE {} TIMEOUT {})",
                parameters.port, parameters.baudrate, parameters.timeout
            ),
            Self::Socket(address) => format!("IPC SOCKET ({})", address),
        }
    }
}

pub enum CommState {
    StartAttention,
    ConfirmAttention,
    FinalizeAttention,
}

impl CommState {
    pub fn to_string(&self) -> String {
        match self {
            Self::StartAttention => "Attention handshake initiated".to_string(),
            Self::ConfirmAttention => "Confirm commitment".to_string(),
            Self::FinalizeAttention => "Finalizing attention handshake".to_string(),
        }
    }
}

#[derive(Debug, Default)]
pub struct Communicator {
    parameters: PortParameters,
    instance: Option<serial::Device>,
    sync_status: bool,
    id: String,
}

impl Communicator {
    pub fn new() -> Self {
        Communicator {
            parameters: PortParameters {
                port: DEFAULT_PORT.to_string(),
                timeout: DEFAULT_TIMEOUT,
                baudrate: DEFAULT_BAUDRATE,
            },
            instance: None,
            id: "".to_string(),
            sync_status: false,
        }
    }

    pub fn get_id(&self) -> &str {
        if !self.id.is_empty() {
            &self.id
        } else {
            "**** "
        }
    }

    pub fn get_device_status(&mut self) -> &str {
        if self.instance.is_none() || !self.sync_status {
            return "----";
        }
        if self.sync_status && self.is_incoming().is_ok() {
            return "ATTN";
        }
        // reached if some error
        self.sync_status = false;
        "----"
    }

    pub fn is_incoming(&self) -> Result<bool, String> {
        match self.instance {
            Some(ref instance) => match instance.is_incoming() {
                Ok(is_incoming) => Ok(is_incoming),
                Err(err) => Err(err.to_string()),
            },
            None => Err(serial::Error::PortNotInitialized.to_string()),
        }
    }

    pub fn receive(&mut self) -> Result<Message, String> {
        match self.instance {
            Some(ref mut instance) => match instance.receive() {
                Ok(data) => Ok(Message::from_rx(String::from_utf8(data).unwrap())),
                Err(err) => Err(err.to_string()),
            },
            None => Err(serial::Error::PortNotInitialized.to_string()),
        }
    }

    pub fn send(&mut self, command: &[u8]) -> Result<(), String> {
        match self.instance {
            Some(ref mut instance) => match instance.send(command) {
                Ok(_) => Ok(()),
                Err(err) => Err(err.to_string()),
            },
            None => Err(serial::Error::PortNotInitialized.to_string()),
        }
    }

    pub fn execute(&mut self, instruction: &CommIS) -> Result<Message, String> {
        match instruction {
            CommIS::Init(port_parameters) => self.process_init(port_parameters),
            CommIS::Select(channel) => self.process_select(channel),
            //_ => Err(serial::Error::InvalidCommand.to_string()),
        }
    }

    pub fn process_init(&mut self, port: &PortParameters) -> Result<Message, String> {
        self.parameters = port.to_owned();

        if let Ok(instance) = serial::Device::new(&self.parameters) {
            self.instance = Some(instance);
            let mut msg = Message::new();
            msg.tx = format!(
                "INIT PORT {} BAUDRATE {} TIMEOUT {}",
                &self.parameters.port, self.parameters.baudrate, self.parameters.timeout
            );
            msg.log = "Device initialized".to_string();
            Ok(msg)
        } else {
            self.instance = None;
            Err(serial::Error::PortNotActivated.to_string())
        }
    }

    pub fn process_select(&mut self, _: &str) -> Result<Message, String> {
        todo!()
    }

    pub fn execute_pass(&mut self, instruction: &DeviceIS) -> Result<Vec<Message>, String> {
        match instruction {
            DeviceIS::Attention => self.process_attn(),
            DeviceIS::Identify => self.process_identify(),
            DeviceIS::Finish => self.process_finish(),
            // DeviceIS::Data(_) => {}
            // DeviceIS::DataEnd => {}
            //_ => Err(serial::Error::InvalidCommand.to_string()),
        }
    }

    fn process_attn(&mut self) -> Result<Vec<Message>, String> {
        if self.instance.is_none() {
            self.sync_status = false;
            return Err(serial::Error::PortNotInitialized.to_string());
        }
        if self.sync_status {
            return self.confirm_attn();
        }

        let mut messages = Vec::<Message>::new();
        let instance = self.instance.as_mut().unwrap();
        instance.clear_input();

        let cmd_str = DeviceIS::Attention;
        messages.push(Message::from_log(CommState::StartAttention.to_string()));
        if let Err(err) = instance.send(&cmd_str.to_bytes()) {
            self.sync_status = false;
            return Err(format!("At initializing attention handshake {err}"));
        }
        messages.push(Message::from_tx(cmd_str.to_string()));

        messages.push(Message::from_log(
            "Collecting undelivered remnants".to_string(),
        ));
        match instance.receive_waiting(1500) {
            Err(err) => {
                self.sync_status = false;
                return Err(format!("At collecting remnants {err}"));
            }
            Ok(data) => {
                if data.len() > 2 {
                    let tail = &data[data.len() - 3..];
                    if tail == MSG::End.to_bytes() {
                        messages.push(Message::from_log("Valid termination received".to_string()));
                    }
                }
                messages.push(Message::from_rx(String::from_utf8(data).unwrap()));
            }
        }
        match self.confirm_attn() {
            Err(err) => Err(err),
            Ok(mut data) => {
                messages.append(&mut data);
                Ok(messages)
            }
        }
    }

    fn confirm_attn(&mut self) -> Result<Vec<Message>, String> {
        let instance = &mut self.instance.as_mut().unwrap();
        let mut messages = Vec::<Message>::new();

        let cmd_str = dmc_is::MSG::Ready;
        match instance.send(&cmd_str.to_bytes()) {
            Err(err) => {
                self.sync_status = false;
                return Err(format!("At confirming commitment {}", err.to_string()));
            }
            Ok(_) => messages.push(Message {
                tx: cmd_str.to_string(),
                rx: "".to_string(),
                log: CommState::ConfirmAttention.to_string(),
                err: "".to_string(),
            }),
        }

        match instance.receive_waiting(1500) {
            Err(err) => {
                self.sync_status = false;
                Err(format!("At finalizing commitment {}", err.to_string()))
            }
            Ok(data) => {
                // TODO: Confirm receiving MSG::Ready
                self.sync_status = true;
                messages.push(Message {
                    tx: "".to_string(),
                    rx: String::from_utf8(data).unwrap(),
                    log: CommState::FinalizeAttention.to_string(),
                    err: "".to_string(),
                });
                Ok(messages)
            }
        }
    }

    fn process_identify(&mut self) -> Result<Vec<Message>, String> {
        if self.instance.is_none() {
            return Err(serial::Error::PortNotInitialized.to_string());
        }
        let mut messages = Vec::<Message>::new();
        let cmd_str = DeviceIS::Identify;
        let ref mut instance = self.instance.as_mut().unwrap();
        if let Err(err) = instance.send(&cmd_str.to_bytes()) {
            return Err(format!(
                "At sending identification request {}",
                err.to_string()
            ));
        }
        messages.push(Message::from_tx(cmd_str.to_string()));
        blocking_delay(50);

        match self.receive() {
            Err(err) => Err(err),
            Ok(msg) => {
                if msg.rx.len() != SIGNATURE_LENGTH {
                    messages.push(Message::from_err(format!(
                        "First signature '{}' (len = {}) is unrecognizable. ",
                        msg.rx.clone(),
                        msg.rx.len()
                    )));
                }
                messages.push(msg);
                Ok(messages)
            }
        }
    }

    fn process_finish(&mut self) -> Result<Vec<Message>, String> {
        if self.instance.is_none() {
            return Err(serial::Error::PortNotInitialized.to_string());
        }
        let mut messages = Vec::<Message>::new();
        let cmd_str = DeviceIS::Finish;
        let instance = &mut self.instance.as_mut().unwrap();

        match instance.send(&cmd_str.to_bytes()) {
            Ok(_) => {}
            Err(err) => return Err(err.to_string()),
        };
        messages.push(Message::from_tx(cmd_str.to_string()));
        blocking_delay(100);

        match self.receive() {
            Err(err) => Err(err),
            Ok(msg) => {
                if msg.rx == MSG::Bye.to_string() {
                    messages.push(Message::from_log("Finished session confirmed".to_string()))
                }
                messages.push(msg);
                Ok(messages)
            }
        }
    }
}

fn blocking_delay(delay: u64) {
    let last_tick = Instant::now();
    let tick_rate = Duration::from_millis(delay);
    loop {
        if last_tick.elapsed() >= tick_rate {
            break;
        }
    }
}
