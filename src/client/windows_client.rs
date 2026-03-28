use super::{Client, WindowInfo};
use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::ProcessStatus::GetModuleFileNameExW;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
};

pub struct WindowsClient;

impl WindowsClient {
    pub fn new() -> Self {
        Self
    }

    fn get_foreground_info(&self) -> Option<(String, String)> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd == HWND::default() {
                return None;
            }

            // Get window title
            let mut title_buf = [0u16; 512];
            let title_len = GetWindowTextW(hwnd, &mut title_buf);
            let title = if title_len > 0 {
                String::from_utf16_lossy(&title_buf[..title_len as usize])
            } else {
                String::new()
            };

            // Get process name
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            let app_name = if pid != 0 {
                if let Ok(process) =
                    OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid)
                {
                    let mut name_buf = [0u16; 512];
                    let name_len = GetModuleFileNameExW(process, None, &mut name_buf);
                    let _ = CloseHandle(process);
                    if name_len > 0 {
                        let full_path = String::from_utf16_lossy(&name_buf[..name_len as usize]);
                        full_path
                            .rsplit('\\')
                            .next()
                            .unwrap_or(&full_path)
                            .to_string()
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                }
            } else {
                String::new()
            };

            Some((app_name, title))
        }
    }
}

impl Client for WindowsClient {
    fn supported(&mut self) -> bool {
        true
    }

    fn current_application(&mut self) -> Option<String> {
        self.get_foreground_info().map(|(app, _)| app)
    }

    fn current_window(&mut self) -> Option<String> {
        self.get_foreground_info().map(|(_, title)| title)
    }

    fn window_list(&mut self) -> anyhow::Result<Vec<WindowInfo>> {
        // TODO: Implement using EnumWindows
        Ok(vec![])
    }
}
