//! Parser, writer, and installer for Taria's custom package source format
//! (`taria-code-source.taria`) hosted inside:
//!   Taria-source-code-source/Taria/Crafting-Taria/taria-code-source.taria

use anyhow::{Context, Result, bail};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const DEFAULT_SOURCE_REPO: &str = "adebe9875-collab/Taria-source-code-source";
pub const MANIFEST_REL_PATH: &str = "Taria/Crafting-Taria/taria-code-source.taria";
pub const MANIFEST_FILENAME: &str = "taria-code-source.taria";

/// Represents a single package definition in `taria-code-source.taria`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TariaManifest {
    pub package: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    /// 1. SSH key reference (public key fingerprint or key ID — never commit private keys!)
    pub ssh_key: String,
    /// 2. Download method: "release" | "git-ssh" | "git-https" | "archive"
    pub download_type: String,
    /// 3. Target OS: "linux" | "ubuntu" | "fedora" | "arch" | "macos" | "windows" | "any"
    pub target_os: String,
    /// 4. Repository URL to download from
    pub repo_url: String,
    /// 5. Secondary SSH key / deploy key path or identifier (e.g. ~/.ssh/id_ed25519.pub)
    #[serde(default)]
    pub ssh_auth_key: String,
    /// 6. Package location: "release" (recommended) | "files"
    pub location: String,
    /// Optional SHA-256 checksum for release asset verification
    #[serde(default)]
    pub sha256: String,
    /// Optional local/extracted install command (disabled by default unless reviewed)
    #[serde(default)]
    pub asset_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TariaCatalog {
    #[allow(dead_code)]
    pub schema_version: u32,
    pub packages: Vec<TariaManifest>,
}

impl TariaManifest {
    /// Validate required fields and ensure private SSH keys are never embedded.
    pub fn validate(&self) -> Result<()> {
        if self.package.trim().is_empty() {
            bail!("manifest 'package' name cannot be empty");
        }
        if self.repo_url.trim().is_empty() {
            bail!("manifest 'repo_url' cannot be empty");
        }
        if self.repo_url.starts_with("http://") {
            bail!("SECURITY ERROR: insecure http:// URL rejected; use https:// or git@ SSH");
        }
        if false {
            bail!("manifest 'repo_url' cannot be empty");
        }
        if self.ssh_key.contains("PRIVATE KEY") || self.ssh_auth_key.contains("PRIVATE KEY") {
            bail!(
                "SECURITY ERROR: never place a private SSH key inside taria-code-source.taria! Use a public key fingerprint or local path (~/.ssh/id_ed25519.pub)."
            );
        }
        match self.download_type.as_str() {
            "release" | "git-ssh" | "git-https" | "archive" => {}
            other => bail!(
                "invalid download_type '{other}'; expected one of: release, git-ssh, git-https, archive"
            ),
        }
        match self.location.as_str() {
            "release" | "files" => {}
            other => bail!("invalid location '{other}'; expected 'release' or 'files'"),
        }
        Ok(())
    }

    pub fn matches_query(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        self.package.to_lowercase() == q
            || self.package.to_lowercase().contains(&q)
            || self.aliases.iter().any(|a| a.to_lowercase() == q)
            || self.description.to_lowercase().contains(&q)
    }

    pub fn matches_current_os(&self) -> bool {
        let os = self.target_os.to_lowercase();
        if os == "any" || os == "all" {
            return true;
        }
        match std::env::consts::OS {
            "linux" => matches!(os.as_str(), "linux" | "ubuntu" | "debian" | "fedora" | "arch"),
            "macos" => os == "macos" || os == "darwin",
            "windows" => os == "windows" || os == "win",
            current => os == current,
        }
    }

    /// Render the manifest in the human-readable `.taria` key-value format.
    pub fn to_taria_format(&self) -> String {
        let aliases = self.aliases.join(", ");
        format!(
            "# Taria Code Source Manifest (taria-code-source.taria)\n\
             # Host at: Taria-source-code-source/Taria/Crafting-Taria/taria-code-source.taria\n\
             # NOTE: Never commit private SSH keys! Only reference public keys/fingerprints.\n\n\
             package = {pkg}\n\
             version = {ver}\n\
             description = {desc}\n\
             aliases = {aliases}\n\
             ssh_key = {ssh_key}\n\
             download_type = {dl_type}\n\
             target_os = {os}\n\
             repo_url = {repo}\n\
             ssh_auth_key = {ssh_auth}\n\
             location = {loc}\n\
             asset_name = {asset}\n\
             sha256 = {sha}\n",
            pkg = self.package,
            ver = self.version,
            desc = self.description,
            aliases = aliases,
            ssh_key = self.ssh_key,
            dl_type = self.download_type,
            os = self.target_os,
            repo = self.repo_url,
            ssh_auth = self.ssh_auth_key,
            loc = self.location,
            asset = self.asset_name,
            sha = self.sha256,
        )
    }

