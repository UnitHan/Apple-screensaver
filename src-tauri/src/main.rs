// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 {
        let arg = args[1].to_lowercase();
        if arg.starts_with("/c") {
            // 설정 다이얼로그
            #[cfg(windows)]
            {
                use std::ffi::OsStr;
                use std::os::windows::ffi::OsStrExt;
                use std::ptr;

                fn to_wide(s: &str) -> Vec<u16> {
                    OsStr::new(s)
                        .encode_wide()
                        .chain(std::iter::once(0))
                        .collect()
                }

                let title = to_wide("Apple Screensaver");
                let msg = to_wide(
                    "Apple macOS Boot Screensaver v1.0\n\n\
                     시스템 트레이에서 상주하며 5분 idle 후 자동 실행됩니다.",
                );

                unsafe {
                    extern "system" {
                        fn MessageBoxW(
                            hwnd: *mut std::ffi::c_void,
                            text: *const u16,
                            caption: *const u16,
                            utype: u32,
                        ) -> i32;
                    }
                    MessageBoxW(ptr::null_mut(), msg.as_ptr(), title.as_ptr(), 0x40);
                }
            }
            return;
        } else if arg.starts_with("/p") {
            return;
        } else if arg.starts_with("/s") {
            // 화면보호기 직접 실행
            apple_screensaver_lib::run_screensaver_only();
            return;
        }
    }

    // 기본: 트레이 상주 + idle 감지 모드
    apple_screensaver_lib::run_with_tray();
}
