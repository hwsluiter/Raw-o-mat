//! Raw-o-mat workflow: import from card, filing types (S/E/P), rule based move
//! into the archive, trash with grace period, import book and duplicate check.
//! Everything lives in this module so upstream RapidRAW code stays mergeable.

pub mod book;
pub mod config;
pub mod filing;
pub mod import;
pub mod inventory;
pub mod relocate;
pub mod rezeptbuch;
pub mod stilapp;
pub mod trash;

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Tag prefix in `.rrdata` sidecars that stores the filing type, e.g.
/// `ablage:E:Hochzeit Anna` or `ablage:P:Portale`. Standard = no tag.
pub const FILING_TAG_PREFIX: &str = "ablage:";

const SIDECAR_SUFFIXES: &[&str] = &[".xmp", ".rrdata", ".rrexif"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Raw,
    Jpg,
}

pub fn image_kind(path: &Path) -> Option<Kind> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    if ext == "jpg" || ext == "jpeg" {
        return Some(Kind::Jpg);
    }
    if crate::decode::formats::is_raw_file(path) {
        return Some(Kind::Raw);
    }
    None
}

/// For a sidecar file name returns the name it belongs to, e.g.
/// `P1.RW2.xmp` -> `P1.RW2`, `P1.xmp` -> `P1`.
pub fn sidecar_base(name: &str) -> Option<&str> {
    let lower = name.to_ascii_lowercase();
    for s in SIDECAR_SUFFIXES {
        if lower.ends_with(s) && name.len() > s.len() {
            return Some(&name[..name.len() - s.len()]);
        }
    }
    None
}

pub fn stem_of(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 => &name[..i],
        _ => name,
    }
}

/// One image file with the sidecars that travel with it.
#[derive(Clone, Debug)]
pub struct Member {
    pub path: PathBuf,
    pub kind: Kind,
    pub sidecars: Vec<PathBuf>,
}

/// A group: files with the same base name (RAW + JPG + sidecars).
#[derive(Clone, Debug, Default)]
pub struct Group {
    pub stem: String,
    pub members: Vec<Member>,
    /// Sidecars like `P1.xmp` that belong to the whole group.
    pub loose: Vec<PathBuf>,
}

impl Group {
    pub fn has(&self, kind: Kind) -> bool {
        self.members.iter().any(|m| m.kind == kind)
    }
}

pub struct FolderScan {
    pub groups: Vec<Group>,
    pub foreign: Vec<PathBuf>,
}

/// Groups all image files directly inside `dir` (not recursive).
pub fn scan_folder(dir: &Path) -> std::io::Result<FolderScan> {
    use std::collections::BTreeMap;
    let mut images: Vec<PathBuf> = Vec::new();
    let mut sidecars: Vec<PathBuf> = Vec::new();
    let mut foreign = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if image_kind(&path).is_some() {
            images.push(path);
        } else if sidecar_base(&name).is_some() {
            sidecars.push(path);
        } else if !name.starts_with('.')
            && !name.eq_ignore_ascii_case("desktop.ini")
            && !name.eq_ignore_ascii_case("thumbs.db")
        {
            foreign.push(path);
        }
    }
    let mut groups: BTreeMap<String, Group> = BTreeMap::new();
    let mut by_name: BTreeMap<String, (String, usize)> = BTreeMap::new();
    images.sort();
    for img in images {
        let name = img.file_name().unwrap().to_string_lossy().to_string();
        let stem = stem_of(&name).to_string();
        let g = groups.entry(stem.to_lowercase()).or_insert_with(|| Group {
            stem: stem.clone(),
            ..Default::default()
        });
        by_name.insert(name.to_lowercase(), (stem.to_lowercase(), g.members.len()));
        g.members.push(Member {
            kind: image_kind(&img).unwrap(),
            path: img,
            sidecars: Vec::new(),
        });
    }
    for sc in sidecars {
        let name = sc.file_name().unwrap().to_string_lossy().to_string();
        let mut base = sidecar_base(&name).unwrap().to_string();
        // P1.RW2.xmp.rrdata etc.: strip repeatedly
        while let Some(b) = sidecar_base(&base) {
            base = b.to_string();
        }
        // edits of a virtual copy: `P1.RW2.a1b2c3.rrdata` belongs to `P1.RW2`
        let copy_of = crate::library::sidecars::parse_sidecar_name(&name)
            .and_then(|(image, id)| id.map(|_| image.to_lowercase()));
        if let Some((g, idx)) = by_name
            .get(&base.to_lowercase())
            .or_else(|| copy_of.as_ref().and_then(|n| by_name.get(n)))
        {
            groups.get_mut(g).unwrap().members[*idx].sidecars.push(sc);
        } else if let Some(g) = groups.get_mut(&base.to_lowercase()) {
            g.loose.push(sc);
        } else {
            foreign.push(sc);
        }
    }
    Ok(FolderScan {
        groups: groups.into_values().collect(),
        foreign,
    })
}

pub fn hash_file(path: &Path) -> std::io::Result<String> {
    let mut f = fs::File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize().to_hex().to_string())
}

