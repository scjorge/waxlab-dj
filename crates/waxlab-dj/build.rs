//! The Windows resources of the `.exe`: its icon (task 7.2, A6) and a manifest that declares it
//! long-path aware (task 7.1, A5).
//!
//! A build script runs on the host, so `#[cfg(windows)]` here means "built on Windows", not "built
//! for Windows": the cross build (Linux, Docker, `cargo xwin`) never got the icon. The target comes
//! from `CARGO_CFG_TARGET_OS` instead.
//!
//! - On Windows, `winres` finds the SDK's resource compiler.
//! - Elsewhere, `llvm-rc` (MSVC targets) or `windres` (GNU targets) compiles the same resource
//!   and it goes to the linker. Set `WAXLAB_RC` to choose the compiler.
//! - A release build script can set `WAXLAB_REQUIRE_ICON=1`: a missing compiler then fails the
//!   build instead of warning.
//!
//! The standard library already reaches paths past `MAX_PATH` on its own (`waxlab-fs`
//! `tests/long_paths.rs`). The manifest is for the Windows APIs it does not wrap (the Shell's
//! recycle bin, the webview), which follow the system's "long paths" setting only when the
//! program declares `longPathAware`.

// A build script, run by cargo at compile time: it writes only into `OUT_DIR` and runs the
// resource compiler, never a user's file (rules 2 and 3 are about the app at run time)
#![allow(clippy::disallowed_methods)]

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

const ICON: &str = "../../assets/icon.ico";

/// Only `longPathAware`: nothing else of the default behaviour changes (the `.exe` had no
/// manifest before)
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings xmlns:ws2="http://schemas.microsoft.com/SMI/2016/WindowsSettings">
      <ws2:longPathAware>true</ws2:longPathAware>
    </windowsSettings>
  </application>
</assembly>
"#;

fn main() {
    println!("cargo:rerun-if-changed={ICON}");
    println!("cargo:rerun-if-env-changed=WAXLAB_RC");
    println!("cargo:rerun-if-env-changed=WAXLAB_REQUIRE_ICON");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    if let Err(e) = embed_icon() {
        if env::var("WAXLAB_REQUIRE_ICON").as_deref() == Ok("1") {
            panic!("the Windows icon could not be embedded: {e}");
        }
        println!("cargo:warning=the .exe is built without its icon: {e}");
    }
}

#[cfg(windows)]
fn embed_icon() -> Result<(), String> {
    let mut res = winres::WindowsResource::new();
    res.set_icon(ICON);
    res.set_manifest(MANIFEST);
    res.compile().map_err(|e| e.to_string())
}

#[cfg(not(windows))]
fn embed_icon() -> Result<(), String> {
    let out = PathBuf::from(env::var("OUT_DIR").map_err(|e| e.to_string())?);
    let icon = Path::new(env!("CARGO_MANIFEST_DIR")).join(ICON);
    let icon = icon.canonicalize().map_err(|e| format!("{}: {e}", icon.display()))?;
    let manifest = out.join("waxlab-dj.exe.manifest");
    std::fs::write(&manifest, MANIFEST).map_err(|e| e.to_string())?;
    let rc = out.join("waxlab-dj.rc");
    // Forward slashes: the resource compilers take them on every host. 24 = RT_MANIFEST, id 1 is
    // the manifest of an `.exe`
    let slash = |p: &Path| p.to_string_lossy().replace('\\', "/");
    let script = format!("1 ICON \"{}\"\n1 24 \"{}\"\n", slash(&icon), slash(&manifest));
    std::fs::write(&rc, script).map_err(|e| e.to_string())?;

    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    // The MSVC linker takes the compiled `.res`; GNU ld needs it as a COFF object
    let (compiled, args): (PathBuf, Vec<String>) = if msvc {
        let res = out.join("waxlab-dj.res");
        let args = vec!["/fo".into(), res.to_string_lossy().into(), rc.to_string_lossy().into()];
        (res, args)
    } else {
        let obj = out.join("waxlab-dj-res.o");
        let args = vec![
            "-O".into(),
            "coff".into(),
            "-i".into(),
            rc.to_string_lossy().into(),
            "-o".into(),
            obj.to_string_lossy().into(),
        ];
        (obj, args)
    };
    let candidates: Vec<String> = match env::var("WAXLAB_RC") {
        Ok(rc) => vec![rc],
        Err(_) if msvc => vec![
            "llvm-rc".into(),
            "llvm-rc-18".into(),
            "llvm-rc-19".into(),
            "llvm-rc-17".into(),
        ],
        Err(_) => vec![
            "x86_64-w64-mingw32-windres".into(),
            "windres".into(),
            "llvm-windres".into(),
        ],
    };
    let mut tried = Vec::new();
    for tool in &candidates {
        match Command::new(tool).args(&args).status() {
            Ok(status) if status.success() && compiled.exists() => {
                println!("cargo:rustc-link-arg-bins={}", compiled.display());
                return Ok(());
            }
            Ok(status) => tried.push(format!("{tool} ({status})")),
            Err(e) => tried.push(format!("{tool} ({e})")),
        }
    }
    Err(format!("no resource compiler worked: {}", tried.join(", ")))
}
