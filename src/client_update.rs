//! Client updates the Taqat platform approves (AGENTS.md, "Automatic updates").
//!
//! The platform names one release per platform with its SHA-256, as the owner saved them in
//! its console. A device moves only to that exact file, and only when it was itself built
//! from a release tag: CI sets `ATYAF_RELEASE_TAG` on tag builds, so other builds never update.
//! Windows installs it silently from the service (`crate::updater`); Android downloads it here
//! and opens the system installer (`flutter/lib/mobile/client_update.dart`).

use hbb_common::{anyhow::anyhow, bail, config, log, ResultType};
use serde_derive::Deserialize;
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
};

const RELEASE_DOWNLOAD_PREFIX: &str =
    "https://github.com/mahmoudps/atyaf-remote/releases/download/";
const MAX_ANSWER_BYTES: u64 = 64 * 1024;
const MAX_RELEASE_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ApprovedRelease {
    pub version: String,
    pub url: String,
    pub sha256: String,
}

#[derive(Debug, Deserialize)]
struct Answer {
    windows: Option<ApprovedRelease>,
    android: Option<ApprovedRelease>,
}

/// The release tag this build was made from, or `None` for a build without one.
fn release_tag() -> Option<&'static str> {
    option_env!("ATYAF_RELEASE_TAG").filter(|tag| !tag.is_empty())
}

/// The release asset of each platform; the same names as in `.github/workflows/build.yml`.
fn asset_name(platform: &str) -> Option<&'static str> {
    match platform {
        "windows" => Some("AtyafRemote-x86_64.exe"),
        "android" => Some("AtyafRemote-aarch64.apk"),
        _ => None,
    }
}

fn is_release_tag(version: &str) -> bool {
    version.len() > 1
        && version.len() <= 64
        && version.starts_with('v')
        && version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
}

/// The release this device must move to: `None` when the platform approved nothing, when the
/// approved release is the running one, or when this build has no tag. A malformed answer, or
/// one that names a file other than our own release asset, is an error.
fn pending_release(
    answer: &[u8],
    platform: &str,
    current: Option<&str>,
) -> ResultType<Option<ApprovedRelease>> {
    let (Some(current), Some(asset)) = (current, asset_name(platform)) else {
        return Ok(None);
    };
    let answer: Answer = serde_json::from_slice(answer)?;
    let release = if platform == "windows" {
        answer.windows
    } else {
        answer.android
    };
    let Some(release) = release else {
        return Ok(None);
    };
    if !is_release_tag(&release.version) {
        bail!(
            "approved version {:?} is not a release tag",
            release.version
        );
    }
    let expected_url = format!("{RELEASE_DOWNLOAD_PREFIX}{}/{asset}", release.version);
    if release.url != expected_url {
        bail!("approved url {} is not {}", release.url, expected_url);
    }
    if release.sha256.len() != 64
        || !release
            .sha256
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        bail!("approved sha256 is not 64 lowercase hex characters");
    }
    Ok((release.version != current).then_some(release))
}

fn answer_url() -> String {
    // The platform answers on the client's built-in rendezvous host.
    let server = config::RENDEZVOUS_SERVERS[0];
    let host = server.split(':').next().unwrap_or(server);
    format!("https://{host}/api/v1/remote-support/client")
}

/// Asks the platform which release this platform must run. A 404 means the platform does not
/// serve approvals (yet): nothing to do.
pub fn fetch_pending_release() -> ResultType<Option<ApprovedRelease>> {
    let Some(current) = release_tag() else {
        log::info!("client update: this build has no release tag, it never updates");
        return Ok(None);
    };
    let url = answer_url();
    let client = crate::hbbs_http::create_http_client_with_url_strict(&url)?;
    let response = client.get(&url).send()?;
    let status = response.status();
    if status.as_u16() == 404 {
        log::info!("client update: {url} answers 404, nothing approved");
        return Ok(None);
    }
    if !status.is_success() {
        bail!("{url} answered {status}");
    }
    let mut answer = Vec::new();
    response
        .take(MAX_ANSWER_BYTES + 1)
        .read_to_end(&mut answer)?;
    if answer.len() as u64 > MAX_ANSWER_BYTES {
        bail!("{url} answered more than {MAX_ANSWER_BYTES} bytes");
    }
    let pending = pending_release(&answer, std::env::consts::OS, Some(current))?;
    match &pending {
        Some(release) => log::info!(
            "client update: {current} runs, {} is approved",
            release.version
        ),
        None => log::info!("client update: {current} runs, nothing else is approved"),
    }
    Ok(pending)
}

