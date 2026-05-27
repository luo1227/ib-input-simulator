use crate::backend::{Backend, VirtualKeyStates};
use crate::device;
use crate::error::Error;
use crate::usb;
use std::sync::Mutex;
use windows::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Storage::FileSystem::{CreateFileW, OPEN_EXISTING, FILE_SHARE_MODE, FILE_ATTRIBUTE_NORMAL};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_MOUSE, INPUT_KEYBOARD};

struct SendableHandle(HANDLE);
unsafe impl Send for SendableHandle {}
unsafe impl Sync for SendableHandle {}

#[repr(C, packed)]
struct LogitechMouseReport {
    report_id: u8,
    button_flags: u8,
    x: i8,
    y: i8,
    wheel: u8,
}

#[repr(C, packed)]
struct LogitechKeyboardReport {
    report_id: u8,
    modifiers: u8,
    keys: [u8; 6],
}

#[repr(C, packed)]
struct LogitechGHubNewMouseReport {
    report_id: u8,
    button_flags: u8,
    x: i16,
    y: i16,
    wheel: u8,
}

pub struct LogitechBackend {
    vks: Mutex<VirtualKeyStates>,
    mouse_device: Mutex<SendableHandle>,
    keyboard_device: Mutex<SendableHandle>,
    ghub_new: bool,
    keys: Mutex<[u8; 6]>,
}

impl LogitechBackend {
    pub fn new(ghub_new: bool) -> Result<Self, Error> {
        let mouse_path = device::find_device(r"\Device\LogitechMouse")
            .map_err(|_| Error::DeviceNotFound)?;
        let keyboard_path = device::find_device(r"\Device\LogitechKeyboard")
            .map_err(|_| Error::DeviceNotFound)?;

        let mouse_device = open_device(&mouse_path)?;
        let keyboard_device = open_device(&keyboard_path)?;

        Ok(LogitechBackend {
            vks: Mutex::new(VirtualKeyStates::new()),
            mouse_device: Mutex::new(SendableHandle(mouse_device)),
            keyboard_device: Mutex::new(SendableHandle(keyboard_device)),
            ghub_new,
            keys: Mutex::new([0u8; 6]),
        })
    }
}

fn open_device(path: &str) -> Result<HANDLE, Error> {
    let path_wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let handle = unsafe {
        CreateFileW(
            windows::core::PCWSTR(path_wide.as_ptr()),
            (windows::Win32::Foundation::GENERIC_READ | windows::Win32::Foundation::GENERIC_WRITE).0 as u32,
            FILE_SHARE_MODE(0),
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            HANDLE::default(),
        )
    };
    match handle {
        Ok(h) if h != INVALID_HANDLE_VALUE => Ok(h),
        _ => Err(Error::DeviceOpenFailed),
    }
}

fn compute_modifiers(keys: &[u8; 6]) -> u8 {
    let left_control = 0x01;
    let left_shift = 0x02;
    let left_alt = 0x04;
    let left_gui = 0x08;
    let right_control = 0x10;
    let right_shift = 0x20;
    let right_alt = 0x40;
    let right_gui = 0x80;

    let mut modifiers = 0u8;
    for &key in keys {
        if key == 0xE0 { modifiers |= left_control; }
        if key == 0xE1 { modifiers |= left_shift; }
        if key == 0xE2 { modifiers |= left_alt; }
        if key == 0xE3 { modifiers |= left_gui; }
        if key == 0xE4 { modifiers |= right_control; }
        if key == 0xE5 { modifiers |= right_shift; }
        if key == 0xE6 { modifiers |= right_alt; }
        if key == 0xE7 { modifiers |= right_gui; }
    }
    modifiers
}

impl Backend for LogitechBackend {
    fn send_input(&self, inputs: &[INPUT]) -> Result<u32, Error> {
        let mut sent = 0u32;
        for input in inputs {
            unsafe {
                if input.r#type == INPUT_MOUSE {
                    let mouse = &input.Anonymous.mi;
                    let mouse_device = self.mouse_device.lock().unwrap();
                    if mouse_device.0 == INVALID_HANDLE_VALUE { continue; }

                    if self.ghub_new {
                        let mut report = LogitechGHubNewMouseReport {
                            report_id: 0x01,
                            button_flags: mouse.dwFlags.0 as u8,
                            x: mouse.dx as i16,
                            y: mouse.dy as i16,
                            wheel: (mouse.mouseData >> 16) as u8,
                        };
                        send_hid_report(mouse_device.0, 0x2A2010, &mut report as *mut _ as *mut std::ffi::c_void, std::mem::size_of::<LogitechGHubNewMouseReport>())?;
                    } else {
                        let mut report = LogitechMouseReport {
                            report_id: 0x01,
                            button_flags: mouse.dwFlags.0 as u8,
                            x: mouse.dx as i8,
                            y: mouse.dy as i8,
                            wheel: (mouse.mouseData >> 16) as u8,
                        };
                        send_hid_report(mouse_device.0, 0x2A2010, &mut report as *mut _ as *mut std::ffi::c_void, std::mem::size_of::<LogitechMouseReport>())?;
                    }
                    sent += 1;
                } else if input.r#type == INPUT_KEYBOARD {
                    let kb = &input.Anonymous.ki;
                    let keyboard_device = self.keyboard_device.lock().unwrap();
                    if keyboard_device.0 == INVALID_HANDLE_VALUE { continue; }

                    let usage = usb::keyboard_vk_to_usage(kb.wVk.0 as u16);
                    if usage == 0 { continue; }

                    let is_key_down = kb.dwFlags.0 & 0x01 == 0;
                    let mut keys = self.keys.lock().unwrap();

                    if is_key_down {
                        if let Some(slot) = keys.iter().position(|&k| k == 0) {
                            keys[slot] = usage;
                        }
                    } else {
                        if let Some(pos) = keys.iter().position(|&k| k == usage) {
                            keys[pos] = 0;
                        }
                    }

                    let modifiers = compute_modifiers(&keys);
                    let report = LogitechKeyboardReport {
                        report_id: 0x02,
                        modifiers,
                        keys: *keys,
                    };
                    send_hid_report(keyboard_device.0, 0x2A200C, &report as *const _ as *mut std::ffi::c_void, std::mem::size_of::<LogitechKeyboardReport>())?;
                    sent += 1;
                }
            }
        }
        Ok(sent)
    }

    fn get_key_state(&self, vk: u16) -> Option<i16> {
        self.vks.lock().unwrap().get_key_state(vk)
    }

    fn sync_key_states(&mut self) {
        self.vks.lock().unwrap().sync_from_os();
    }

    fn destroy(&mut self) {
        unsafe {
            let mouse = self.mouse_device.lock().unwrap();
            if mouse.0 != INVALID_HANDLE_VALUE {
                let _ = windows::Win32::Foundation::CloseHandle(mouse.0);
            }
            let keyboard = self.keyboard_device.lock().unwrap();
            if keyboard.0 != INVALID_HANDLE_VALUE {
                let _ = windows::Win32::Foundation::CloseHandle(keyboard.0);
            }
        }
    }
}

unsafe fn send_hid_report(device: HANDLE, ioctl_code: u32, buffer: *mut std::ffi::c_void, size: usize) -> Result<(), Error> {
    let mut returned = 0u32;
    let result = DeviceIoControl(
        device,
        ioctl_code,
        Some(buffer),
        size as u32,
        None,
        0,
        Some(&mut returned),
        None,
    );
    if result.is_err() {
        Err(Error::IoError("DeviceIoControl failed for HID report".into()))
    } else {
        Ok(())
    }
}