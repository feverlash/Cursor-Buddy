//! Generates a multi-resolution Windows `.ico` in `OUT_DIR` straight from pure-Rust vector math
//! (`src/icon.rs`) and embeds it into the `.exe` resource table via `rc.exe`. Zero asset files in repo.

#[cfg(windows)]
#[allow(dead_code)]
#[path = "src/icon.rs"]
mod icon_mod;

#[cfg(windows)]
fn write_ico(path: &std::path::Path, sizes: &[u32]) -> std::io::Result<()> {
    let frames: Vec<(u32, Vec<u8>)> = sizes
        .iter()
        .map(|&s| {
            let png = icon_mod::render_app_icon(s).encode_png().expect("encode icon png");
            (s, png)
        })
        .collect();

    let mut out = Vec::new();
    // ICONDIR header (6 bytes)
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type = icon
    out.extend_from_slice(&(frames.len() as u16).to_le_bytes());

    let mut offset = 6 + (frames.len() * 16) as u32;
    for &(sz, ref data) in &frames {
        let dim = if sz >= 256 { 0u8 } else { sz as u8 };
        out.push(dim); // width
        out.push(dim); // height
        out.push(0); // color count
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bit count
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in &frames {
        out.extend_from_slice(data);
    }
    std::fs::write(path, out)
}

#[cfg(windows)]
fn find_rc_exe() -> Option<std::path::PathBuf> {
    if let Ok(out) = std::process::Command::new("where").arg("rc.exe").output() {
        if out.status.success() {
            if let Some(line) = String::from_utf8_lossy(&out.stdout).lines().next() {
                let p = std::path::PathBuf::from(line.trim());
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    let kits = std::path::Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let Ok(entries) = std::fs::read_dir(kits) else { return None };
    let mut candidates: Vec<std::path::PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path().join("x64").join("rc.exe"))
        .filter(|p| p.exists())
        .collect();
    candidates.sort();
    candidates.pop()
}

fn main() {
    println!("cargo:rerun-if-changed=src/icon.rs");
    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
            return;
        }
        let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
        let ico_path = out_dir.join("app.ico");
        let rc_path = out_dir.join("app.rc");
        let res_path = out_dir.join("app.res");

        write_ico(&ico_path, &[16, 32, 48, 64, 256]).expect("write app.ico");
        let ico_escaped = ico_path.display().to_string().replace('\\', "\\\\");
        std::fs::write(&rc_path, format!("1 ICON \"{ico_escaped}\"\n")).expect("write app.rc");

        if let Some(rc_exe) = find_rc_exe() {
            let status = std::process::Command::new(rc_exe)
                .args(["/nologo", "/fo"])
                .arg(&res_path)
                .arg(&rc_path)
                .status()
                .expect("run rc.exe");
            if status.success() {
                println!("cargo:rustc-link-arg-bins={}", res_path.display());
            } else {
                println!("cargo:warning=rc.exe failed to compile app icon resource");
            }
        } else {
            println!("cargo:warning=rc.exe not found; exe icon resource not embedded");
        }
    }
}
