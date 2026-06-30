 use std::fmt;
use std::time::{Duration, Instant};

pub const DEFAULT_PORT: &str = "/dev/ttyACM0";
pub const DEFAULT_BAUDRATE: u32 = 115200;
pub const DEFAULT_TIMEOUT: u64 = 100; // Read timeout

#[derive(Debug, Default, Clone)]
pub struct PortParameters {
    pub port: String,
    pub timeout: u64,
    pub baudrate: u32,
}

impl PortParameters {
    pub fn new() -> Self {
        PortParameters {
            port: DEFAULT_PORT.to_string(),
            timeout: DEFAULT_TIMEOUT,
            baudrate: DEFAULT_BAUDRATE,
        }
    }

    pub fn port(&self, port: &str) -> Self {
        Self {
            port: port.to_string(),
            ..*self
        }
    }

    pub fn timeout(&self, timeout: u64) -> Self {
        Self {
            timeout,
            port: self.port.to_owned(),
            ..*self
        }
    }

    pub fn baudrate(&self, baudrate: u32) -> Self {
        Self {
            baudrate,
            port: self.port.to_owned(),
            ..*self
        }
    }
}

pub enum Error {
    //InvalidCommand,
    PortNotInitialized,
    FailedToOpenPort,
    FailedToReceiveData,
    FailedToSendData,
    FailedToAccessPort,
    //DeviceError,
    PortNotActivated,
    Timeout,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let description = match self {
            Self::PortNotActivated => "The port could not be activated",
            Self::FailedToOpenPort => "The port can not be opened",
            Self::FailedToReceiveData => "The port is unreadable",
            Self::FailedToSendData => "The data cannot be sent to the port",
            Self::FailedToAccessPort => "The port is unaccessible",
            Self::PortNotInitialized => "The port is not initialized",
            Self::Timeout => "Timeout waiting for response",
            //Self::InvalidCommand => "Invalid or nonimplemented command",
            //Self::DeviceError => "Device reported error",
        };
        write!(f, "{description}")
    }
}

use serialport::ClearBuffer;

#[derive(Debug)]
pub struct Device {
    port: Box<dyn serialport::SerialPort>,
}

impl Device {
    pub fn new(parameters: &PortParameters) -> Result<Self, Error> {
        if let Ok(port) = serialport::new(&parameters.port, parameters.baudrate)
            .timeout(Duration::from_millis(parameters.timeout)) // Read timeout
            .open()
        {
            Ok(Device { port })
        } else {
            Err(Error::FailedToOpenPort)
        }
    }
}

impl super::Transport for Device {
    fn send(&mut self, command: &[u8]) -> Result<(), String> {
        match self.port.write_all(command) {
            Ok(_) => Ok(()),
            Err(err) => Err(err.to_string()),
        }
    }

    fn receive(&mut self) -> Result<Vec<u8>, String> {
        if let Ok(waiting) = self.port.bytes_to_read() {
            let waiting = waiting as usize;
            let mut data = vec![0; waiting];
            if let Ok(_) = self.port.read_exact(&mut data) {
                Ok(data)
            } else {
                Err(Error::FailedToReceiveData.to_string())
            }
        } else {
            Err(Error::FailedToAccessPort.to_string())
        }
    }

    fn is_incoming(&self) -> Result<bool, String> {
        if let Ok(waiting) = self.port.bytes_to_read() {
            Ok(waiting > 0)
        } else {
            Err(Error::FailedToAccessPort.to_string())
        }
    }

    fn receive_waiting(&mut self, timeout: u64) -> Result<Vec<u8>, String> {
        let last_tick = Instant::now();
        let tick_rate = Duration::from_millis(timeout);
        loop {
            if last_tick.elapsed() >= tick_rate {
                return Err(Error::Timeout.to_string());
            }
            if let Ok(waiting) = self.port.bytes_to_read() {
                if waiting > 0 {
                    let waiting = waiting as usize;
                    let mut data = vec![0; waiting];
                    if let Err(_) = self.port.read_exact(&mut data) {
                        return Err(Error::FailedToReceiveData.to_string());
                    }
                    return Ok(data);
                }
            }
            blocking_delay(25);
        }
    }

    fn clear_input(&mut self) -> Result<(), String> {
        match self.port.clear(ClearBuffer::Input) {
            Ok(_) => Ok(()),
            Err(err) => Err(err.to_string()),
        }
    }
}

fn blocking_delay(delay: u64) {
    std::thread::sleep(Duration::from_millis(delay));
}
