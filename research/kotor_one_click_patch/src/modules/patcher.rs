use anyhow::{anyhow, Context, Result};
use configparser::ini::Ini;
use reqwest::blocking::Client;
use reqwest::header::REFERER;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;
use walkdir::WalkDir;

const EXE_PATCH_PAGE_URL: &str = "https://deadlystream.com/files/file/1320-kotor-editable-executable/";
const UI_LAYOUT_WIDTH: u32 = 1024;

struct BinaryPatch {
    name: &'static str,
    sig: &'static str,
    sig_wild: &'static str,
    x_offset: Option<usize>,
    y_offset: Option<usize>,
    z_offset: Option<usize>,
    occur: usize,
    set_x: Option<u32>,
    set_y: Option<u32>,
    set_z: Option<u32>,
}

const BINARY_PATCHES: &[BinaryPatch] = &[
    BinaryPatch {
        name: "Base resolution patch",
        sig: "3D20030000EFEFEFEFEFEF58020000",
        sig_wild: "000001111110000",
        x_offset: Some(1),
        y_offset: Some(11),
        z_offset: None,
        occur: 1,
        set_x: None,
        set_y: None,
        set_z: None,
    },
    BinaryPatch {
        name: "Interface layout 1024",
        sig: "3D00040000B329EFEFEFEFEFEFEFEFEF3D00050000EFEF3D40060000",
        sig_wild: "0000000111111111000001100000",
        x_offset: Some(1),
        y_offset: Some(17),
        z_offset: Some(24),
        occur: 1,
        set_x: Some(UI_LAYOUT_WIDTH),
        set_y: Some(0),
        set_z: Some(0),
    },
    BinaryPatch {
        name: "Movies edit 1",
        sig: "800200007515813DD8D17800E001",
        sig_wild: "00000000000000",
        x_offset: Some(0),
        y_offset: Some(12),
        z_offset: None,
        occur: 1,
        set_x: None,
        set_y: None,
        set_z: None,
    },
    BinaryPatch {
        name: "Movies edit 2",
        sig: "80020000C7442410E001",
        sig_wild: "0000000000",
        x_offset: Some(0),
        y_offset: Some(8),
        z_offset: None,
        occur: 1,
        set_x: None,
        set_y: None,
        set_z: None,
    },
];

#[derive(Clone, Copy, Debug)]
pub struct HudPack {
    pub name: &'static str,
    pub width: u32,
    pub height: u32,
    pub url: &'static str,
}

pub const HUD_PACKS: [HudPack; 6] = [
    HudPack {
        name: "1530x864",
        width: 1530,
        height: 864,
        url: "https://www.wsgf.org/downloads/kotor-1530x864.zip",
    },
    HudPack {
        name: "1440x900",
        width: 1440,
        height: 900,
        url: "https://www.wsgf.org/downloads/kotor-1440x900.zip",
    },
    HudPack {
        name: "1680x1050",
        width: 1680,
        height: 1050,
        url: "https://www.wsgf.org/downloads/kotor-1680x1050.zip",
    },
    HudPack {
        name: "1920x1080",
        width: 1920,
        height: 1080,
        url: "https://www.wsgf.org/downloads/kotor-1920x1080_updated.rar",
    },
    HudPack {
        name: "1920x1200",
        width: 1920,
        height: 1200,
        url: "https://www.wsgf.org/downloads/kotor-1920x1200.zip",
    },
    HudPack {
        name: "2560x1600",
        width: 2560,
        height: 1600,
        url: "https://www.wsgf.org/downloads/kotor-2560x1600.zip",
    },
];

pub struct GamePatcher {
    install_path: String,
}

impl GamePatcher {
    pub fn new(install_path: String) -> Self {
        Self { install_path }
    }

    pub fn validate_installation(&self) -> Result<bool> {
        let exe_path = Path::new(&self.install_path).join("swkotor.exe");
        let ini_path = Path::new(&self.install_path).join("swkotor.ini");

        if !exe_path.exists() {
            return Err(anyhow!("swkotor.exe not found in the specified directory"));
        }

        if !ini_path.exists() {
            return Err(anyhow!("swkotor.ini not found in the specified directory"));
        }

        Ok(true)
    }