/// Byte-for-byte comparison of two files.
pub fn files_equal(a: &Path, b: &Path) -> std::io::Result<bool> {
    let ma = fs::metadata(a)?;
    let mb = fs::metadata(b)?;
    if ma.len() != mb.len() {
        return Ok(false);
    }
    let mut fa = std::io::BufReader::with_capacity(1 << 20, fs::File::open(a)?);
    let mut fb = std::io::BufReader::with_capacity(1 << 20, fs::File::open(b)?);
    let mut ba = vec![0u8; 1 << 20];
    let mut bb = vec![0u8; 1 << 20];
    loop {
        let na = read_full(&mut fa, &mut ba)?;
        let nb = read_full(&mut fb, &mut bb)?;
        if na != nb || ba[..na] != bb[..nb] {
            return Ok(false);
        }
        if na == 0 {
            return Ok(true);
        }
    }
}

fn read_full(r: &mut impl Read, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut total = 0;
    while total < buf.len() {
        let n = r.read(&mut buf[total..])?;
        if n == 0 {
            break;
        }
        total += n;
    }
    Ok(total)
}

/// Copies a file without overwriting and checks the copy byte for byte.
/// Keeps the modification time.
pub fn copy_verified(src: &Path, dest: &Path) -> Result<(), String> {
    if dest.exists() {
        return Err(format!("Ziel existiert bereits: {}", dest.display()));
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::copy(src, dest).map_err(|e| format!("{}: {}", src.display(), e))?;
    if let Ok(meta) = fs::metadata(src)
        && let Ok(mtime) = meta.modified()
        && let Ok(f) = fs::File::options().write(true).open(dest)
    {
        let _ = f.set_modified(mtime);
    }
    match files_equal(src, dest) {
        Ok(true) => Ok(()),
        Ok(false) => {
            let _ = fs::remove_file(dest);
            Err(format!("Kopie fehlerhaft: {}", dest.display()))
        }
        Err(e) => Err(e.to_string()),
    }
}

/// Moves a file (rename, or copy + verify + delete across drives).
pub fn move_file(src: &Path, dest: &Path) -> Result<(), String> {
    if dest.exists() {
        return Err(format!("Ziel existiert bereits: {}", dest.display()));
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if fs::rename(src, dest).is_ok() {
        return Ok(());
    }
    copy_verified(src, dest)?;
    fs::remove_file(src).map_err(|e| e.to_string())
}

/// `name.ext` -> first free `name_2.ext`, `name_3.ext` ... in `dir`.
pub fn free_name(dir: &Path, file_name: &str) -> PathBuf {
    let candidate = dir.join(file_name);
    if !candidate.exists() {
        return candidate;
    }
    let (stem, ext) = match file_name.find('.') {
        Some(i) => (&file_name[..i], &file_name[i..]),
        None => (file_name, ""),
    };
    let mut n = 2;
    loop {
        let c = dir.join(format!("{stem}_{n}{ext}"));
        if !c.exists() {
            return c;
        }
        n += 1;
    }
}

/// Year and month from a file name like `2026-12-07_...`.
pub fn date_from_name(name: &str) -> Option<(String, String)> {
    let b = name.as_bytes();
    if b.len() >= 8
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
    {
        return Some((name[..4].to_string(), name[5..7].to_string()));
    }
    None
}

/// Year and month for a file: from its name, else EXIF/creation date.
pub fn year_month(path: &Path) -> (String, String) {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if let Some(ym) = date_from_name(&name) {
        return ym;
    }
    if let Some(dt) = crate::metadata::exif_processing::try_get_exif_creation_date(path) {
        let l = dt.with_timezone(&chrono::Local);
        return (l.format("%Y").to_string(), l.format("%m").to_string());
    }
    (String::new(), String::new())
}

pub fn now_ts() -> i64 {
    chrono::Utc::now().timestamp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_groups_and_sidecars() {
        let dir = std::env::temp_dir().join(format!("rawomat_scan_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for n in [
            "P1.JPG",
            "P1.JPG.rrdata",
            "P1.JPG.xmp",
            "P1.JPG.a1b2c3.rrdata",
            "P1.xmp",
            "P2.jpg",
            "notiz.txt",
            "P9.JPG.xmp",
        ] {
            fs::write(dir.join(n), b"x").unwrap();
        }
        let scan = scan_folder(&dir).unwrap();
        assert_eq!(scan.groups.len(), 2);
        let g = scan.groups.iter().find(|g| g.stem == "P1").unwrap();
        assert_eq!(g.members.len(), 1);
        // rating file, darktable xmp and the virtual copy travel with the image
        assert_eq!(g.members[0].sidecars.len(), 3);
        assert_eq!(g.loose.len(), 1);
        // text files and sidecars without an image are reported, never moved
        assert_eq!(scan.foreign.len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn free_name_counts_up() {
        let dir = std::env::temp_dir().join(format!("rawomat_free_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(free_name(&dir, "P1.RW2"), dir.join("P1.RW2"));
        fs::write(dir.join("P1.RW2"), b"x").unwrap();
        assert_eq!(free_name(&dir, "P1.RW2"), dir.join("P1_2.RW2"));
        assert_eq!(free_name(&dir, "P1.RW2.xmp"), dir.join("P1.RW2.xmp"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn copy_is_checked_and_never_overwrites() {
        let dir = std::env::temp_dir().join(format!("rawomat_copy_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.bin");
        let b = dir.join("sub").join("b.bin");
        fs::write(&a, vec![7u8; 3_000_000]).unwrap();
        copy_verified(&a, &b).unwrap();
        assert!(files_equal(&a, &b).unwrap());
        assert!(copy_verified(&a, &b).is_err());
        fs::write(&a, b"anders").unwrap();
        assert!(!files_equal(&a, &b).unwrap());
        let _ = fs::remove_dir_all(&dir);
    }
}
