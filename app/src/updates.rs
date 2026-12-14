use crate::errors::{AppError, Result};
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};

const LATEST_RELEASE: &str = "https://api.github.com/repos/MariaDSalazar/officego/releases/latest";
const GITHUB_JSON: &str = "application/vnd.github+json";
/// The NSIS installer; the portable executable and the PowerShell files ship beside it.
const INSTALLER_SUFFIX: &str = "-setup.exe";
/// Tauri's NSIS uninstaller sits next to the installed app and never next to the portable one.
const UNINSTALLER: &str = "uninstall.exe";
/// Passive progress window, update mode that keeps the shortcuts, and OfficeGo reopened when done.
const INSTALLER_UPDATE_ARGS: [&str; 3] = ["/P", "/UPDATE", "/R"];
const UPDATE_FOLDER: &str = "OfficeGo-update";
const SHA256_PREFIX: &str = "sha256:";
/// The publisher's Ed25519 signature of the installer's SHA-256, uploaded beside it after each release.
const SIGNATURE_SUFFIX: &str = ".sig";
/// The public half of the signing key; the private half stays on the publisher's computer.
const UPDATE_KEY: &[u8; 32] = include_bytes!("../installer/firma-officego.pub");
/// How a line of the release notes, which are `CHANGELOG.md`, starts a change.
const BULLET: &str = "- ";
const CODE_MARK: char = '`';
const CHECK_TIMEOUT: Duration = Duration::from_secs(10);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const USER_AGENT: &str = concat!("officego/", env!("CARGO_PKG_VERSION"));

/// A published version newer than the running one.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub version: String,
    pub notes_url: String,
    /// What the version brings, as its release notes list it.
    pub highlights: Vec<String>,
    /// Whether this copy was installed and can update itself; a portable one opens the release page.
    pub installable: bool,
    #[serde(skip)]
    installer_url: String,
    #[serde(skip)]
    signature_url: String,
    #[serde(skip)]
    size: u64,
    #[serde(skip)]
    sha256: Option<String>,
}

#[derive(Deserialize)]
struct ReleaseAnswer {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    assets: Vec<AssetAnswer>,
}

#[derive(Deserialize)]
struct AssetAnswer {
    name: String,
    browser_download_url: String,
    size: u64,
    digest: Option<String>,
}

fn version_numbers(version: &str) -> Vec<u64> {
    version.trim_start_matches('v').split('.').map(|part| part.parse().unwrap_or(0)).collect()
}

fn is_newer(candidate: &str, current: &str) -> bool {
    version_numbers(candidate) > version_numbers(current)
}

pub fn installed() -> bool {
    std::env::current_exe().is_ok_and(|exe| exe.with_file_name(UNINSTALLER).exists())
}

/// The release when it is newer and its installer is already signed; until then it is not offered.
fn newer_release(answer: ReleaseAnswer, current: &str, installable: bool) -> Option<Release> {
    let installer = answer.assets.iter().find(|asset| asset.name.to_lowercase().ends_with(INSTALLER_SUFFIX))?;
    let signature = answer.assets.iter().find(|asset| asset.name == format!("{}{SIGNATURE_SUFFIX}", installer.name))?;
    is_newer(&answer.tag_name, current).then(|| Release {
        version: answer.tag_name.trim_start_matches('v').to_string(),
        notes_url: answer.html_url.clone(),
        highlights: answer.body.as_deref().map(highlights).unwrap_or_default(),
        installable,
        installer_url: installer.browser_download_url.clone(),
        signature_url: signature.browser_download_url.clone(),
        size: installer.size,
        sha256: installer.digest.as_deref().and_then(|digest| digest.strip_prefix(SHA256_PREFIX).map(str::to_lowercase)),
    })
}

fn client(timeout: Duration) -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder().timeout(timeout).user_agent(USER_AGENT).build()?)
}

/// The latest GitHub release when it is newer than this app and ships an installer.
pub async fn latest() -> Result<Option<Release>> {
    let answer: ReleaseAnswer =
        client(CHECK_TIMEOUT)?.get(LATEST_RELEASE).header(reqwest::header::ACCEPT, GITHUB_JSON).send().await?.error_for_status()?.json().await?;
    Ok(newer_release(answer, CURRENT_VERSION, installed()))
}

/// The bullets of the release notes, in their order and without Markdown code marks.
fn highlights(notes: &str) -> Vec<String> {
    notes.lines().filter_map(|line| line.trim().strip_prefix(BULLET)).map(|change| change.replace(CODE_MARK, "")).collect()
}

