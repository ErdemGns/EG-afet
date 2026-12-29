//! Arşiv açma (zip, tar.gz, tar.zst) ve çalıştırılabilir dosya bulma.

use anyhow::{anyhow, Result};
use std::path::{Path, PathBuf};

pub fn extract(archive: &Path, dest: &Path) -> Result<()> {
    std::fs::create_dir_all(dest)?;
    let name = archive.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
    if name.ends_with(".zip") {
        let f = std::fs::File::open(archive)?;
        let mut z = zip::ZipArchive::new(f)?;
        for i in 0..z.len() {
            let mut entry = z.by_index(i)?;
            let Some(rel) = entry.enclosed_name() else { continue };
            let out = dest.join(rel);
            if entry.is_dir() {
                std::fs::create_dir_all(&out)?;
                continue;
            }
            if let Some(p) = out.parent() {
                std::fs::create_dir_all(p)?;
            }
            let mut w = std::fs::File::create(&out)?;
            std::io::copy(&mut entry, &mut w)?;
            #[cfg(unix)]
            if let Some(mode) = entry.unix_mode() {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&out, std::fs::Permissions::from_mode(mode))?;
            }
        }
        Ok(())
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        let f = std::fs::File::open(archive)?;
        let mut t = tar::Archive::new(flate2::read::GzDecoder::new(f));
        t.unpack(dest)?;
        Ok(())
    } else if name.ends_with(".tar.zst") {
        let f = std::fs::File::open(archive)?;
        let mut t = tar::Archive::new(zstd::stream::read::Decoder::new(f)?);
        t.unpack(dest)?;
        Ok(())
    } else {
        Err(anyhow!("Desteklenmeyen arşiv: {name}"))
    }
}

/// Klasör içinde adı verilen çalıştırılabilir dosyayı (Windows'ta .exe) arar.
pub fn find_binary(dir: &Path, name: &str) -> Option<PathBuf> {
    let target = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    let rd = std::fs::read_dir(dir).ok()?;
    let mut subdirs = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            subdirs.push(p);
        } else if p.file_name().and_then(|n| n.to_str()) == Some(target.as_str()) {
            make_executable(&p);
            return Some(p);
        }
    }
    subdirs.into_iter().find_map(|d| find_binary(&d, name))
}

pub fn make_executable(_p: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(m) = std::fs::metadata(_p) {
            let mut perm = m.permissions();
            perm.set_mode(perm.mode() | 0o755);
            let _ = std::fs::set_permissions(_p, perm);
        }
    }
}

/// Arka planda, konsol penceresi açmadan çalışacak bir komut oluşturur.
pub fn hidden_command(program: &Path) -> tokio::process::Command {
    #[allow(unused_mut)]
    let mut c = tokio::process::Command::new(program);
    #[cfg(windows)]
    {
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c.kill_on_drop(true);
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn extracts_zip_and_finds_binary() {
        let dir = tempfile::tempdir().unwrap();
        let zp = dir.path().join("tools.zip");
        {
            let f = std::fs::File::create(&zp).unwrap();
            let mut z = zip::ZipWriter::new(f);
            let opts: zip::write::SimpleFileOptions = Default::default();
            let name = if cfg!(windows) { "kiwix-tools/kiwix-serve.exe" } else { "kiwix-tools/kiwix-serve" };
            z.start_file(name, opts).unwrap();
            z.write_all(b"bin").unwrap();
            z.finish().unwrap();
        }
        let out = dir.path().join("out");
        extract(&zp, &out).unwrap();
        assert!(find_binary(&out, "kiwix-serve").is_some());
        assert!(find_binary(&out, "yok").is_none());
    }
}
