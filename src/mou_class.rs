use crate::backend::Backend;
use crate::error::Error;
use std::sync::Mutex;
use windows::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Storage::FileSystem::{CreateFileW, OPEN_EXISTING, FILE_SHARE_MODE, FILE_ATTRIBUTE_NORMAL};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_MOUSE};

const IOCTL_MOUSE_ABSOLUTE: u32 = 0x9A4020C4;
const IOCTL_MOUSE_RELATIVE: u32 = 0x9A4020C8;
const IOCTL_MOUSE_BUTTON: u32 = 0x9A4020CC;

struct SendableHandle(HANDLE);
unsafe impl Send for SendableHandle {}
unsafe impl Sync for SendableHandle {}

#[repr(C, packed)]
struct MouClassAbsoluteInput {
    x: u32,
    y: u32,
    screen_width: u32,
    screen_height: u32,
}

#[repr(C, packed)]
struct MouClassRelativeInput {
    x: i32,
    y: i32,
}

#[repr(C, packed)]
struct MouClassButtonInput {
    button_flags: u32,
    button_data: u32,
}

pub struct MouClassBackend {
    device: Mutex<SendableHandle>,
}

impl MouClassBackend {
    pub fn new() -> Result<Self, Error> {
        let handle = unsafe {
            CreateFileW(
                windows::core::w!("\\\\.\\MouClassInputInjection"),
                (windows::Win32::Foundation::GENERIC_WRITE | windows::Win32::Foundation::GENERIC_READ).0 as u32,
                FILE_SHARE_MODE(0),
                None,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                HANDLE::default(),
            )
        };
        match handle {
            Ok(h) if h != INVALID_HANDLE_VALUE => {
                Ok(MouClassBackend {
                    device: Mutex::new(SendableHandle(h)),
                })
            }
            _ => Err(Error::DeviceOpenFailed),
        }
    }
}

impl Backend for MouClassBackend {
    fn send_input(&self, inputs: &[INPUT]) -> Result<u32, Error> {
        let device = self.device.lock().unwrap();
        if device.0 == INVALID_HANDLE_VALUE {
            return Err(Error::DeviceNotFound);
        }
        
        for input in inputs {
            unsafe {
                if input.r#type != INPUT_MOUSE {
                    continue;
                }
                let mouse = &input.Anonymous.mi;
                let flags = mouse.dwFlags.0;

                if flags & 0x0001 != 0 {
                    if flags & 0x8000 != 0 {
                        let inp = MouClassAbsoluteInput {
                            x: mouse.dx as u32,
                            y: mouse.dy as u32,
                            screen_width: 65536,
                            screen_height: 65536,
                        };
                        send_ioctl(device.0, IOCTL_MOUSE_ABSOLUTE, &inp)?;
                    } else {
                        let inp = MouClassRelativeInput {
                            x: mouse.dx,
                            y: mouse.dy,
                        };
                        send_ioctl(device.0, IOCTL_MOUSE_RELATIVE, &inp)?;
                    }
                }

                let button_flags = flags & 0x07FE;
                if button_flags != 0 {
                    let inp = MouClassButtonInput {
                        button_flags,
                        button_data: mouse.mouseData,
                    };
                    send_ioctl(device.0, IOCTL_MOUSE_BUTTON, &inp)?;
                }
            }
        }
        Ok(inputs.len() as u32)
    }

    fn get_key_state(&self, _vk: u16) -> Option<i16> {
        None
    }

    fn sync_key_states(&mut self) {}

    fn destroy(&mut self) {
        let device = self.device.lock().unwrap();
        if device.0 != INVALID_HANDLE_VALUE {
            unsafe { let _ = windows::Win32::Foundation::CloseHandle(device.0); }
        }
    }
}

unsafe fn send_ioctl(device: HANDLE, code: u32, inp: &impl Sized) -> Result<(), Error> {
    let mut returned = 0u32;
    let result = DeviceIoControl(
        device,
        code,
        Some(inp as *const _ as *const std::ffi::c_void),
        std::mem::size_of_val(inp) as u32,
        None,
        0,
        Some(&mut returned),
        None,
    );
    if result.is_err() {
        Err(Error::IoError("MouClass DeviceIoControl failed".into()))
    } else {
        Ok(())
    }
}