    pub fn backup_ini(&self) -> Result<()> {
        let ini_path = Path::new(&self.install_path).join("swkotor.ini");
        let backup_path = Path::new(&self.install_path).join("swkotor.ini.backup");

        if ini_path.exists() && !backup_path.exists() {
            fs::copy(&ini_path, &backup_path)?;
        }

        Ok(())
    }

    pub fn apply_exe_patch(&self, width: u32, height: u32) -> Result<()> {
        let temp_dir = TempDir::new().context("Failed to create temporary directory")?;
        let download_path = temp_dir.path().join("kotor_exe_patch_download");
        download_exe_patch_file(&download_path)?;

        let extract_dir = temp_dir.path().join("kotor_exe_patch_extracted");
        fs::create_dir_all(&extract_dir)?;
        extract_archive(&download_path, &extract_dir)?;
        let root = normalize_extracted_root(&extract_dir)?;
        let extracted_exe = find_swkotor_exe(&root)?;

        let target_exe = Path::new(&self.install_path).join("swkotor.exe");
        let backup_path = create_unique_backup(&target_exe)?;
        fs::copy(&extracted_exe, &target_exe)
            .with_context(|| format!("Failed to copy {:?}", extracted_exe))?;

        if let Err(err) = apply_binary_patches(&target_exe, width, height) {
            let _ = fs::copy(&backup_path, &target_exe);
            return Err(err).context("Failed to apply binary patch to swkotor.exe");
        }

        Ok(())
    }

    pub fn patch_resolution(&self, width: u32, height: u32) -> Result<()> {
        let ini_path = Path::new(&self.install_path).join("swkotor.ini");

        if !ini_path.exists() {
            return Err(anyhow!("swkotor.ini not found"));
        }

        let mut ini = Ini::new();
        let _ = ini.load(&*ini_path.to_string_lossy());

        let section = "Graphics Options";
        let width_str = width.to_string();
        let height_str = height.to_string();

        let current_width = ini.get(section, "Width");
        let current_height = ini.get(section, "Height");

        let width_matches = current_width.as_deref() == Some(width_str.as_str());
        let height_matches = current_height.as_deref() == Some(height_str.as_str());

        if width_matches && height_matches {
            return Ok(());
        }

        // Update existing values when they differ, or add them when missing.
        ini.set(section, "Width", Some(width_str));
        ini.set(section, "Height", Some(height_str));
        ini.write(&*ini_path.to_string_lossy())?;

        Ok(())
    }

    pub fn apply_hud_pack(&self, pack: HudPack) -> Result<()> {
        let temp_dir = TempDir::new().context("Failed to create temporary directory")?;
        let download_path = temp_dir.path().join("kotor_hud_pack_download");
        download_file(pack.url, &download_path)?;

        let extract_dir = temp_dir.path().join("kotor_hud_pack_extracted");
        fs::create_dir_all(&extract_dir)?;
        extract_archive(&download_path, &extract_dir)?;
        let root = normalize_extracted_root(&extract_dir)?;
        let override_dir = Path::new(&self.install_path).join("Override");
        fs::create_dir_all(&override_dir)?;
        let hud_source = find_override_source(&root).unwrap_or_else(|| root.clone());

        copy_dir_recursive(&hud_source, &override_dir)
            .context("Failed to copy HUD files into the Override directory")?;

        Ok(())
    }

