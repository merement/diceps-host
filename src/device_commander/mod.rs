//const BUFFER_SIZE: usize = 1024;

pub const DEFAULT_PORT: &str = "/dev/ttyACM0";
pub const DEFAULT_BAUDRATE: u32 = 115200;
pub const DEFAULT_TIMEOUT: u64 = 100; // Read timeout

mod device;
use crate::Message;
use crate::dmc_is;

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

impl device::Error {
    pub fn to_string(&self) -> String {
        match self {
            device::Error::FailedToOpenPort => format!("The port can not be opened"),
            device::Error::FailedToReceiveData => format!("The port is unreadable"),
            device::Error::FailedToSendData => format!("The data cannot be sent to the port"),
            device::Error::FailedToAccessPort => format!("The port is unaccessible"),
            device::Error::PortNotInitialized => format!("The port is not initialized"),
        }
    }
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

    pub fn process_identify(&mut self) -> std::result::Result<Message, String> {
        match self.instance {
            Some(ref mut instance) => {
                instance.clear_input();
                match instance.send(&dmc_is::IS::Identity.to_string()) {
                    Ok(_) => {}
                    Err(err) => return Err(err.to_string()),
                }
            }
            None => return Err(device::Error::PortNotInitialized.to_string()),
        }
        match self.receive() {
            Err(err) => Err(err),
            Ok(mut msg) => {
                msg.tx = dmc_is::IS::Identity.to_string();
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
            Err(device::Error::PortNotInitialized.to_string())
        }
    }
}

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
