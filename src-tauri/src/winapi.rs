use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
use windows::core::PWSTR;
use std::path::Path;

pub fn focused_app() -> Option<String> {
    let window = unsafe { GetForegroundWindow() };

    let mut process_id = 0;

    unsafe {
        GetWindowThreadProcessId(window, Some(&mut process_id));
    }
    let handle = match unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) }
    {
        Ok(handle) => handle,
        Err(_) => {
            return None;
        }
    };

    let mut name_buffer = [0u16; 512];
    let mut name_buffer_size = name_buffer.len() as u32;

    let result = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(name_buffer.as_mut_ptr()),
            &mut name_buffer_size,
        )
    };

    unsafe {
        let _ = CloseHandle(handle);
    }

    if result.is_err() {
        return None;
    }

    let full_path = String::from_utf16_lossy(&name_buffer[..name_buffer_size as usize]);

    let app_name = Path::new(&full_path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&full_path)
        .to_string();

    Some(app_name)
}

pub fn idle_seconds() -> Option<f64> {
    let now = unsafe { GetTickCount() };

    let mut last_input_info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };

    let ok = unsafe { GetLastInputInfo(&mut last_input_info) };

    if !ok.as_bool() {
        return None;
    }

    let idle = now.wrapping_sub(last_input_info.dwTime) as f64 / 1000.0;

    Some(idle)
}