    pub fn restore_backup(&self) -> Result<()> {
        let ini_path = Path::new(&self.install_path).join("swkotor.ini");
        let backup_path = Path::new(&self.install_path).join("swkotor.ini.backup");

        if backup_path.exists() {
            fs::copy(&backup_path, &ini_path)?;
            Ok(())
        } else {
            Err(anyhow!("No backup file found"))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArchiveType {
    Zip,
    Rar,
    SevenZ,
    Exe,
    Unknown,
}

fn download_file(url: &str, destination: &Path) -> Result<()> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }

    let client = Client::builder()
        .user_agent("kotor-patcher/0.1.0")
        .build()
        .context("Failed to build HTTP client")?;

    let response_result = client
        .get(url)
        .send()
        .with_context(|| format!("Failed to download {}", url))
        .and_then(|response| {
            response
                .error_for_status()
                .with_context(|| format!("Download failed for {}", url))
        });

    let mut response = match response_result {
        Ok(response) => response,
        Err(primary_err) => {
            if try_download_with_curl(url, destination)? {
                return Ok(());
            }
            return Err(primary_err);
        }
    };

    let mut file = File::create(destination)
        .with_context(|| format!("Failed to create file {:?}", destination))?;
    io::copy(&mut response, &mut file)?;
    file.flush()?;
    Ok(())
}

fn try_download_with_curl(url: &str, destination: &Path) -> Result<bool> {
    if !url.contains("wsgf.org/downloads/") {
        return Ok(false);
    }

    let destination_str = destination.to_string_lossy().to_string();
    let commands = ["curl", "curl.exe"];

    for cmd in commands {
        let status = Command::new(cmd)
            .args([
                "-L",
                "--fail",
                "--silent",
                "--show-error",
                "-A",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/<IP> Safari/537.36",
                "-e",
                "https://www.wsgf.org/article/star-wars-knights-old-republic",
                "-o",
                &destination_str,
                url,
            ])
            .status();

        match status {
            Ok(result) if result.success() => return Ok(true),
            Ok(_) => continue,
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(err) => return Err(anyhow!("{} failed while downloading {}: {}", cmd, url, err)),
        }
    }

    Ok(false)
}

fn download_exe_patch_file(destination: &Path) -> Result<()> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }

    let client = Client::builder()
        .cookie_store(true)
        .user_agent("kotor-patcher/0.1.0")
        .build()
        .context("Failed to build HTTP client")?;

    let page_html = client
        .get(EXE_PATCH_PAGE_URL)
        .send()
        .with_context(|| format!("Failed to open {}", EXE_PATCH_PAGE_URL))?
        .error_for_status()
        .with_context(|| format!("Failed to load {}", EXE_PATCH_PAGE_URL))?
        .text()
        .context("Failed to read EXE patch page")?;

    let csrf_key = extract_csrf_key(&page_html).ok_or_else(|| {
        anyhow!("Could not find a csrfKey on the EXE patch download page")
    })?;
    let download_url = format!("{EXE_PATCH_PAGE_URL}?do=download&csrfKey={csrf_key}");

    let mut response = client
        .get(&download_url)
        .header(REFERER, EXE_PATCH_PAGE_URL)
        .send()
        .with_context(|| format!("Failed to download {}", download_url))?
        .error_for_status()
        .with_context(|| format!("Download failed for {}", download_url))?;

    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if content_type.contains("text/html") {
        return Err(anyhow!(
            "EXE download returned HTML instead of an archive/executable"
        ));
    }

    let mut file = File::create(destination)
        .with_context(|| format!("Failed to create file {:?}", destination))?;
    io::copy(&mut response, &mut file)?;
    file.flush()?;
    Ok(())
}

fn extract_csrf_key(page_html: &str) -> Option<String> {
    let marker = "csrfKey: \"";
    let start = page_html.find(marker)? + marker.len();
    let tail = &page_html[start..];
    let end = tail.find('"')?;
    Some(tail[..end].to_string())
}

fn detect_archive_type(path: &Path) -> Result<ArchiveType> {
    let mut file = File::open(path)?;
    let mut buffer = [0u8; 8];
    let bytes_read = file.read(&mut buffer)?;

    if bytes_read >= 4 && &buffer[0..4] == b"PK\x03\x04" {
        return Ok(ArchiveType::Zip);
    }
    if bytes_read >= 4 && &buffer[0..4] == b"Rar!" {
        return Ok(ArchiveType::Rar);
    }
    if bytes_read >= 6 && &buffer[0..6] == b"7z\xBC\xAF\x27\x1C" {
        return Ok(ArchiveType::SevenZ);
    }
    if bytes_read >= 2 && &buffer[0..2] == b"MZ" {
        return Ok(ArchiveType::Exe);
    }

    Ok(ArchiveType::Unknown)
}

