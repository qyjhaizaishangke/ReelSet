//! Build script: embeds the ReelSet icon (resource ID 1, picked up by NSH's
//! Win32 window & tray loader) and VERSIONINFO into the Windows executable
//! using the Windows SDK resource compiler (`rc.exe`), with zero extra crates.

use std::path::PathBuf;
use std::process::Command;

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(rc) = std::env::var("RC") {
        let p = PathBuf::from(rc);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(bin) = std::env::var("WindowsSdkVerBinPath") {
        let base = PathBuf::from(bin);
        for cand in [base.join("rc.exe"), base.join("x64").join("rc.exe")] {
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    // Scan Windows 10/11 SDK installations and pick the newest version.
    for root in [
        r"C:\Program Files (x86)\Windows Kits\10\bin",
        r"C:\Program Files\Windows Kits\10\bin",
    ] {
        if let Ok(entries) = std::fs::read_dir(root) {
            let mut dirs: Vec<(Vec<u32>, PathBuf)> = entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.join("x64").join("rc.exe").is_file())
                .map(|p| {
                    let ver = p
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let nums = ver
                        .split('.')
                        .map(|part| part.parse::<u32>().unwrap_or(0))
                        .collect::<Vec<_>>();
                    (nums, p.join("x64").join("rc.exe"))
                })
                .collect();
            dirs.sort_by(|a, b| b.0.cmp(&a.0));
            if let Some((_, rc)) = dirs.into_iter().next() {
                return Some(rc);
            }
        }
    }
    None
}

fn version_u32_parts(ver: &str) -> Vec<u32> {
    ver.split('.')
        .map(|p| p.parse::<u32>().unwrap_or(0))
        .collect()
}

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/icon.png");
    println!("cargo:rerun-if-changed=assets/tray-icon.png");
    println!("cargo:rerun-if-changed=build.rs");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc")
    {
        return;
    }

    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let ico_path = manifest.join("assets").join("icon.ico");
    if !ico_path.is_file() {
        println!("cargo:warning=assets/icon.ico not found; skipping icon resource embedding");
        return;
    }

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let res_path = out_dir.join("reelset.res");
    let rc_script_path = out_dir.join("reelset.rc");

    let v = version_u32_parts(&std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".into()));
    let (v0, v1, v2) = (v.get(0).copied().unwrap_or(0), v.get(1).copied().unwrap_or(0), v.get(2).copied().unwrap_or(0));
    let file_ver = format!("{v0}.{v1}.{v2}");

    // ASCII-only strings in VERSIONINFO avoid any rc.exe code-page issues.
    let ico_win = ico_path.to_string_lossy().replace('\\', "\\\\");
    let rc_content = format!(
        "1 ICON \"{ico_win}\"\n\
1 VERSIONINFO\n\
FILEVERSION {v0},{v1},{v2},0\n\
PRODUCTVERSION {v0},{v1},{v2},0\n\
FILEFLAGSMASK 0x3fL\n\
FILEFLAGS 0x0L\n\
FILEOS 0x40004L\n\
FILETYPE 0x1L\n\
FILESUBTYPE 0x0L\n\
BEGIN\n\
    BLOCK \"StringFileInfo\"\n\
    BEGIN\n\
        BLOCK \"040904b0\"\n\
        BEGIN\n\
            VALUE \"CompanyName\", \"ReelSet\"\n\
            VALUE \"FileDescription\", \"ReelSet - Local-first Media Asset Manager\"\n\
            VALUE \"FileVersion\", \"{file_ver}\"\n\
            VALUE \"InternalName\", \"reelset\"\n\
            VALUE \"OriginalFilename\", \"reelset.exe\"\n\
            VALUE \"ProductName\", \"ReelSet\"\n\
            VALUE \"ProductVersion\", \"{file_ver}\"\n\
        END\n\
    END\n\
    BLOCK \"VarFileInfo\"\n\
    BEGIN\n\
        VALUE \"Translation\", 0x0409, 1200\n\
    END\n\
END\n"
    );
    std::fs::write(&rc_script_path, rc_content).expect("write reelset.rc");

    let Some(rc_exe) = find_rc_exe() else {
        println!("cargo:warning=rc.exe not found; skipping icon embedding (install Windows 10/11 SDK)");
        return;
    };

    let status = Command::new(&rc_exe)
        .arg("/nologo")
        .arg(format!("/fo{}", res_path.display()))
        .arg(&rc_script_path)
        .status();

    match status {
        Ok(st) if st.success() => {
            println!("cargo:rustc-link-arg={}", res_path.display());
        }
        Ok(st) => {
            println!("cargo:warning=rc.exe exited with status {st}; icon not embedded");
        }
        Err(e) => {
            println!("cargo:warning=failed to run rc.exe ({e}); icon not embedded");
        }
    }
}
