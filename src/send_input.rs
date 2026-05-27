use crate::backend::Backend;
use crate::error::Error;
use windows::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT};

pub struct SendInputBackend;

impl SendInputBackend {
    pub fn new() -> Result<Self, Error> {
        Ok(SendInputBackend)
    }
}

impl Backend for SendInputBackend {
    fn send_input(&self, inputs: &[INPUT]) -> Result<u32, Error> {
        if inputs.is_empty() {
            return Ok(0);
        }
        let sent = unsafe {
            SendInput(
                inputs,
                std::mem::size_of::<INPUT>() as i32,
            )
        };
        if sent == 0 {
            Err(Error::IoError("SendInput returned 0".to_string()))
        } else {
            Ok(sent)
        }
    }

    fn get_key_state(&self, _vk: u16) -> Option<i16> {
        None
    }

    fn sync_key_states(&mut self) {}

    fn destroy(&mut self) {}
}