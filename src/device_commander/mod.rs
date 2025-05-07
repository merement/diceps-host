use std::time::{Duration, Instant};

pub const DEFAULT_PORT: &str = "/dev/ttyACM0";
pub const DEFAULT_BAUDRATE: u32 = 115200;
pub const DEFAULT_TIMEOUT: u64 = 100; // Read timeout

// len("DMC53:" + b"000") = 9
pub const SIGNATURE_LENGTH: usize = 9;

const MAX_ATTEMPTS: usize = 10;

mod device;
use crate::Message;
use crate::dmc_is;

/// Origin and the type of error
enum ErrorKind {
    /// Device-related error (not initialized, not ready ...)
    Device,
    /// Command-related error (invalid command, invalid arguments ...)
    CommandForm,
    /// Error due to execution on the terminal device
    CommandDevice,
}

#[derive(Debug, Default)]
struct PortParameters {
    port: String,
    timeout: u64,
    baudrate: u32,
}

#[derive(Debug, Default)]
pub struct DeviceCommander {
    parameters: PortParameters,
    instance: Option<device::Device>,
    id: String,
}

impl DeviceCommander {
    pub fn new() -> Self {
        DeviceCommander {
            parameters: PortParameters {
                port: DEFAULT_PORT.to_string(),
                timeout: DEFAULT_TIMEOUT,
                baudrate: DEFAULT_BAUDRATE,
            },
            instance: None,
            id: "".to_string(),
        }
    }

    pub fn get_id(&self) -> &str {
        if self.id.len() > 0 { &self.id } else { "**** " }
    }

    pub fn is_incoming(&mut self) -> Result<bool, String> {
        match self.instance {
            Some(ref mut instance) => match instance.is_incoming() {
                Ok(is_incoming) => Ok(is_incoming),
                Err(err) => Err(err.to_string()),
            },
            None => Err(device::Error::PortNotInitialized.to_string()),
        }
    }

    pub fn receive(&mut self) -> Result<Message, String> {
        match self.instance {
            Some(ref mut instance) => match instance.receive() {
                Ok(data) => Ok(Message::from_rx(String::from_utf8(data).unwrap())),
                Err(err) => Err(err.to_string()),
            },
            None => Err(device::Error::PortNotInitialized.to_string()),
        }
    }

    pub fn send(&mut self, command: &str) -> Result<(), String> {
        match self.instance {
            Some(ref mut instance) => match instance.send(command) {
                Ok(_) => Ok(()),
                Err(err) => return Err(err.to_string()),
            },
            None => return Err(device::Error::PortNotInitialized.to_string()),
        }
    }

    pub fn initiate_attn(&mut self) -> Result<Message, String> {
        if self.instance.is_none() {
            return Err(device::Error::PortNotInitialized.to_string());
        }
        let ref mut instance = self.instance.as_mut().unwrap();
        instance.clear_input();

        let cmd_str = dmc_is::IS::Attention.to_string();
        if let Err(err) = instance.send(&cmd_str) {
            return Err(err.to_string());
        }
        blocking_delay(50);
        let mut count = 0;

        // collect the last pieces together with finalizing END
        loop {
            count += 1;
            if count > MAX_ATTEMPTS {
                return Err("Timeout waiting for response".to_string());
            }
            match instance.is_incoming() {
                Err(err) => return Err(err.to_string()),
                Ok(false) => {
                    blocking_delay(50);
                    continue;
                }
                Ok(true) => break,
            }
        }

        match instance.receive() {
            Err(err) => return Err(err.to_string()),
            Ok(data) => {
                return Ok(Message {
                    tx: cmd_str.clone(),
                    rx: String::from_utf8(data).unwrap(),
                    log: "".to_string(),
                    err: "".to_string(),
                });
            }
        }
    }

