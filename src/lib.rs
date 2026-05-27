pub mod error;
pub mod types;

mod backend;
mod dd;
mod device;
mod logitech;
mod mou_class;
mod razer;
mod send_input;
mod usb;

pub use error::Error;
pub use types::*;
pub use backend::Backend;
pub use usb::keyboard_vk_to_usage;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_MOUSE, INPUT_KEYBOARD,
    MOUSEINPUT, KEYBDINPUT,
    MOUSEEVENTF_MOVE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_WHEEL,
    KEYEVENTF_KEYUP,
};

pub struct InputSimulator {
    backend: Box<dyn Backend>,
}

impl InputSimulator {
    pub fn new(send_type: SendType) -> Result<Self, Error> {
        let backend: Box<dyn Backend> = match send_type {
            SendType::SendInput => Box::new(send_input::SendInputBackend::new()?),
            SendType::DD => Box::new(dd::DDBackend::new()?),
            SendType::Logitech => Box::new(logitech::LogitechBackend::new(false)?),
            SendType::LogitechGHubNew => Box::new(logitech::LogitechBackend::new(true)?),
            SendType::Razer => Box::new(razer::RazerBackend::new()?),
            SendType::MouClassInputInjection => Box::new(mou_class::MouClassBackend::new()?),
            SendType::AnyDriver => {
                let mut last_err = Error::DeviceNotFound;
                for st in SendType::any_driver_fallback() {
                    match InputSimulator::new(*st) {
                        Ok(sim) => return Ok(sim),
                        Err(e) => last_err = e,
                    }
                }
                return Err(last_err);
            }
        };
        Ok(InputSimulator { backend })
    }

    pub fn send_input(&self, inputs: &[INPUT]) -> Result<u32, Error> {
        self.backend.send_input(inputs)
    }

    pub fn mouse_move(&self, x: u32, y: u32, mode: MoveMode) -> Result<(), Error> {
        let (flags, dx, dy) = match mode {
            MoveMode::Absolute => (
                windows::Win32::UI::Input::KeyboardAndMouse::MOUSE_EVENT_FLAGS(MOUSEEVENTF_MOVE.0 as u32 | MOUSEEVENTF_ABSOLUTE.0 as u32),
                x as i32,
                y as i32,
            ),
            MoveMode::Relative => (
                windows::Win32::UI::Input::KeyboardAndMouse::MOUSE_EVENT_FLAGS(MOUSEEVENTF_MOVE.0 as u32),
                x as i32,
                y as i32,
            ),
        };
        let mi = MOUSEINPUT {
            dx,
            dy,
            mouseData: 0,
            dwFlags: flags,
            time: 0,
            dwExtraInfo: 0,
        };
        let input = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 { mi },
        };
        self.backend.send_input(&[input])?;
        Ok(())
    }

    pub fn mouse_click(&self, button: MouseButton) -> Result<(), Error> {
        let down_flag = button.down_flag();
        let up_flag = button.up_flag();
        let mi_down = MOUSEINPUT {
            dx: 0, dy: 0, mouseData: 0,
            dwFlags: windows::Win32::UI::Input::KeyboardAndMouse::MOUSE_EVENT_FLAGS(down_flag.bits()),
            time: 0, dwExtraInfo: 0,
        };
        let mi_up = MOUSEINPUT {
            dx: 0, dy: 0, mouseData: 0,
            dwFlags: windows::Win32::UI::Input::KeyboardAndMouse::MOUSE_EVENT_FLAGS(up_flag.bits()),
            time: 0, dwExtraInfo: 0,
        };
        let inputs = [
            INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: mi_down } },
            INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: mi_up } },
        ];
        self.backend.send_input(&inputs)?;
        Ok(())
    }

    pub fn mouse_wheel(&self, movement: i32) -> Result<(), Error> {
        let mi = MOUSEINPUT {
            dx: 0, dy: 0,
            mouseData: (movement as u32) << 16,
            dwFlags: windows::Win32::UI::Input::KeyboardAndMouse::MOUSE_EVENT_FLAGS(MOUSEEVENTF_WHEEL.0 as u32),
            time: 0, dwExtraInfo: 0,
        };
        let input = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 { mi },
        };
        self.backend.send_input(&[input])?;
        Ok(())
    }

    pub fn key_down(&self, vk: u16) -> Result<(), Error> {
        let ki = KEYBDINPUT {
            wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(vk),
            wScan: 0,
            dwFlags: windows::Win32::UI::Input::KeyboardAndMouse::KEYBD_EVENT_FLAGS(0),
            time: 0,
            dwExtraInfo: 0,
        };
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki },
        };
        self.backend.send_input(&[input])?;
        Ok(())
    }

    pub fn key_up(&self, vk: u16) -> Result<(), Error> {
        let ki = KEYBDINPUT {
            wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(vk),
            wScan: 0,
            dwFlags: windows::Win32::UI::Input::KeyboardAndMouse::KEYBD_EVENT_FLAGS(KEYEVENTF_KEYUP.0 as u32),
            time: 0,
            dwExtraInfo: 0,
        };
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki },
        };
        self.backend.send_input(&[input])?;
        Ok(())
    }

    pub fn key_click(&self, vk: u16, modifiers: KeyboardModifiers) -> Result<(), Error> {
        for &mod_flag in &KeyboardModifiers::ALL {
            if modifiers.contains(mod_flag) {
                if let Some(mod_vk) = mod_flag.to_vk() {
                    self.key_down(mod_vk)?;
                }
            }
        }
        self.key_down(vk)?;
        self.key_up(vk)?;
        for &mod_flag in &KeyboardModifiers::REVERSE {
            if modifiers.contains(mod_flag) {
                if let Some(mod_vk) = mod_flag.to_vk() {
                    self.key_up(mod_vk)?;
                }
            }
        }
        Ok(())
    }
}

impl Drop for InputSimulator {
    fn drop(&mut self) {
        self.backend.destroy();
    }
}
