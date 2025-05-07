use std::time::{Duration, Instant};

//use super::BUFFER_SIZE;

pub enum Error {
    PortNotInitialized,
    FailedToOpenPort,
    FailedToReceiveData,
    FailedToSendData,
    FailedToAccessPort,
    DeviceError,
    PortNotActivated,
    Timeout,
}

impl Error {
    pub fn to_string(&self) -> String {
        match self {
            Self::PortNotActivated => format!("The port is not activated"),
            Self::FailedToOpenPort => format!("The port can not be opened"),
            Self::FailedToReceiveData => format!("The port is unreadable"),
            Self::FailedToSendData => format!("The data cannot be sent to the port"),
            Self::FailedToAccessPort => format!("The port is unaccessible"),
            Self::PortNotInitialized => format!("The port is not initialized"),
            Self::DeviceError => format!("Device reported error"),
            Self::Timeout => format!("Operation took too long"),
        }
    }
}

use serialport::ClearBuffer;

use super::PortParameters;

#[derive(Debug)]
pub struct Device {
    port: Box<dyn serialport::SerialPort>,
}

impl Device {
    // Methods for DeviceInterface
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

    pub fn clear_input(&mut self) {
        self.port.clear(ClearBuffer::Input).unwrap();
    }

    pub fn send(&mut self, command: &str) -> Result<(), Error> {
        match self.port.write_all(command.as_bytes()) {
            Ok(_) => Ok(()),
            Err(_) => Err(Error::FailedToSendData),
        }
    }

    pub fn is_incoming(&mut self) -> Result<bool, Error> {
        if let Ok(waiting) = self.port.bytes_to_read() {
            Ok(waiting > 0)
        } else {
            Err(Error::FailedToAccessPort)
        }
    }

    pub fn receive(&mut self) -> Result<Vec<u8>, Error> {
        if let Ok(waiting) = self.port.bytes_to_read() {
            let waiting = waiting as usize;
            let mut data = vec![0; waiting];
            if let Ok(_) = self.port.read_exact(&mut data) {
                Ok(data)
            } else {
                Err(Error::FailedToReceiveData)
            }
        } else {
            Err(Error::FailedToAccessPort)
        }
    }

    pub fn receive_waiting(&mut self, timeout: u64) -> Result<Vec<u8>, Error> {
        let last_tick = Instant::now();
        let tick_rate = Duration::from_millis(timeout);
        loop {
            if last_tick.elapsed() >= tick_rate {
                return Err(Error::Timeout);
            }
            if let Ok(waiting) = self.port.bytes_to_read() {
                let waiting = waiting as usize;
                let mut data = vec![0; waiting];
                if let Err(_) = self.port.read_exact(&mut data) {
                    return Err(Error::FailedToReceiveData);
                }
                return Ok(data);
            }
            blocking_delay(25);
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