fn extract_archive(archive_path: &Path, destination: &Path) -> Result<()> {
    let archive_type = detect_archive_type(archive_path)?;
    match archive_type {
        ArchiveType::Zip => extract_zip(archive_path, destination),
        ArchiveType::Rar | ArchiveType::SevenZ => extract_with_external_tool(archive_path, destination),
        ArchiveType::Exe => {
            let exe_path = destination.join("swkotor.exe");
            fs::copy(archive_path, exe_path)?;
            Ok(())
        }
        ArchiveType::Unknown => Err(anyhow!(
            "Unsupported archive format for {:?}",
            archive_path
        )),
    }
}

fn extract_zip(archive_path: &Path, destination: &Path) -> Result<()> {
    let file = File::open(archive_path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let outpath = destination.join(entry.mangled_name());

        if entry.is_dir() {
            fs::create_dir_all(&outpath)?;
        } else {
            if let Some(parent) = outpath.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut outfile = File::create(&outpath)?;
            io::copy(&mut entry, &mut outfile)?;
        }
    }

    Ok(())
}

fn extract_with_external_tool(archive_path: &Path, destination: &Path) -> Result<()> {
    let mut last_error: Option<anyhow::Error> = None;
    let archive_str = archive_path.to_string_lossy().to_string();
    let dest_str = destination.to_string_lossy().to_string();

    let commands = ["tar", "7z", "7za", "7zr", "unrar"];
    for cmd in commands {
        let status_result = match cmd {
            "tar" => Command::new(cmd)
                .args(["-xf", &archive_str, "-C", &dest_str])
                .status(),
            "unrar" => Command::new(cmd)
                .args(["x", "-y", &archive_str, &dest_str])
                .status(),
            _ => Command::new(cmd)
                .args(["x", "-y", &archive_str, &format!("-o{}", dest_str)])
                .status(),
        };

        match status_result {
            Ok(status) if status.success() => return Ok(()),
            Ok(status) => {
                last_error = Some(anyhow!("{} exited with status {}", cmd, status));
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                continue;
            }
            Err(err) => {
                last_error = Some(anyhow!("{} failed: {}", cmd, err));
            }
        }
    }

    Err(last_error.unwrap_or_else(|| {
        anyhow!("No extraction tool found (tar/7z/7za/7zr/unrar) in PATH")
    }))
}

fn normalize_extracted_root(dir: &Path) -> Result<PathBuf> {
    let mut entries: Vec<_> = fs::read_dir(dir)?
        .filter_map(|entry| entry.ok())
        .collect();

    if entries.len() == 1 {
        let entry = entries.remove(0);
        if entry.file_type()?.is_dir() {
            return Ok(entry.path());
        }
    }

    Ok(dir.to_path_buf())
}

fn find_override_source(root: &Path) -> Option<PathBuf> {
    for entry in WalkDir::new(root)
        .min_depth(0)
        .max_depth(3)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_dir()
            && entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case("override")
        {
            return Some(entry.path().to_path_buf());
        }
    }

    None
}

fn find_swkotor_exe(root: &Path) -> Result<PathBuf> {
    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            let name = entry.file_name().to_string_lossy();
            if name.eq_ignore_ascii_case("swkotor.exe") {
                return Ok(entry.path().to_path_buf());
            }
        }
    }

    Err(anyhow!("swkotor.exe not found in extracted files"))
}

fn copy_dir_recursive(source: &Path, destination: &Path) -> Result<()> {
    for entry in WalkDir::new(source).into_iter().filter_map(|e| e.ok()) {
        let relative = entry
            .path()
            .strip_prefix(source)
            .context("Failed to compute relative path")?;
        let dest_path = destination.join(relative);

        if entry.file_type().is_dir() {
            fs::create_dir_all(&dest_path)?;
        } else {
            if let Some(parent) = dest_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(entry.path(), &dest_path)?;
        }
    }

    Ok(())
}

fn create_unique_backup(path: &Path) -> Result<PathBuf> {
    if !path.exists() {
        return Err(anyhow!("File not found for backup: {:?}", path));
    }

    let base = format!("{}.backup", path.display());
    let candidate = PathBuf::from(&base);
    if !candidate.exists() {
        fs::copy(path, &candidate)?;
        return Ok(candidate);
    }

    for index in 1..=999 {
        let numbered = format!("{}.{}", base, index);
        let candidate_path = PathBuf::from(&numbered);
        if !candidate_path.exists() {
            fs::copy(path, &candidate_path)?;
            return Ok(candidate_path);
        }
    }

    Err(anyhow!("Too many backups exist for {:?}", path))
}

