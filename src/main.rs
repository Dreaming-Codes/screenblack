#![windows_subsystem = "windows"]

use std::time::{Duration, Instant};
use std::thread;
use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::System::LibraryLoader::GetModuleHandleW,
    Win32::UI::WindowsAndMessaging::*,
    Win32::Graphics::Gdi::*,
    Win32::UI::Input::KeyboardAndMouse::*,
    Win32::System::SystemInformation::*,
};

// Global state (simplified for this single-threaded UI logic)
static mut WINDOW_HANDLE: HWND = HWND(0);
static mut SCREEN_WIDTH: i32 = 0;
static mut SCREEN_HEIGHT: i32 = 0;
static mut IS_ACTIVE: bool = false;
static mut LAST_FINISH_TIME: i32 = 0;

fn main() -> Result<()> {
    unsafe {
        // Get the application instance
        let instance = GetModuleHandleW(None)?;
        
        // Define the Window Class
        let class_name = w!("BlackSlideAppClass");
        
        let wc = WNDCLASSW {
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hInstance: instance.into(),
            lpszClassName: class_name,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            ..Default::default()
        };

        // Register the Window Class
        let atom = RegisterClassW(&wc);
        if atom == 0 {
            MessageBoxW(None, w!("Failed to register window class"), w!("Error"), MB_ICONERROR);
            return Ok(());
        }

        // Get Screen Dimensions
        SCREEN_WIDTH = GetSystemMetrics(SM_CXSCREEN);
        SCREEN_HEIGHT = GetSystemMetrics(SM_CYSCREEN);

        // Create the Window
        // Started off-screen to the right (X = SCREEN_WIDTH)
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED, 
            class_name,
            w!("ScreenBlack"),
            WS_POPUP, // Pop-up window has no title bar or borders
            SCREEN_WIDTH, 0, // Initial Position: Off-screen right
            SCREEN_WIDTH, SCREEN_HEIGHT, // Size: Full screen
            None, None, instance, None
        );

        if hwnd.0 == 0 {
            MessageBoxW(None, w!("Failed to create window"), w!("Error"), MB_ICONERROR);
            return Ok(());
        }

        WINDOW_HANDLE = hwnd;

        // Exclude from capture (OBS, Discord, screenshots will see through this window)
        // WDA_EXCLUDEFROMCAPTURE = 0x11. This makes the window invisible to screen capture.
        let _ = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);

        // Make window opaque (needed if using WS_EX_LAYERED)
        SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA)?;

        // Show the window (It is visible, but currently positioned off-screen)
        ShowWindow(hwnd, SW_SHOW);

        // Register Global Hotkey: ALT + B
        // ID: 1, Modifiers: ALT (0x0001) | NoRepeat (0x4000), Key: 'B' (0x42)
        if RegisterHotKey(hwnd, 1, MOD_ALT | MOD_NOREPEAT, 0x42).is_err() {
             MessageBoxW(None, w!("Failed to register hotkey ALT+B"), w!("Error"), MB_ICONERROR);
        }

        // Message Loop
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    Ok(())
}

// Windows Procedure to handle messages
unsafe extern "system" fn wnd_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_HOTKEY => {
            // Check if it's our ID (1)
            if wparam.0 == 1 {
                let msg_time = GetMessageTime();
                // Only process if the message is newer than the last animation finish time
                if msg_time.wrapping_sub(LAST_FINISH_TIME) > 0 {
                    toggle_animation();
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(window, message, wparam, lparam),
    }
}

unsafe fn toggle_animation() {
    let start_x;
    let end_x;
    let animation_duration = Duration::from_millis(600); 

    if !IS_ACTIVE {
        // ACTIVATE: Slide Left (Right -> 0)
        start_x = SCREEN_WIDTH;
        end_x = 0;
    } else {
        // DEACTIVATE: Slide Right (0 -> Right)
        // First, ensure screen is on (sending just a generic keystroke or mouse move might be needed rarely, 
        // but physically pressing the hotkey usually wakes it).
        start_x = 0;
        end_x = SCREEN_WIDTH;
    }

    let start_time = Instant::now();

    // Animation Loop
    loop {
        let elapsed = start_time.elapsed();
        if elapsed >= animation_duration {
            break;
        }

        // Normalize time 0.0 -> 1.0
        let t = elapsed.as_secs_f32() / animation_duration.as_secs_f32();
        
        // Easing Function: EaseOutCubic (1 - (1-t)^3)
        // Starts fast, slows down at the end
        let ease = 1.0 - (1.0 - t).powi(3);

        let current_x = if start_x > end_x {
             // Moving Left (Active)
             start_x as f32 - (start_x - end_x) as f32 * ease
        } else {
             // Moving Right (Inactive)
             start_x as f32 + (end_x - start_x) as f32 * ease
        };

        let _ = SetWindowPos(
            WINDOW_HANDLE, 
            HWND_TOPMOST, 
            current_x as i32, 0, 
            SCREEN_WIDTH, SCREEN_HEIGHT, 
            SWP_NOACTIVATE | SWP_NOSENDCHANGING
        );
        
        // Sleep briefly to maintain approx 60-120fps 
        thread::sleep(Duration::from_millis(8));
    }

    // Snap to final position
    let _ = SetWindowPos(
        WINDOW_HANDLE, 
        HWND_TOPMOST, 
        end_x, 0, 
        SCREEN_WIDTH, SCREEN_HEIGHT, 
        SWP_NOACTIVATE
    );

    IS_ACTIVE = !IS_ACTIVE;

    if IS_ACTIVE {
        // Turn Screen OFF
        // WM_SYSCOMMAND = 0x0112
        // SC_MONITORPOWER = 0xF170
        // 2 = Power Off
        // We use PostMessage to avoid blocking the thread if the driver hangs
        let _ = PostMessageW(WINDOW_HANDLE, WM_SYSCOMMAND, WPARAM(0xF170 as usize), LPARAM(2 as isize));
    } else {
        // Turn Screen ON (Legacy mode -1, or just wake)
        // Usually not strictly required if input woke it, but good for consistency.
        let _ = PostMessageW(WINDOW_HANDLE, WM_SYSCOMMAND, WPARAM(0xF170 as usize), LPARAM(-1 as isize));
    }

    LAST_FINISH_TIME = GetTickCount() as i32;
}
