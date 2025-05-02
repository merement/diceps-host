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
}

impl IS {
    pub fn to_string(&self) -> String {
        match self {
            IS::Stop => "STOP".to_string(),
            IS::Identity => "IDFY".to_string(),
            IS::WaitData => "WAIT".to_string(),
            IS::Data(data) => format!("DATA {data}"),
            IS::DataEnd => "END".to_string(),
            IS::Attention => "ATTN".to_string(),
        }
    }
}
