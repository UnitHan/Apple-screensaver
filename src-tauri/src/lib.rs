use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::{
    image::Image,
    menu::{MenuBuilder, MenuItemBuilder},
    tray::TrayIconBuilder,
    Manager, PhysicalPosition, PhysicalSize,
};

static IDLE_TIMEOUT_SECS: AtomicU32 = AtomicU32::new(0);

// ── Windows idle 시간 ──

#[cfg(windows)]
fn get_idle_millis() -> u32 {
    use winapi::um::sysinfoapi::GetTickCount;
    use winapi::um::winuser::{GetLastInputInfo, LASTINPUTINFO};
    unsafe {
        let mut lii = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if GetLastInputInfo(&mut lii) != 0 {
            GetTickCount().wrapping_sub(lii.dwTime)
        } else {
            0
        }
    }
}

#[cfg(not(windows))]
fn get_idle_millis() -> u32 { 0 }

// ── Tauri commands ──

#[tauri::command]
fn hide_and_exit(app: tauri::AppHandle) {
    hide_screensaver(&app);
}

#[tauri::command]
fn show_window(_app: tauri::AppHandle) {
    // 윈도우는 동적 생성이므로 no-op
}

#[tauri::command]
fn start_idle_watch(app: tauri::AppHandle, timeout_minutes: u32) {
    IDLE_TIMEOUT_SECS.store(timeout_minutes.clamp(1, 180) * 60, Ordering::Relaxed);
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.close();
    }
}

// ── 모니터 정보 ──

#[derive(Clone)]
struct MonitorInfo {
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    is_primary: bool,
}

/// 클론 모드: 모든 모니터 위치가 (0,0)이면 클론
pub(crate) fn is_clone_mode(monitors: &[MonitorInfo]) -> bool {
    if monitors.len() <= 1 { return false; }
    monitors.iter().all(|m| m.position.x == 0 && m.position.y == 0)
}

// ── 화면보호기 표시/숨김 ──

fn show_screensaver(app: &tauri::AppHandle) {
    let monitors: Vec<MonitorInfo> = app
        .available_monitors()
        .unwrap_or_default()
        .into_iter()
        .enumerate()
        .map(|(i, m)| MonitorInfo {
            position: *m.position(),
            size: *m.size(),
            is_primary: i == 0,
        })
        .collect();

    if monitors.is_empty() {
        create_screensaver_window(app, "scr_0", true, 0, 0, 1920, 1080);
        return;
    }

    let clone_mode = is_clone_mode(&monitors);
    for (i, mon) in monitors.iter().enumerate() {
        let label = format!("scr_{}", i);
        if let Some(w) = app.get_webview_window(&label) {
            let _ = w.set_always_on_top(true);
            let _ = w.set_cursor_visible(false);
            let _ = w.show();
            let _ = w.set_focus();
            continue;
        }
        let is_main = clone_mode || mon.is_primary;
        create_screensaver_window(
            app, &label, is_main,
            mon.position.x, mon.position.y,
            mon.size.width, mon.size.height,
        );
    }
}

fn create_screensaver_window(
    app: &tauri::AppHandle,
    label: &str,
    show_animation: bool,
    x: i32, y: i32,
    w: u32, h: u32,
) {
    let url = if show_animation {
        tauri::WebviewUrl::App("index.html".into())
    } else {
        tauri::WebviewUrl::App("black.html".into())
    };

    if let Ok(win) = tauri::WebviewWindowBuilder::new(app, label, url)
        .decorations(false)
        .always_on_top(true)
        .resizable(false)
        .skip_taskbar(true)
        .position(x as f64, y as f64)
        .inner_size(w as f64, h as f64)
        .visible(false)
        .build()
    {
        let _ = win.set_cursor_visible(false);
        // fullscreen으로 DPI 스케일 무관하게 모니터 전체 커버
        let _ = win.set_fullscreen(true);
        let _ = win.show();
        if show_animation {
            let _ = win.set_focus();
        }
    }
}

fn hide_screensaver(app: &tauri::AppHandle) {
    // 1. JS에 blackout 이벤트 전송 (검은 화면 유지)
    for i in 0..10 {
        let label = format!("scr_{}", i);
        if let Some(w) = app.get_webview_window(&label) {
            let _ = w.eval("document.body.style.background='#000';document.getElementById('screensaver')&&(document.getElementById('screensaver').style.display='none');");
        }
    }

    // 2. 잠금 호출
    #[cfg(windows)]
    unsafe {
        use winapi::um::winuser::{LockWorkStation, ShowCursor};
        ShowCursor(1);
        LockWorkStation();
    }

    // 3. 잠금 화면이 뜰 시간을 준 후 윈도우 닫기
    let app_clone = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let app_inner = app_clone.clone();
        let _ = app_clone.run_on_main_thread(move || {
            for i in 0..10 {
                let label = format!("scr_{}", i);
                if let Some(w) = app_inner.get_webview_window(&label) {
                    let _ = w.close();
                }
            }
        });
    });
}

// ── Idle 감지 스레드 ──