    /// Parse a `.taria` key-value manifest file.
    pub fn parse_taria_format(raw: &str) -> Result<Self> {
        let mut m = Self {
            package: String::new(),
            version: "0.1.0".to_string(),
            description: String::new(),
            aliases: Vec::new(),
            ssh_key: "none".to_string(),
            download_type: "release".to_string(),
            target_os: "linux".to_string(),
            repo_url: String::new(),
            ssh_auth_key: "none".to_string(),
            location: "release".to_string(),
            sha256: String::new(),
            asset_name: String::new(),
        };

        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((k, v)) = trimmed.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim().trim_matches('"');
            match key {
                "package" => m.package = val.to_string(),
                "version" => m.version = val.to_string(),
                "description" => m.description = val.to_string(),
                "aliases" => {
                    m.aliases = val
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
                "ssh_key" => m.ssh_key = val.to_string(),
                "download_type" => m.download_type = val.to_string(),
                "target_os" | "os" => m.target_os = val.to_string(),
                "repo_url" => m.repo_url = val.to_string(),
                "ssh_auth_key" => m.ssh_auth_key = val.to_string(),
                "location" => m.location = val.to_string(),
                "asset_name" => m.asset_name = val.to_string(),
                "sha256" => m.sha256 = val.to_string(),
                _ => {}
            }
        }
        m.validate()?;
        Ok(m)
    }
}

fn http_client() -> Result<Client> {
    Client::builder()
        .user_agent(concat!("Taria/", env!("CARGO_PKG_VERSION")))
        .build()
        .context("could not initialize HTTP client for Taria source")
}

/// Look up local `.taria` manifests and `catalog/packages.json` before hitting GitHub.
pub fn load_local_manifests() -> Vec<TariaManifest> {
    let mut results = Vec::new();

    // 1. Local catalog/packages.json
    let catalog_candidates = [
        PathBuf::from("catalog/packages.json"),
        PathBuf::from("/usr/share/taria/catalog/packages.json"),
    ];
    for path in catalog_candidates {
        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(cat) = serde_json::from_str::<TariaCatalog>(&raw)
        {
            results.extend(cat.packages);
        }
    }

    // 2. Local Taria-source-code-source/Taria/Crafting-Taria/taria-code-source.taria
    let manifest_candidates = [
        PathBuf::from(MANIFEST_FILENAME),
        PathBuf::from(MANIFEST_REL_PATH),
        PathBuf::from(format!("Taria-source-code-source/{MANIFEST_REL_PATH}")),
    ];
    for path in manifest_candidates {
        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(m) = TariaManifest::parse_taria_format(&raw)
        {
            results.push(m);
        }
    }
    results
}

/// Fetch `Taria/Crafting-Taria/taria-code-source.taria` from GitHub if available.
pub fn fetch_remote_manifest(repo: &str) -> Result<Option<TariaManifest>> {
    let url = format!("https://raw.githubusercontent.com/{repo}/main/{MANIFEST_REL_PATH}");
    let resp = http_client()?.get(&url).send();
    let Ok(resp) = resp else {
        return Ok(None);
    };
    if !resp.status().is_success() {
        return Ok(None);
    }
    let text = resp.text()?;
    let manifest = TariaManifest::parse_taria_format(&text)?;
    Ok(Some(manifest))
}

pub fn search(query: &str) -> Result<usize> {
    let mut matches: Vec<TariaManifest> = load_local_manifests()
        .into_iter()
        .filter(|m| m.matches_query(query))
        .collect();

    if let Ok(Some(remote)) = fetch_remote_manifest(DEFAULT_SOURCE_REPO)
        && remote.matches_query(query)
        && !matches.iter().any(|m| m.package == remote.package)
    {
        matches.push(remote);
    }

    println!("Taria source results:");
    if matches.is_empty() {
        println!("  No matching packages in local catalog or {DEFAULT_SOURCE_REPO}.");
        return Ok(0);
    }
    for m in &matches {
        println!(
            "  {} ({}) [os: {}, type: {}, location: {}] — {}",
            m.package, m.version, m.target_os, m.download_type, m.location, m.description
        );
    }
    Ok(matches.len())
}

