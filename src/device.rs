use crate::error::Error;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use windows::Win32::Foundation::HANDLE;

type NTSTATUS = i32;

const STATUS_SUCCESS: NTSTATUS = 0;
const STATUS_NO_MORE_ENTRIES: NTSTATUS = 0x8000001A_u32 as i32;

#[repr(C)]
struct UnicodeString {
    length: u16,
    maximum_length: u16,
    buffer: *mut u16,
}

#[repr(C)]
struct ObjectAttributes {
    length: u32,
    root_directory: HANDLE,
    object_name: *const UnicodeString,
    attributes: u32,
    security_descriptor: *mut std::ffi::c_void,
    security_quality_of_service: *mut std::ffi::c_void,
}

#[repr(C)]
#[repr(packed)]
struct ObjectDirectoryInformation {
    name: UnicodeString,
    type_name: UnicodeString,
}

type NtOpenDirectoryObject = unsafe extern "system" fn(
    directory_handle: *mut HANDLE,
    desired_access: u32,
    object_attributes: *const ObjectAttributes,
) -> NTSTATUS;

type NtQueryDirectoryObject = unsafe extern "system" fn(
    directory_handle: HANDLE,
    buffer: *mut std::ffi::c_void,
    buffer_length: u32,
    return_single_entry: u8,
    restart_scan: u8,
    context: *mut u32,
    return_length: *mut u32,
) -> NTSTATUS;

type NtClose = unsafe extern "system" fn(handle: HANDLE) -> NTSTATUS;

fn get_nt_procs() -> Result<(NtOpenDirectoryObject, NtQueryDirectoryObject, NtClose), Error> {
    unsafe {
        let ntdll = windows::Win32::System::LibraryLoader::GetModuleHandleA(windows::core::s!("ntdll.dll"))
            .map_err(|_| Error::LibraryNotFound)?;
        
        let open_dir: NtOpenDirectoryObject = std::mem::transmute(
            windows::Win32::System::LibraryLoader::GetProcAddress(ntdll, windows::core::s!("NtOpenDirectoryObject"))
                .ok_or(Error::LibraryNotFound)?
        );
        let query_dir: NtQueryDirectoryObject = std::mem::transmute(
            windows::Win32::System::LibraryLoader::GetProcAddress(ntdll, windows::core::s!("NtQueryDirectoryObject"))
                .ok_or(Error::LibraryNotFound)?
        );
        let nt_close: NtClose = std::mem::transmute(
            windows::Win32::System::LibraryLoader::GetProcAddress(ntdll, windows::core::s!("NtClose"))
                .ok_or(Error::LibraryNotFound)?
        );
        Ok((open_dir, query_dir, nt_close))
    }
}

pub fn find_device(name_contains: &str) -> Result<String, Error> {
    let (open_dir, query_dir, nt_close) = get_nt_procs()?;

    let mut dir_handle = HANDLE::default();

    let path_str = r"\GLOBAL??";
    let mut path_buf: Vec<u16> = path_str.encode_utf16().collect();
    let path_len = (path_buf.len() * 2) as u16;
    let obj_name = UnicodeString {
        length: path_len,
        maximum_length: path_len + 2,
        buffer: path_buf.as_mut_ptr(),
    };

    let mut attrs = ObjectAttributes {
        length: std::mem::size_of::<ObjectAttributes>() as u32,
        root_directory: HANDLE::default(),
        object_name: &obj_name,
        attributes: 0x0400,
        security_descriptor: std::ptr::null_mut(),
        security_quality_of_service: std::ptr::null_mut(),
    };

    let status = unsafe {
        open_dir(
            &mut dir_handle,
            0x0003,
            std::ptr::addr_of_mut!(attrs)
        )
    };

    let status = unsafe {
        open_dir(
            &mut dir_handle,
            0x0003,
            std::ptr::addr_of_mut!(attrs)
        )
    };

    if status != STATUS_SUCCESS || dir_handle.is_invalid() {
        return Err(Error::DeviceNotFound);
    }

    let mut buf = vec![0u8; 4096];
    let mut context: u32 = 0;
    
    unsafe {
        let status = query_dir(
            dir_handle,
            buf.as_mut_ptr() as *mut std::ffi::c_void,
            buf.len() as u32,
            0,
            1,
            &mut context,
            std::ptr::null_mut(),
        );
        if status != STATUS_SUCCESS {
            let _ = nt_close(dir_handle);
            return Err(Error::DeviceNotFound);
        }

        let info = &*(buf.as_ptr() as *const ObjectDirectoryInformation);
        let dev_root = std::ptr::read_unaligned(std::ptr::addr_of!(info.name));
        let dev_root = decode_unicode_string(&dev_root);

        let device_name = format!(r"\\.\{}", dev_root);
        if device_name.contains(name_contains) {
            let _ = nt_close(dir_handle);
            return Ok(device_name);
        }
    }

    loop {
        unsafe {
            let status = query_dir(
                dir_handle,
                buf.as_mut_ptr() as *mut std::ffi::c_void,
                buf.len() as u32,
                1,
                0,
                &mut context,
                std::ptr::null_mut(),
            );
            if status == STATUS_NO_MORE_ENTRIES {
                break;
            }
            if status != STATUS_SUCCESS {
                break;
            }
            let info = &*(buf.as_ptr() as *const ObjectDirectoryInformation);
            let name = std::ptr::read_unaligned(std::ptr::addr_of!(info.name));
            let name = decode_unicode_string(&name);
            let path = format!(r"\\.\{}", name);
            if path.contains(name_contains) {
                let _ = nt_close(dir_handle);
                return Ok(path);
            }
        }
    }

    unsafe { let _ = nt_close(dir_handle); }
    Err(Error::DeviceNotFound)
}

fn decode_unicode_string(us: &UnicodeString) -> String {
    if us.buffer.is_null() || us.length == 0 {
        return String::new();
    }
    let len = (us.length / 2) as usize;
    let slice = unsafe { std::slice::from_raw_parts(us.buffer, len) };
    OsString::from_wide(slice).to_string_lossy().into_owned()
}