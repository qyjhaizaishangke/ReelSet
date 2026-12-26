//! 映集 ReelSet 桌面入口（NSH 纯 Rust 原生宿主，无 QuickJS / 无 WebView）。

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn main() -> impl std::process::Termination {
    env_logger::init();
    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<nsh_app_reelset::App>()),
        platform::AppOptions {
            title: "映集 ReelSet".to_owned(),
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            app_id: "com.reelset.app".to_owned(),
            size: (1440, 900),
            ..Default::default()
        },
    )
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
compile_error!("映集桌面客户端运行于 Windows、macOS 或 Linux 桌面平台。");