/// Downloads the release into a new file in `dir` and checks its SHA-256 before returning
/// the file; on any failure the file is removed.
pub fn download_release(release: &ApprovedRelease, dir: &Path) -> ResultType<PathBuf> {
    let path = dir.join(format!(
        "atyafremote-update-{}-{:016x}-{}",
        std::process::id(),
        hbb_common::rand::random::<u64>(),
        asset_name(std::env::consts::OS).unwrap_or("download")
    ));
    // create_new: never follow or reuse a file someone else placed at this path.
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)?;
    log::info!(
        "client update: downloading {} to {}",
        release.url,
        path.display()
    );
    let result = (|| -> ResultType<()> {
        let client = crate::hbbs_http::create_http_client_with_url_strict(&release.url)?;
        let response = client.get(&release.url).send()?;
        if !response.status().is_success() {
            bail!("{} answered {}", release.url, response.status());
        }
        let written = std::io::copy(&mut response.take(MAX_RELEASE_BYTES + 1), &mut file)?;
        if written > MAX_RELEASE_BYTES {
            bail!("{} is larger than {MAX_RELEASE_BYTES} bytes", release.url);
        }
        file.flush()?;
        crate::update_hash::verify_sha256_reader(&mut file, &release.sha256)
            .map_err(|e| anyhow!("{} failed its SHA-256 check: {e:?}", release.url))
    })();
    if let Err(e) = result {
        drop(file);
        if let Err(remove) = std::fs::remove_file(&path) {
            log::warn!("client update: cannot remove {}: {remove}", path.display());
        }
        return Err(e);
    }
    log::info!(
        "client update: {} passed its SHA-256 check",
        release.version
    );
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "580b390958b366f5bcf2bf8c26c79a72559162e619308ccf60e9ea279e030d3a";

    fn answer(version: &str, url: &str, sha256: &str) -> Vec<u8> {
        serde_json::json!({
            "windows": {"version": version, "url": url, "sha256": sha256},
            "android": null,
        })
        .to_string()
        .into_bytes()
    }

    fn url(version: &str) -> String {
        format!("{RELEASE_DOWNLOAD_PREFIX}{version}/AtyafRemote-x86_64.exe")
    }

    #[test]
    fn client_update_moves_only_to_our_approved_asset() {
        let ok = answer("v1.5.4-5", &url("v1.5.4-5"), SHA);
        let release = pending_release(&ok, "windows", Some("v1.5.4-4")).unwrap();
        assert_eq!(release.map(|r| r.version), Some("v1.5.4-5".to_owned()));
        // The running release, a build without a tag, and a platform with nothing approved.
        assert!(pending_release(&ok, "windows", Some("v1.5.4-5"))
            .unwrap()
            .is_none());
        assert!(pending_release(&ok, "windows", None).unwrap().is_none());
        assert!(pending_release(&ok, "android", Some("v1.5.4-4"))
            .unwrap()
            .is_none());
        assert!(pending_release(b"{}", "windows", Some("v1.5.4-4"))
            .unwrap()
            .is_none());
        // Anything but our own release asset, a bad tag or hash, or a body that is not JSON.
        for bad in [
            answer("v1.5.4-5", &url("v1.5.4-6"), SHA),
            answer(
                "v1.5.4-5",
                &url("v1.5.4-5").replace("mahmoudps", "rustdesk"),
                SHA,
            ),
            answer("v1.5.4-5", &url("v1.5.4-5").replace("https", "http"), SHA),
            answer("1.5.4-5", &url("1.5.4-5"), SHA),
            answer("v1/../x", &url("v1/../x"), SHA),
            answer("v1.5.4-5", &url("v1.5.4-5"), &SHA.to_uppercase()),
            answer("v1.5.4-5", &url("v1.5.4-5"), &SHA[1..]),
            b"<html>not found</html>".to_vec(),
        ] {
            assert!(pending_release(&bad, "windows", Some("v1.5.4-4")).is_err());
        }
    }
}
