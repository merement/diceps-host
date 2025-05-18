//! The Diceps instruction sets (enums and mnemonics)
//! Mnemonics are defined as [u8] regardless of their executor
//! methods `to_string(...)` convert mnemonics to String for the host
//! methods `to_bytes(...)` convert them to bytes for internal communications
//! 

/// Mnemonics and instructions
pub const LISTEN: &[u8] = b"LISTEN";
pub const STOP: &[u8] = b"STOP";
pub const IDENTIFY: &[u8]  = b"IDFY";
pub const WAIT: &[u8]  = b"WAIT";
pub const DATA: &[u8]  = b"DATA";
pub const DEND: &[u8]  = b"DEND";
pub const ATTN: &[u8]  = b"ATTN";
pub const FINI: &[u8]  = b"FINI";
pub const INIT: &[u8]  = b"INIT";

#[derive(Clone)]
/// Host instruction set
pub enum HostIS {
    Listen,
    Stop,
}

impl HostIS {
    pub fn to_string(&self) -> String {
        match self {
            Self::Listen => bytes_to_string(LISTEN),
            Self::Stop => bytes_to_string(STOP),
        }
        
    }
}

#[derive(Clone)]
pub enum CommIS {
    Init(String, u32, u64), // port, baud rate, timeout
    StartAttention,
    ConfirmAttention,
    FinalizeAttention,
}

impl CommIS {
    pub fn to_string(&self) -> String {
        match self { 
            Self::Init(port, rate, timeout) => 
                format!("{} PORT {} BAUDRATE {} TIMEOUT {}", 
                        bytes_to_string(INIT), port, rate, timeout),
            Self::StartAttention => "Attention handshake initiated".to_string(),
            Self::ConfirmAttention => "Confirm commitment".to_string(),
            Self::FinalizeAttention => "Finalizing attention handshake".to_string(),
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
    /// designates following `usize` bytes as data
    Data(usize),
    /// end the data transmission session
    DataEnd,
    /// drop attention (stop engaged session)
    Finish,
}


impl DeviceIS {
    /// Convert instruction to string for handling by the host
    pub fn to_string(&self) -> String {
        match self {
            DeviceIS::Identify => bytes_to_string(IDENTIFY),
            DeviceIS::Data(data) => format!("{} {data}", bytes_to_string(DATA)),
            DeviceIS::DataEnd => bytes_to_string(DEND),
            DeviceIS::Attention => bytes_to_string(ATTN),
            DeviceIS::Finish => bytes_to_string(FINI),
        }
    }
    
    /// Convert instruction to bytes for sending to the device
    pub fn to_bytes(&self) -> &[u8] {
        match self {
            DeviceIS::Identify => IDENTIFY,
            DeviceIS::Data(_) => DATA,
            DeviceIS::DataEnd => DEND,
            DeviceIS::Attention => ATTN,
            DeviceIS::Finish => FINI,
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

}

fn bytes_to_string(bytes: &[u8]) -> String {
    String::from_utf8(bytes.into()).unwrap()
}

// stop and wait for command
// Stop,
// wait for data (start session)
// WaitData,
// DeviceIS::Stop => STOP.to_string(),
// DeviceIS::WaitData => WAIT.to_string(),