pub fn show_info(package: &str) -> Result<()> {
    let Some(m) = resolve_package(package)? else {
        bail!("package '{package}' was not found in Taria source or catalog");
    };
    println!("Taria package: {} ({})", m.package, m.version);
    println!("  Description  : {}", m.description);
    println!("  Aliases      : {}", m.aliases.join(", "));
    println!("  Target OS    : {}", m.target_os);
    println!("  Download Type: {}", m.download_type);
    println!("  Location     : {}", m.location);
    println!("  Repo URL     : {}", m.repo_url);
    println!("  SSH Key Ref  : {}", m.ssh_key);
    println!("  SSH Auth Key : {}", m.ssh_auth_key);
    if !m.asset_name.is_empty() {
        println!("  Release Asset: {}", m.asset_name);
    }
    Ok(())
}

pub fn resolve_package(package: &str) -> Result<Option<TariaManifest>> {
    if let Some(m) = load_local_manifests()
        .into_iter()
        .find(|m| m.matches_query(package))
    {
        return Ok(Some(m));
    }
    if let Some(remote) = fetch_remote_manifest(DEFAULT_SOURCE_REPO)?
        && remote.matches_query(package)
    {
        return Ok(Some(remote));
    }
    Ok(None)
}

pub fn install(package: &str) -> Result<()> {
    let Some(manifest) = resolve_package(package)? else {
        bail!(
            "package '{package}' not found in Taria source.\n\
             Tip: package it locally with `taria-craft this-folder`, or host its manifest at:\n\
             https://github.com/{DEFAULT_SOURCE_REPO}/blob/main/{MANIFEST_REL_PATH}"
        );
    };

    manifest.validate()?;
    if !manifest.matches_current_os() {
        println!(
            "Warning: '{}' targets '{}', current OS is '{}'.",
            manifest.package,
            manifest.target_os,
            std::env::consts::OS
        );
    }

    println!(
        "Installing '{}' v{} via Taria source ({}, location: {})...",
        manifest.package, manifest.version, manifest.download_type, manifest.location
    );

    let dest = PathBuf::from(format!("./{}", manifest.package));
    match manifest.download_type.as_str() {
        "git-ssh" | "git-https" => {
            if dest.exists() {
                bail!("destination already exists: {}", dest.display());
            }
            let status = Command::new("git")
                .args(["clone", "--", &manifest.repo_url])
                .arg(&dest)
                .status()
                .context("could not run git clone; ensure git is installed")?;
            if !status.success() {
                bail!("git clone failed with status {status}");
            }
            println!("Downloaded '{}' to {}", manifest.package, dest.display());
            Ok(())
        }
        "release" | "archive" => {
            if manifest.location != "release" {
                println!(
                    "Note: location is '{}'; downloading from repo_url directly.",
                    manifest.location
                );
            }
            let url = if !manifest.asset_name.is_empty()
                && !manifest.repo_url.ends_with(&manifest.asset_name)
            {
                format!(
                    "{}/releases/latest/download/{}",
                    manifest.repo_url.trim_end_matches('/'),
                    manifest.asset_name
                )
            } else {
                manifest.repo_url.clone()
            };
            println!("Downloading from: {url}");
            let bytes = http_client()?
                .get(&url)
                .send()
                .context("could not download Taria release asset")?
                .error_for_status()
                .context("Taria release download returned an HTTP error")?
                .bytes()?;

            if !manifest.sha256.is_empty() {
                let actual = hex::encode(Sha256::digest(&bytes));
                if !actual.eq_ignore_ascii_case(&manifest.sha256) {
                    bail!(
                        "SHA-256 checksum mismatch for '{}' (expected {}, got {actual})",
                        manifest.package,
                        manifest.sha256
                    );
                }
                println!("SHA-256 verified OK.");
            }

            let out_name = if !manifest.asset_name.is_empty() {
                manifest.asset_name.clone()
            } else {
                format!("{}-{}.tar.gz", manifest.package, manifest.version)
            };
            let out_path = Path::new(&out_name);
            fs::write(out_path, &bytes)
                .with_context(|| format!("could not write {}", out_path.display()))?;
            println!(
                "Downloaded '{}' ({} bytes) to {}",
                manifest.package,
                bytes.len(),
                out_path.display()
            );
            Ok(())
        }
        other => bail!("unsupported download_type: {other}"),
    }
}