fn signed(digest: &[u8], signature: &[u8], key: &[u8; 32]) -> bool {
    let (Ok(key), Ok(signature)) = (VerifyingKey::from_bytes(key), Signature::from_slice(signature)) else { return false };
    key.verify_strict(digest, &signature).is_ok()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Downloads the installer into `dir`, reporting the share done (0-1), and checks its SHA-256 and signature.
pub async fn download(release: &Release, dir: &Path, mut progress: impl FnMut(f64)) -> Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(format!("OfficeGo-{}{INSTALLER_SUFFIX}", release.version));
    let mut response = client(DOWNLOAD_TIMEOUT)?.get(&release.installer_url).send().await?.error_for_status()?;
    let mut file = std::fs::File::create(&path)?;
    let mut hash = Sha256::new();
    let mut received = 0u64;
    while let Some(chunk) = response.chunk().await? {
        file.write_all(&chunk)?;
        hash.update(&chunk);
        received += chunk.len() as u64;
        progress(received as f64 / release.size.max(1) as f64);
    }
    file.flush()?;
    drop(file);
    let digest = hash.finalize();
    let signature = client(CHECK_TIMEOUT)?.get(&release.signature_url).send().await?.error_for_status()?.bytes().await?;
    let intact =
        received == release.size && release.sha256.as_deref().is_none_or(|expected| hex(&digest) == expected) && signed(&digest, &signature, UPDATE_KEY);
    if !intact {
        std::fs::remove_file(&path)?;
        return Err(AppError::BadDownload);
    }
    Ok(path)
}

/// Downloads the newer installer and starts it over this copy, which has to close right after.
pub async fn install(release: &Release, progress: impl FnMut(f64)) -> Result<()> {
    let installer = download(release, &std::env::temp_dir().join(UPDATE_FOLDER), progress).await?;
    std::process::Command::new(installer).args(INSTALLER_UPDATE_ARGS).spawn()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    use serde_json::json;

    /// The publisher key's signature, made with `openssl pkeyutl -rawin`, of the SHA-256 of "OfficeGo".
    const PUBLISHER_SAMPLE: &str =
        "868e175f13434633edce381827d5e7b779000403e149dfcd0109b7322b5003620f89053277fbf0aab0e97a0654a4b0239ccf57e57ea9eec67519ed2a76f56709";

    fn answer(tag: &str, asset: &str) -> ReleaseAnswer {
        serde_json::from_value(json!({
            "tag_name": tag,
            "html_url": "https://github.com/MariaDSalazar/officego/releases/tag/v2.4.0",
            "body": "- Se arreglo la clave\r\n- Se cambio el `configuration.xml`\r\n",
            "assets": [
                { "name": "OfficeGo-portable.exe", "browser_download_url": "https://example.com/portable", "size": 1, "digest": null },
                { "name": asset, "browser_download_url": "https://example.com/installer", "size": 3, "digest": "sha256:ABC" },
                { "name": format!("{asset}.sig"), "browser_download_url": "https://example.com/signature", "size": 64, "digest": null }
            ]
        }))
        .unwrap()
    }

    #[test]
    fn offers_only_newer_releases_with_an_installer() {
        assert!(is_newer("v2.10.0", "2.9.9"));
        assert!(is_newer("v2.4.0", "2.3"));
        assert!(!is_newer("v2.4.0", "2.4.0"));
        assert!(!is_newer("v2.3", "2.4.0"));
        let release = newer_release(answer("v2.5.0", "OfficeGo-setup.exe"), "2.4.0", true).unwrap();
        assert_eq!(
            (release.version.as_str(), release.installer_url.as_str(), release.sha256.as_deref()),
            ("2.5.0", "https://example.com/installer", Some("abc"))
        );
        assert_eq!(release.highlights, ["Se arreglo la clave", "Se cambio el configuration.xml"]);
        assert!(newer_release(answer("v2.5.0", "OfficeGo.ps1"), "2.4.0", true).is_none());
        assert!(newer_release(answer("v2.4.0", "OfficeGo-setup.exe"), "2.4.0", true).is_none());
        let mut unsigned = answer("v2.5.0", "OfficeGo-setup.exe");
        unsigned.assets.retain(|asset| !asset.name.ends_with(SIGNATURE_SUFFIX));
        assert!(newer_release(unsigned, "2.4.0", true).is_none());
    }

    #[test]
    fn accepts_only_the_signature_of_the_same_installer() {
        let key = SigningKey::from_bytes(&[7; 32]);
        let public = key.verifying_key().to_bytes();
        let digest = Sha256::digest(b"OfficeGo-setup.exe");
        let signature = key.sign(&digest).to_bytes();
        assert!(signed(&digest, &signature, &public));
        assert!(!signed(&Sha256::digest(b"otro instalador"), &signature, &public));
        assert!(!signed(&digest, &signature, UPDATE_KEY));
        assert!(!signed(&digest, &signature[..32], &public));
    }

    #[test]
    fn the_publisher_key_verifies_what_openssl_signs() {
        let signature: Vec<u8> = (0..PUBLISHER_SAMPLE.len()).step_by(2).map(|i| u8::from_str_radix(&PUBLISHER_SAMPLE[i..i + 2], 16).unwrap()).collect();
        assert!(signed(&Sha256::digest(b"OfficeGo"), &signature, UPDATE_KEY));
    }

    #[test]
    fn reads_the_bullets_of_the_notes_in_their_order() {
        assert_eq!(highlights("Notas\n- Inicio nuevo\n  - Ajustes\n\nTexto suelto\n- Atajos"), ["Inicio nuevo", "Ajustes", "Atajos"]);
        assert!(highlights("Sin cambios").is_empty());
    }
}
