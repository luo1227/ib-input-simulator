use crate::backend::{Backend, VirtualKeyStates};
use crate::device;
use crate::error::Error;
use crate::usb;
use std::sync::Mutex;
use windows::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Storage::FileSystem::{CreateFileW, OPEN_EXISTING, FILE_SHARE_MODE, FILE_ATTRIBUTE_NORMAL};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_MOUSE, INPUT_KEYBOARD};

const IOCTL_RZCONTROL: u32 = 0x88883020;

const KEY_MAKE: u16 = 0x0000;
const KEY_BREAK: u16 = 0x0001;
const KEY_E0: u16 = 0x0002;

struct SendableHandle(HANDLE);
unsafe impl Send for SendableHandle {}
unsafe impl Sync for SendableHandle {}

#[repr(C, packed)]
struct RazerControl {
    unk1: u32,
    type_: u32,
    data: [u8; 24],
}

impl RazerControl {
    fn mouse() -> Self {
        RazerControl {
            unk1: 0,
            type_: 2,
            data: [0u8; 24],
        }
    }

    fn keyboard() -> Self {
        RazerControl {
            unk1: 0,
            type_: 1,
            data: [0u8; 24],
        }
    }
}

fn vk_to_razer_keycode(vk: u16) -> Option<i16> {
    let usage = usb::keyboard_vk_to_usage(vk);
    if usage == 0 {
        return None;
    }
    Some(keyboard_usage_to_key(usage as u16))
}

fn keyboard_usage_to_key(usage_id: u16) -> i16 {
    if usage_id <= 115 {
        let table: [i16; 149] = [
            -1, 255, 252, -3, 30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25,
            16, 19, 31, 20, 22, 47, 17, 45, 21, 44, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 28, 1, 14,
            15, 57, 12, 13, 26, 27, 43, 43, 39, 40, 41, 51, 52, 53, 58, 59, 60, 61, 62, 63, 64,
            65, 66, 67, 68, 87, 88, 55, 70, 29, 82, 71, 73, 83, 79, 81, 77, 75, 80, 72, 69, 53,
            55, 74, 78, 28, 79, 80, 81, 75, 76, 77, 71, 72, 73, 82, 83, 86, 93, 94, 89, 100,
            101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 118, -3, -3, -3, -3, -3, -3, -3,
            -3, -3, -3, -3, -3, -3, 94, 95, 99, -3, 126, -3, 115, 112, 125, 121, 123, 92, -3, -3,
            -3, 242, 241, 120, 119, 118,
        ];
        table[usage_id as usize]
    } else if 181 <= usage_id && usage_id <= 183 {
        let table: [i16; 3] = [25, 16, 36];
        table[(usage_id - 181) as usize]
    } else if usage_id == 205 {
        34
    } else if 224 <= usage_id && usage_id <= 234 {
        let table: [i16; 11] = [29, 42, 56, 91, 29, 54, 56, 92, -2, 48, 46];
        table[(usage_id - 224) as usize]
    } else {
        -1
    }
}

pub struct RazerBackend {
    vks: Mutex<VirtualKeyStates>,
    device: Mutex<SendableHandle>,
    keyboard_mutex: Mutex<()>,
}

impl RazerBackend {
    pub fn new() -> Result<Self, Error> {
        let device_path = device::find_device("RZCONTROL#")
            .map_err(|_| Error::DeviceNotFound)?;

        let handle = unsafe {
            CreateFileW(
                windows::core::PCWSTR::from_raw(device_path.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>().as_ptr()),
                windows::Win32::Foundation::GENERIC_WRITE.0 as u32,
                FILE_SHARE_MODE(0),
                None,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                HANDLE::default(),
            )
        };

        match handle {
            Ok(h) if h != INVALID_HANDLE_VALUE => {
                Ok(RazerBackend {
                    vks: Mutex::new(VirtualKeyStates::new()),
                    device: Mutex::new(SendableHandle(h)),
                    keyboard_mutex: Mutex::new(()),
                })
            }
            _ => Err(Error::DeviceOpenFailed),
        }
    }
}

