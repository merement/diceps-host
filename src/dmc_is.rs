//! The Diceps instruction sets (enums and mnemonics)
//! Mnemonics are defined as [u8] regardless of their executor
//! methods `to_string(...)` convert mnemonics to String for the host
//! methods `to_bytes(...)` convert them to bytes for internal communications
//!

/// Canonical mnemonics and instructions
// Host commands
pub const LISTEN: &[u8] = b"LISTEN";
pub const STOP: &[u8]   = b"STOP";
pub const QUIT: &[u8]   = b"QUIT";
// Communicator commands
pub const INIT: &[u8]   = b"INIT";
pub const SELECT: &[u8] = b"SELECT";
// Device/Backend commands
pub const IDENTIFY: &[u8] = b"IDFY";
pub const ATTN: &[u8] = b"ATTN";
pub const FINI: &[u8] = b"FINI";
// pub const WAIT: &[u8] = b"WAIT";
// pub const DATA: &[u8] = b"DATA";
// pub const DEND: &[u8] = b"DEND";

// stop and wait for command
// Stop,
// wait for data (start session)
// WaitData,
// DeviceIS::Stop => STOP.to_string(),
// DeviceIS::WaitData => WAIT.to_string(),

// TODO: Check the attention flow!

/// Alternative mnemonics for the command prompt
pub const IDENTIFY_STR: &[u8] = b"IDENTIFY";
pub const FINI_STR: &[u8] = b"FINISH";
pub const ATTN_STR: &[u8] = b"ATTENTION";

#[derive(Clone)]
/// Host instruction set
pub enum HostIS {
    Listen,
    Stop,
    Quit,
    // TODO: Identify,
}
// impl HostIS {
//     pub fn to_string(&self) -> String {
//         match self {
//             Self::Listen => bytes_to_string(LISTEN),
//             Self::Stop => bytes_to_string(STOP),
//         }
//     }
// }

use crate::communicator;

#[derive(Clone)]
pub enum CommIS {
    Init(communicator::serial::PortParameters), // port, baud rate, timeout
    Select(String),                             // for future implementation
}

impl CommIS {
    pub fn to_string(&self) -> String {
        match self {
            Self::Init(port_parameters) => format!(
                "{} PORT {} BAUDRATE {} TIMEOUT {}",
                bytes_to_string(INIT),
                port_parameters.port,
                port_parameters.baudrate,
                port_parameters.timeout
            ),
            Self::Select(socket) => format!("{} {}", bytes_to_string(SELECT), socket),
        }
    }
}

/// Device instruction set
#[derive(Clone)]
#[repr(u8)]
pub enum DeviceIS {
    /// request attention of the passive listener (start engaged session)
    Attention,
    /// Identify itself
    Identify,
    /// drop attention (stop engaged session)
    Finish,
    // /// designates following `usize` bytes as data
    // Data(usize),
    // /// end the data transmission session
    // DataEnd,
}

impl DeviceIS {
    /// Convert instruction to string for handling by the host
    pub fn to_string(&self) -> String {
        match self {
            DeviceIS::Identify => bytes_to_string(IDENTIFY),
            DeviceIS::Attention => bytes_to_string(ATTN),
            DeviceIS::Finish => bytes_to_string(FINI),
            // DeviceIS::Data(data) => format!("{} {data}", bytes_to_string(DATA)),
            // DeviceIS::DataEnd => bytes_to_string(DEND),
        }
    }

    /// Convert instruction to bytes for sending to the device
    pub fn to_bytes(&self) -> &[u8] {
        match self {
            DeviceIS::Identify => IDENTIFY,
            DeviceIS::Attention => ATTN,
            DeviceIS::Finish => FINI,
            // DeviceIS::Data(_) => DATA,
            // DeviceIS::DataEnd => DEND,
        }
    }
}

#[repr(u8)]
pub enum MSG {
    Ready,
    Bye,
    End,
}

pub const RDY: &[u8] = b"RDY";
pub const BYE: &[u8] = b"BYE";
pub const END: &[u8] = b"END";

impl MSG {
    pub fn to_string(&self) -> String {
        match self {
            MSG::Ready => bytes_to_string(RDY),
            MSG::Bye => bytes_to_string(BYE),
            MSG::End => bytes_to_string(END),
        }
    }

    pub fn to_bytes(&self) -> &[u8] {
        match self {
            MSG::Ready => RDY,
            MSG::Bye => BYE,
            MSG::End => END,
        }
    }
}

fn bytes_to_string(bytes: &[u8]) -> String {
    String::from_utf8(bytes.into()).unwrap()
}
