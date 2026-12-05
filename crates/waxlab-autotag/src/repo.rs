use anyhow::Error;
use serde_json::Value;
#[cfg(feature = "custom-platforms")]
#[cfg(feature = "custom-platforms")]
use std::io::BufWriter;
#[cfg(feature = "custom-platforms")]
use waxlab_shared::Settings;

const MANIFEST_URL: &str = "https://raw.githubusercontent.com/Marekkon5/onetagger-platforms/master/platforms.json";
#[cfg(feature = "custom-platforms")]
const DOWNLOAD_URL: &str = "https://github.com/Marekkon5/onetagger-platforms/releases/download/platforms";

/// Fetch custom platforms manifest
/// TODO: Serialization not implemented right now since it just gets passed to UI
pub fn fetch_manifest() -> Result<Value, Error> {
    Ok(waxlab_shared::http::blocking()
        .build()?
        .get(MANIFEST_URL)
        .send()?
        .json()?)
}

/// Fetch custom platforms repo async version because WS is handled by async runtime
pub async fn fetch_manifest_async() -> Result<Value, Error> {
    Ok(waxlab_shared::http::client()
        .build()?
        .get(MANIFEST_URL)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}

/// Download and install custom platform
#[cfg(not(feature = "custom-platforms"))]
pub fn install_platform(_id: &str, _version: &str, _is_native: bool) -> Result<(), Error> {
    Err(anyhow!("Custom platforms are disabled in this build"))
}

/// Download and install custom platform
#[cfg(feature = "custom-platforms")]
pub fn install_platform(id: &str, version: &str, is_native: bool) -> Result<(), Error> {
    info!("Installing platform {id}@{version}");

    // Generate filename
    let name = format!("{id}_{version}");
    let name = match is_native {
        true => {
            let name = format!("{name}_{}_{}", std::env::consts::OS, std::env::consts::ARCH);
            match std::env::consts::OS {
                "windows" => format!("{name}.dll"),
                "linux" => format!("{name}.so"),
                "macos" => format!("{name}.dylib"),
                // Fallback assume linux
                _ => format!("{name}.so"),
            }
        }
        false => format!("{name}"),
    };

    // Get paths
    let platforms_dir = Settings::get_folder()?.join("platforms");
    let path = platforms_dir.join(&name);

    // Download native
    if is_native {
        waxlab_fs::write_via_temp(waxlab_fs::real(), &path, |tmp| -> Result<(), Error> {
            let mut out = BufWriter::new(std::fs::OpenOptions::new().write(true).create_new(true).open(tmp)?);
            std::io::copy(
                // A platform library is a few MB: more time than an API call
                &mut waxlab_shared::http::blocking()
                    .timeout(std::time::Duration::from_secs(300))
                    .build()?
                    .get(format!("{DOWNLOAD_URL}/{name}"))
                    .send()?
                    .error_for_status()?,
                &mut out,
            )?;
            std::io::Write::flush(&mut out)?;
            Ok(())
        })?;
        return Ok(());
    }

    Ok(())
}
