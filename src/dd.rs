use crate::backend::{Backend, VirtualKeyStates};
use crate::error::Error;
use std::sync::Mutex;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_MOUSE, INPUT_KEYBOARD,
    MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_MOVE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP,
    MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEEVENTF_WHEEL,
    KEYEVENTF_KEYUP,
};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::PCWSTR;

#[cfg(windows)]
extern "system" {
    fn FreeLibrary(hinst: windows::Win32::Foundation::HMODULE) -> i32;
}

type DDProc = unsafe extern "system" fn(u32) -> u32;

struct SyncHMODULE(windows::Win32::Foundation::HMODULE);

unsafe impl Send for SyncHMODULE {}
unsafe impl Sync for SyncHMODULE {}

pub struct DDBackend {
    vks: Mutex<VirtualKeyStates>,
    dll_handle: SyncHMODULE,
    dd_btn: DDProc,
    dd_whl: DDProc,
    dd_mov: DDProc,
    dd_mov_r: DDProc,
    dd_todc: DDProc,
    dd_key: DDProc,
    keyboard_mutex: Mutex<()>,
}

impl DDBackend {
    pub fn new() -> Result<Self, Error> {
        let dll_names = ["DD94687.64.dll", "DD64.dll", "DDHID64.dll"];
        let mut dll_handle = None;
        for name in &dll_names {
            let name_wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            let h = unsafe {
                LoadLibraryW(PCWSTR(name_wide.as_ptr()))
            };
            if h.is_ok() {
                dll_handle = Some(h.unwrap());
                break;
            }
        }
        let dll_handle = dll_handle.ok_or(Error::LibraryNotFound)?;

        let dd_btn = get_dd_proc(dll_handle, "DD_btn")?;
        let dd_whl = get_dd_proc(dll_handle, "DD_whl")?;
        let dd_mov = get_dd_proc(dll_handle, "DD_mov")?;
        let dd_mov_r = get_dd_proc(dll_handle, "DD_movR")?;
        let dd_todc = get_dd_proc(dll_handle, "DD_todc")?;
        let dd_key = get_dd_proc(dll_handle, "DD_key")?;

        Ok(DDBackend {
            vks: Mutex::new(VirtualKeyStates::new()),
            dll_handle: SyncHMODULE(dll_handle),
            dd_btn,
            dd_whl,
            dd_mov,
            dd_mov_r,
            dd_todc,
            dd_key,
            keyboard_mutex: Mutex::new(()),
        })
    }
}

fn get_dd_proc(module: windows::Win32::Foundation::HMODULE, name: &str) -> Result<DDProc, Error> {
    let name_cstr = std::ffi::CString::new(name).map_err(|_| Error::LibraryLoadFailed)?;
    unsafe {
        let ptr = GetProcAddress(
            module,
            windows::core::PCSTR(name_cstr.as_ptr() as *const u8),
        )
        .ok_or(Error::LibraryLoadFailed)?;
        Ok(std::mem::transmute::<_, DDProc>(ptr))
    }
}

