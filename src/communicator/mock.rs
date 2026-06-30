pub struct MockTransport {
    rx_buffer: Vec<u8>,
}

impl MockTransport {
    pub fn new() -> Self {
        MockTransport {
            rx_buffer: Vec::new(),
        }
    }
}

impl super::Transport for MockTransport {
    fn send(&mut self, data: &[u8]) -> Result<(), String> {
        if data == b"ATTN" {
            // Host sends ATTN. Device responds with remnants ending with END.
            self.rx_buffer.extend_from_slice(b"offline_simulated_remnants_END");
        } else if data == b"RDY" {
            // Host confirms attention by sending RDY. Device responds with RDY.
            self.rx_buffer.extend_from_slice(b"RDY");
        } else if data == b"IDFY" {
            // Host requests identification. Device responds with 9-byte signature.
            self.rx_buffer.extend_from_slice(b"DMC53:MOK");
        } else if data == b"FINI" {
            // Host closes session. Device responds with BYE.
            self.rx_buffer.extend_from_slice(b"BYE");
        }
        Ok(())
    }

    fn receive(&mut self) -> Result<Vec<u8>, String> {
        let res = self.rx_buffer.clone();
        self.rx_buffer.clear();
        Ok(res)
    }

    fn receive_waiting(&mut self, _timeout_ms: u64) -> Result<Vec<u8>, String> {
        let res = self.rx_buffer.clone();
        self.rx_buffer.clear();
        Ok(res)
    }

    fn is_incoming(&self) -> Result<bool, String> {
        Ok(!self.rx_buffer.is_empty())
    }

    fn clear_input(&mut self) -> Result<(), String> {
        self.rx_buffer.clear();
        Ok(())
    }
}
