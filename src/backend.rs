use crate::error::Error;
use crate::types::KeyboardModifiers;
use windows::Win32::UI::Input::KeyboardAndMouse::{self, INPUT};

pub trait Backend: Send + Sync {
    fn send_input(&self, inputs: &[INPUT]) -> Result<u32, Error>;
    fn get_key_state(&self, vk: u16) -> Option<i16>;
    fn sync_key_states(&mut self);
    fn destroy(&mut self);
}

pub struct VirtualKeyStates {
    pub modifiers: KeyboardModifiers,
}

impl VirtualKeyStates {
    pub fn new() -> Self {
        let mut vks = VirtualKeyStates {
            modifiers: KeyboardModifiers::empty(),
        };
        vks.sync_from_os();
        vks
    }

    pub fn sync_from_os(&mut self) {
        let mut m = KeyboardModifiers::empty();
        let pairs = [
            (0xA2, KeyboardModifiers::LCTRL),
            (0xA0, KeyboardModifiers::LSHIFT),
            (0xA4, KeyboardModifiers::LALT),
            (0x5B, KeyboardModifiers::LWIN),
            (0xA3, KeyboardModifiers::RCTRL),
            (0xA1, KeyboardModifiers::RSHIFT),
            (0xA5, KeyboardModifiers::RALT),
            (0x5C, KeyboardModifiers::RWIN),
        ];
        for (vk, flag) in pairs {
            unsafe {
                if KeyboardAndMouse::GetAsyncKeyState(vk as i32) < 0 {
                    m |= flag;
                }
            }
        }
        self.modifiers = m;
    }

    pub fn get_key_state(&self, vk: u16) -> Option<i16> {
        let pairs = [
            (0xA2, KeyboardModifiers::LCTRL),
            (0xA0, KeyboardModifiers::LSHIFT),
            (0xA4, KeyboardModifiers::LALT),
            (0x5B, KeyboardModifiers::LWIN),
            (0xA3, KeyboardModifiers::RCTRL),
            (0xA1, KeyboardModifiers::RSHIFT),
            (0xA5, KeyboardModifiers::RALT),
            (0x5C, KeyboardModifiers::RWIN),
        ];
        for (vk_mod, flag) in pairs {
            if vk == vk_mod {
                return Some(if self.modifiers.contains(flag) { -32768 } else { 0 });
            }
        }
        None
    }
}