fn apply_binary_patches(exe_path: &Path, width: u32, height: u32) -> Result<()> {
    let mut data = fs::read(exe_path).with_context(|| format!("Failed to read {:?}", exe_path))?;

    for patch in BINARY_PATCHES {
        apply_binary_patch(&mut data, patch, width, height)?;
    }

    fs::write(exe_path, data).with_context(|| format!("Failed to write {:?}", exe_path))?;
    Ok(())
}

fn apply_binary_patch(
    data: &mut [u8],
    patch: &BinaryPatch,
    width: u32,
    height: u32,
) -> Result<()> {
    let sig_bytes = hex_to_bytes(patch.sig)
        .with_context(|| format!("Invalid signature hex for {}", patch.name))?;
    let wild = parse_wildcards(patch.sig_wild)
        .with_context(|| format!("Invalid wildcard mask for {}", patch.name))?;

    if sig_bytes.len() != wild.len() {
        return Err(anyhow!(
            "Signature/wildcard length mismatch for {}",
            patch.name
        ));
    }

    let match_start = find_signature(data, &sig_bytes, &wild, patch.occur).with_context(|| {
        format!(
            "Signature not found for {} (patch requires KOTOR 1.03 and a clean executable)",
            patch.name
        )
    })?;

    let value_x = patch.set_x.unwrap_or(width);
    let value_y = patch.set_y.unwrap_or(height);
    let value_z = patch.set_z.unwrap_or(height);

    if let Some(offset) = patch.x_offset {
        write_le_u32(data, match_start + offset, value_x)
            .with_context(|| format!("Failed to patch X value for {}", patch.name))?;
    }
    if let Some(offset) = patch.y_offset {
        write_le_u32(data, match_start + offset, value_y)
            .with_context(|| format!("Failed to patch Y value for {}", patch.name))?;
    }
    if let Some(offset) = patch.z_offset {
        write_le_u32(data, match_start + offset, value_z)
            .with_context(|| format!("Failed to patch Z value for {}", patch.name))?;
    }

    Ok(())
}

fn find_signature(
    data: &[u8],
    sig: &[u8],
    wild: &[bool],
    occur: usize,
) -> Result<usize> {
    if sig.is_empty() || data.len() < sig.len() {
        return Err(anyhow!("Invalid signature length"));
    }

    let mut matches = 0usize;
    for i in 0..=data.len() - sig.len() {
        let mut ok = true;
        for j in 0..sig.len() {
            if !wild[j] && data[i + j] != sig[j] {
                ok = false;
                break;
            }
        }
        if ok {
            matches += 1;
            if matches == occur {
                return Ok(i);
            }
        }
    }

    Err(anyhow!("Signature occurrence not found"))
}

fn hex_to_bytes(hex: &str) -> Result<Vec<u8>> {
    let cleaned = hex.replace(' ', "");
    if cleaned.len() % 2 != 0 {
        return Err(anyhow!("Hex string has odd length"));
    }

    let mut out = Vec::with_capacity(cleaned.len() / 2);
    let chars: Vec<_> = cleaned.as_bytes().to_vec();
    for i in (0..chars.len()).step_by(2) {
        let byte = std::str::from_utf8(&chars[i..i + 2])?;
        let value = u8::from_str_radix(byte, 16)?;
        out.push(value);
    }
    Ok(out)
}

fn parse_wildcards(mask: &str) -> Result<Vec<bool>> {
    let mut out = Vec::with_capacity(mask.len());
    for ch in mask.chars() {
        match ch {
            '0' => out.push(false),
            '1' => out.push(true),
            _ => return Err(anyhow!("Invalid wildcard character: {}", ch)),
        }
    }
    Ok(out)
}

fn write_le_u32(data: &mut [u8], offset: usize, value: u32) -> Result<()> {
    let end = offset + 4;
    if end > data.len() {
        return Err(anyhow!("Write out of bounds"));
    }
    let bytes = value.to_le_bytes();
    data[offset..end].copy_from_slice(&bytes);
    Ok(())
}
