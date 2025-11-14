# Exam Eye Saver

A lightweight Windows utility designed to save your eyes during online exams.

## Why this exists

This tool was created to address the lack of "Dark Mode" in lockdown browsers and similar exam software. Often, these applications force the screen brightness to maximum and disable system controls to change it, causing significant eye strain.

**Exam Eye Saver** solves this by allowing you to toggle a black overlay on your screen. It effectively "rests" your eyes while you think about an answer, countering the harsh glare of the exam interface.

## Features

- **Undetectable by Exam Software**: The black overlay is excluded from screen capture. To proctoring software, your screen still looks like the exam is open and active, ensuring you aren't flagged for suspicious activity.
- **Instant Relief**: Press `ALT + B` to slide a black curtain over your screen.
- **Eye Rest**: Perfect for taking a mental break to think without staring into a bright white screen.
- **Monitor Power Control**: Signals the monitor to power down for true blackness (if supported).
- **Native Performance**: Written in Rust using the Windows API for minimal resource usage.

## Usage

1. Run the application (it runs silently in the background).
2. When you need to think or rest your eyes, press **`ALT + B`**.
3. A black screen will slide in, covering the harsh white light.
4. Press **`ALT + B`** again to dismiss it instantly and resume working.

## How to Build and Run

### Requirements
- Windows 10/11
- Rust Toolchain (to build)

### Building
1. **Install Rust**: [https://rustup.rs/](https://rustup.rs/)
2. **Clone/Download** this repository.
3. Open a terminal in the project folder.
4. Run:
   ```powershell
   cargo build --release
   ```
5. The executable will be located in `target/release/screenblack.exe`.

## Technical Details

- **Stealth Implementation**: Uses `SetWindowDisplayAffinity` with `WDA_EXCLUDEFROMCAPTURE`. This ensures that screen recording software sees *through* the black window to the content behind it, making the overlay invisible to proctors.
- **Win32 API**: Built directly on the `windows` crate for maximum stability and minimal footprint.
- **Smooth Animation**: Implements a cubic easing animation for a pleasant slide effect.
- **Global Hotkey**: Registers `ALT+B` at the system level to function over any active window.