impl Backend for DDBackend {
    fn send_input(&self, inputs: &[INPUT]) -> Result<u32, Error> {
        for input in inputs {
            unsafe {
                if input.r#type == INPUT_MOUSE {
                    let mouse = &input.Anonymous.mi;
                    let flags = mouse.dwFlags;
                    
                    // Movement
                    if flags.0 & MOUSEEVENTF_MOVE.0 != 0 {
                        let x = mouse.dx;
                        let y = mouse.dy;
                        if flags.0 & MOUSEEVENTF_ABSOLUTE.0 != 0 {
                            (self.dd_todc)((((x as i32) << 16) | (y as i32)) as u32);
                        } else {
                            (self.dd_mov_r)((((x as i32) << 16) | (y as i32)) as u32);
                        }
                    }
                    
                    // Buttons - DD uses bit-shifted button numbers
                    // C++: key >> 1 gives 1=LEFT_DOWN, 2=LEFT_UP, 4=RIGHT_DOWN, 8=RIGHT_UP, etc.
                    if flags.0 & MOUSEEVENTF_LEFTDOWN.0 != 0 {
                        (self.dd_btn)(1); // LEFT down
                    }
                    if flags.0 & MOUSEEVENTF_LEFTUP.0 != 0 {
                        (self.dd_btn)(2); // LEFT up
                    }
                    if flags.0 & MOUSEEVENTF_RIGHTDOWN.0 != 0 {
                        (self.dd_btn)(4); // RIGHT down
                    }
                    if flags.0 & MOUSEEVENTF_RIGHTUP.0 != 0 {
                        (self.dd_btn)(8); // RIGHT up
                    }
                    if flags.0 & MOUSEEVENTF_MIDDLEDOWN.0 != 0 {
                        (self.dd_btn)(16); // MIDDLE down
                    }
                    if flags.0 & MOUSEEVENTF_MIDDLEUP.0 != 0 {
                        (self.dd_btn)(32); // MIDDLE up
                    }

                    // XButtons - C++ uses 64/128 for XBUTTON1 and 256/512 for XBUTTON2
                    if flags.0 & MOUSEEVENTF_XDOWN.0 != 0 {
                        if mouse.mouseData & 0x01 != 0 {
                            (self.dd_btn)(64); // XBUTTON1 down
                        } else {
                            (self.dd_btn)(256); // XBUTTON2 down
                        }
                    }
                    if flags.0 & MOUSEEVENTF_XUP.0 != 0 {
                        if mouse.mouseData & 0x01 != 0 {
                            (self.dd_btn)(128); // XBUTTON1 up
                        } else {
                            (self.dd_btn)(512); // XBUTTON2 up
                        }
                    }
                    
                    // Wheel - C++ sends sign, not delta
                    if flags.0 & MOUSEEVENTF_WHEEL.0 != 0 {
                        let wheel_delta = (mouse.mouseData >> 16) as i32;
                        let sign = if wheel_delta > 0 { 1 } else { -1 };
                        (self.dd_whl)(sign as u32);
                    }
                } else if input.r#type == INPUT_KEYBOARD {
                    let _lock = self.keyboard_mutex.lock().unwrap();
                    let kb = &input.Anonymous.ki;
                    let vk = kb.wVk.0;
                    let is_up = kb.dwFlags.0 & KEYEVENTF_KEYUP.0 != 0;

                    // DD modifier key codes
                    let dd_code: u32 = if is_up {
                        match vk {
                            0xA2 => 0x9000, // LCTRL up
                            0xA0 => 0x9001, // LSHIFT up
                            0xA4 => 0x9002, // LALT up
                            0x5B => 0x9003, // LWIN up
                            0xA3 => 0x9004, // RCTRL up
                            0xA1 => 0x9005, // RSHIFT up
                            0xA5 => 0x9006, // RALT up
                            0x5C => 0x9007, // RWIN up
                            _ => vk as u32,
                        }
                    } else {
                        match vk {
                            0xA2 => 0x8000, // LCTRL down
                            0xA0 => 0x8001, // LSHIFT down
                            0xA4 => 0x8002, // LALT down
                            0x5B => 0x8003, // LWIN down
                            0xA3 => 0x8004, // RCTRL down
                            0xA1 => 0x8005, // RSHIFT down
                            0xA5 => 0x8006, // RALT down
                            0x5C => 0x8007, // RWIN down
                            _ => vk as u32,
                        }
                    };
                    
                    (self.dd_key)(dd_code);
                }
            }
        }
        Ok(inputs.len() as u32)
    }

    fn get_key_state(&self, vk: u16) -> Option<i16> {
        self.vks.lock().unwrap().get_key_state(vk)
    }

    fn sync_key_states(&mut self) {
        self.vks.lock().unwrap().sync_from_os();
    }

    fn destroy(&mut self) {
        unsafe {
            let _ = FreeLibrary(self.dll_handle.0);
        }
    }
}