fn start_idle_watcher(app: tauri::AppHandle, active: Arc<AtomicBool>) {
    std::thread::spawn(move || loop {
        let timeout = IDLE_TIMEOUT_SECS.load(Ordering::Relaxed);
        let is_active = active.load(Ordering::Relaxed);

        if timeout == 0 {
            std::thread::sleep(Duration::from_secs(10));
            continue;
        }

        let idle_secs = get_idle_millis() / 1000;

        if !is_active && idle_secs >= timeout {
            active.store(true, Ordering::Relaxed);
            let a = app.clone();
            let _ = app.run_on_main_thread(move || show_screensaver(&a));
            std::thread::sleep(Duration::from_secs(2));
        } else if is_active && idle_secs < 3 {
            active.store(false, Ordering::Relaxed);
            let a = app.clone();
            let _ = app.run_on_main_thread(move || hide_screensaver(&a));
            std::thread::sleep(Duration::from_secs(5));
        } else if is_active {
            std::thread::sleep(Duration::from_secs(2));
        } else {
            std::thread::sleep(Duration::from_secs(5));
        }
    });
}

// ── 앱 진입점 ──

pub fn run_with_tray() {
    let screensaver_active = Arc::new(AtomicBool::new(false));

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            hide_and_exit,
            show_window,
            start_idle_watch
        ])
        .setup(move |app| {
            let show_item = MenuItemBuilder::with_id("show", "화면보호기 실행").build(app)?;
            let quit_item = MenuItemBuilder::with_id("quit", "종료").build(app)?;
            let menu = MenuBuilder::new(app)
                .item(&show_item)
                .separator()
                .item(&quit_item)
                .build()?;

            let icon = {
                let bytes = include_bytes!("../icons/32x32.png");
                let img = image::load_from_memory(bytes).expect("failed to load tray icon");
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                Image::new_owned(rgba.into_raw(), w, h)
            };

            let sa = screensaver_active.clone();
            let _tray = TrayIconBuilder::new()
                .icon(icon)
                .menu(&menu)
                .tooltip("Apple Screensaver")
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "show" => {
                        sa.store(true, Ordering::Relaxed);
                        show_screensaver(app);
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            tauri::WebviewWindowBuilder::new(
                app, "settings",
                tauri::WebviewUrl::App("settings.html".into()),
            )
            .title("Apple Screensaver 설정")
            .inner_size(400.0, 360.0)
            .resizable(false)
            .center()
            .build()?;

            start_idle_watcher(app.handle().clone(), screensaver_active.clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, event| {
            // 모든 윈도우가 닫혀도 트레이 상주 유지
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                api.prevent_exit();
            }
        });
}

pub fn run_screensaver_only() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![hide_and_exit, show_window])
        .setup(|app| {
            show_screensaver(app.handle());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, event| {
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                api.prevent_exit();
            }
        });
}

// ── 단위 테스트 ──

#[cfg(test)]
mod tests {
    use super::*;

    fn make_monitor(x: i32, y: i32) -> MonitorInfo {
        MonitorInfo {
            position: PhysicalPosition { x, y },
            size: PhysicalSize { width: 1920, height: 1080 },
            is_primary: x == 0 && y == 0,
        }
    }

    #[test]
    fn test_single_monitor_not_clone() {
        let monitors = vec![make_monitor(0, 0)];
        assert!(!is_clone_mode(&monitors));
    }

    #[test]
    fn test_extended_mode_not_clone() {
        // 확장: 두 번째 모니터가 오른쪽에 위치
        let monitors = vec![make_monitor(0, 0), make_monitor(1920, 0)];
        assert!(!is_clone_mode(&monitors));
    }

    #[test]
    fn test_clone_mode_detected() {
        // 클론: 두 모니터 모두 (0,0)
        let monitors = vec![make_monitor(0, 0), make_monitor(0, 0)];
        assert!(is_clone_mode(&monitors));
    }

    #[test]
    fn test_timeout_clamp_min() {
        let clamped = 0u32.clamp(1, 180) * 60;
        assert_eq!(clamped, 60); // 최소 1분
    }

    #[test]
    fn test_timeout_clamp_max() {
        let clamped = 999u32.clamp(1, 180) * 60;
        assert_eq!(clamped, 10800); // 최대 180분 = 10800초
    }

    #[test]
    fn test_timeout_normal() {
        let clamped = 5u32.clamp(1, 180) * 60;
        assert_eq!(clamped, 300); // 5분 = 300초
    }

    #[test]
    fn test_idle_timeout_atomic() {
        IDLE_TIMEOUT_SECS.store(300, Ordering::Relaxed);
        assert_eq!(IDLE_TIMEOUT_SECS.load(Ordering::Relaxed), 300);
        IDLE_TIMEOUT_SECS.store(0, Ordering::Relaxed); // 복원
    }

    #[test]
    fn test_screensaver_label_format() {
        for i in 0..10 {
            let label = format!("scr_{}", i);
            assert!(label.starts_with("scr_"));
        }
    }
}