    // TODO:
    // 1. consider collecting into a single function
    // 2. Refactor the communication stack to Vec<Message>
    // 3. Replace hard-coded waits by commiting loops
    pub fn confirm_attn(&mut self) -> Result<Message, String> {
        if self.instance.is_none() {
            return Err(device::Error::PortNotInitialized.to_string());
        }
        let ref mut instance = self.instance.as_mut().unwrap();

        let cmd_str = dmc_is::MSG::Ready.to_string();
        match instance.send(&cmd_str) {
            Err(err) => Err(err.to_string()),
            Ok(_) => Ok(Message {
                tx: cmd_str,
                rx: "".to_string(),
                log: "".to_string(),
                err: "".to_string(),
            }),
        }
    }

    pub fn finalize_attn(&mut self) -> Result<Message, String> {
        if self.instance.is_none() {
            return Err(device::Error::PortNotInitialized.to_string());
        }
        let ref mut instance = self.instance.as_mut().unwrap();
        blocking_delay(50);

        match instance.receive_waiting(1500) {
            Err(err) => Err(err.to_string()),
            Ok(data) => Ok(Message {
                tx: "".to_string(),
                rx: String::from_utf8(data).unwrap(),
                log: "".to_string(),
                err: "".to_string(),
            }),
        }
    }

    pub fn process_identify(&mut self) -> std::result::Result<Message, String> {
        let cmd_str = dmc_is::IS::Identity.to_string();
        if self.instance.is_none() {
            return Err(device::Error::PortNotInitialized.to_string());
        }
        let ref mut instance = self.instance.as_mut().unwrap();
        if let Err(err) = instance.send(&cmd_str) {
            return Err(err.to_string());
        }
        blocking_delay(50);

        let mut log_msg = "".to_string();
        match self.receive() {
            Err(err) => Err(err),
            Ok(mut msg) => {
                if msg.rx.len() != SIGNATURE_LENGTH {
                    log_msg = format!(
                        "First signature '{}' (len = {}) is unrecognizable. ",
                        msg.rx.clone(),
                        msg.rx.len()
                    );
                }
                self.id = msg.rx.clone();
                msg.log = log_msg;
                msg.tx = cmd_str;
                Ok(msg)
            }
        }
    }

    pub fn process_finish(&mut self) -> std::result::Result<Message, String> {
        match self.instance {
            Some(ref mut instance) => match instance.send(&dmc_is::IS::Finish.to_string()) {
                Ok(_) => {}
                Err(err) => return Err(err.to_string()),
            },
            None => return Err(device::Error::PortNotInitialized.to_string()),
        }
        let last_tick = Instant::now();
        let tick_rate = Duration::from_millis(150);
        loop {
            if last_tick.elapsed() >= tick_rate {
                break;
            }
        }

        match self.receive() {
            Err(err) => Err(err),
            Ok(mut msg) => {
                msg.tx = dmc_is::IS::Finish.to_string();
                Ok(msg)
            }
        }
    }

    pub fn process_init(&mut self, tokens: &[&str]) -> Result<Message, String> {
        let (port, baudrate, timeout) = {
            if tokens.len() == 0 {
                (DEFAULT_PORT.to_string(), DEFAULT_BAUDRATE, DEFAULT_TIMEOUT)
            } else {
                extract_init_params(tokens)
            }
        };

        self.parameters = PortParameters {
            port,
            baudrate,
            timeout,
        };

        if let Ok(instance) = device::Device::new(&self.parameters) {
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
            Err(device::Error::PortNotActivated.to_string())
        }
    }
}

// TODO: implement full parsing of
// init port aaa baudrate bbb timeout ccc
fn extract_init_params(tokens: &[&str]) -> (String, u32, u64) {
    match tokens[0] {
        "PORT" => {
            let port = tokens[1];
            (port.to_string(), DEFAULT_BAUDRATE, DEFAULT_TIMEOUT)
        }
        // let baudrate = tokens[2].parse().unwrap_or(DEFAULT_BAUDRATE);
        // let timeout = tokens[3].parse().unwrap_or(DEFAULT_TIMEOUT);
        _ => (DEFAULT_PORT.to_string(), DEFAULT_BAUDRATE, DEFAULT_TIMEOUT),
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