fn is_extended_key(vk: u16) -> bool {
    matches!(
        vk,
        0x2C | // VK_SNAPSHOT
        0x2D | // VK_INSERT
        0x24 | // VK_HOME
        0x21 | // VK_PRIOR
        0x2E | // VK_DELETE
        0x23 | // VK_END
        0x22 | // VK_NEXT
        0x27 | // VK_RIGHT
        0x25 | // VK_LEFT
        0x28 | // VK_DOWN
        0x26 | // VK_UP
        0x5B | // VK_LWIN
        0x5C   // VK_RWIN
    )
}

impl Backend for RazerBackend {
    fn send_input(&self, inputs: &[INPUT]) -> Result<u32, Error> {
        let mut sent = 0u32;

        for input in inputs {
            unsafe {
                if input.r#type == INPUT_MOUSE {
                    let mouse = &input.Anonymous.mi;
                    let device = self.device.lock().unwrap();
                    if device.0.is_invalid() {
                        continue;
                    }

                    let mut control = RazerControl::mouse();
                    let data_ptr = control.data.as_mut_ptr() as *mut MouseInputData;

                    (*data_ptr).flags = mouse.dwFlags.0 as u16;
                    (*data_ptr).last_x = mouse.dx;
                    (*data_ptr).last_y = mouse.dy;
                    (*data_ptr).extra_info = 0;

                    let mut returned = 0u32;
                    let _ = DeviceIoControl(
                        device.0,
                        IOCTL_RZCONTROL,
                        Some(&control as *const RazerControl as *const std::ffi::c_void),
                        std::mem::size_of::<RazerControl>() as u32,
                        None,
                        0,
                        Some(&mut returned),
                        None,
                    );
                    sent += 1;
                } else if input.r#type == INPUT_KEYBOARD {
                    let kb = &input.Anonymous.ki;
                    let _lock = self.keyboard_mutex.lock().unwrap();

                    let keycode = vk_to_razer_keycode(kb.wVk.0 as u16);
                    let Some(keycode) = keycode else {
                        continue;
                    };

                    if keycode < 0 {
                        continue;
                    }

                    let is_key_down = kb.dwFlags.0 & 0x01 == 0;

                    let device = self.device.lock().unwrap();
                    if device.0.is_invalid() {
                        continue;
                    }

                    let mut control = RazerControl::keyboard();
                    let data_ptr = control.data.as_mut_ptr() as *mut KeyboardInputData;

                    (*data_ptr).make_code = keycode as u16;
                    (*data_ptr).flags = if is_key_down { KEY_MAKE } else { KEY_BREAK };

                    if is_extended_key(kb.wVk.0 as u16) {
                        (*data_ptr).flags |= KEY_E0;
                    }

                    (*data_ptr).reserved = 0;
                    (*data_ptr).extra_info = 0;

                    let mut returned = 0u32;
                    let _ = DeviceIoControl(
                        device.0,
                        IOCTL_RZCONTROL,
                        Some(&control as *const RazerControl as *const std::ffi::c_void),
                        std::mem::size_of::<RazerControl>() as u32,
                        None,
                        0,
                        Some(&mut returned),
                        None,
                    );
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
        let device = self.device.lock().unwrap();
        if !device.0.is_invalid() {
            unsafe {
                let _ = windows::Win32::Foundation::CloseHandle(device.0);
            }
        }
    }
}

#[repr(C, packed)]
struct MouseInputData {
    unit_id: u16,
    flags: u16,
    buttons: u32,
    last_x: i32,
    last_y: i32,
    extra_info: u32,
}

#[repr(C, packed)]
struct KeyboardInputData {
    unit_id: u16,
    make_code: u16,
    flags: u16,
    reserved: u16,
    extra_info: u32,
}
