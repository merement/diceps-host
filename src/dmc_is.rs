//! The Diceps instruction set (enum and mnemonics)
//! Mnemonics (method `to_string`) are represented as strings
//! and therefore require `std`
//!

#[repr(u8)]
pub enum IS {
    Stop,        // stop and wait for command
    Identity,    // identify itself
    WaitData,    // wait for data (start session)
    Data(usize), // next block of `usize` bytes is data
    DataEnd,     // end of data (end session)
    Attention,   // request attention of the passive listener
    Finish,
}

pub const STOP: &str = "STOP";
pub const IDENTITY: &str = "IDFY";
pub const WAIT: &str = "WAIT";
pub const DATA: &str = "DATA";
pub const DEND: &str = "DEND";
pub const ATTN: &str = "ATTN";
pub const FINI: &str = "FINI";

impl IS {
    pub fn to_string(&self) -> String {
        match self {
            IS::Stop => STOP.to_string(),
            IS::Identity => IDENTITY.to_string(),
            IS::WaitData => WAIT.to_string(),
            IS::Data(data) => format!("{} {data}", DATA),
            IS::DataEnd => DEND.to_string(),
            IS::Attention => ATTN.to_string(),
            IS::Finish => FINI.to_string(),
        }
    }
}

#[repr(u8)]
pub enum MSG {
    Ready,
    Bye,
    End,
}

pub const RDY: &str = "RDY";
pub const BYE: &str = "BYE";
pub const END: &str = "END";

impl MSG {
    pub fn to_string(&self) -> String {
        match self {
            MSG::Ready => RDY.to_string(),
            MSG::Bye => BYE.to_string(),
            MSG::End => END.to_string(),
        }
    }
}
