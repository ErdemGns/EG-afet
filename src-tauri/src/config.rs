//! Uygulama yapılandırması ve veri klasörü yönetimi.

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const DATA_ROOT_NAME: &str = "EG_AFET_Veri";
/// Uygulamanın eski adıyla (EG ACİL) oluşturulmuş veri klasörü; bulunursa aynen kullanılır.
pub const LEGACY_ROOT_NAME: &str = "EG_ACIL_Veri";
pub const SUBDIRS: &[&str] = &["zim", "maps", "ai_models", "turkiye", "library_tr", "documents", "cache", "db"];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// `EG_AFET_Veri` klasörünün tam yolu.
    pub data_dir: Option<PathBuf>,
    /// Seçili model (ai_models/gguf içindeki dosya adı).
    pub ai_model: Option<String>,
    /// Model bağlam boyutu (token).
    pub ai_ctx: u32,
    /// Ekran kartı kullanılsın mı (kapalıysa yalnızca işlemci).
    pub ai_gpu: bool,
    pub ai_include_vault: bool,
    pub ai_include_zim: bool,
    /// Harita için ek ayna adresleri (tam .pmtiles URL'si veya {key} içeren şablon).
    pub map_mirrors: Vec<String>,
    /// Kullanıcının izin verdiği ek alan adları (aynalar için).
    pub extra_hosts: Vec<String>,
    pub max_concurrent: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            data_dir: None,
            ai_model: None,
            ai_ctx: 8192,
            ai_gpu: true,
            ai_include_vault: false,
            ai_include_zim: true,
            map_mirrors: vec![],
            extra_hosts: vec![],
            max_concurrent: 2,
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(tmp, path)?;
        Ok(())
    }

    pub fn data(&self) -> Result<PathBuf> {
        self.data_dir.clone().ok_or_else(|| anyhow!("Veri klasörü henüz seçilmedi"))
    }

    pub fn sub(&self, name: &str) -> Result<PathBuf> {
        Ok(self.data()?.join(name))
    }

    pub fn db_path(&self) -> Result<PathBuf> {
        Ok(self.sub("db")?.join("eg_acil.sqlite"))
    }

    pub fn bin_dir(&self) -> Result<PathBuf> {
        Ok(self.sub("cache")?.join("bin"))
    }
}

/// Seçilen klasörün altında `EG_AFET_Veri` yapısını oluşturur. Kullanıcı zaten
/// `EG_AFET_Veri` klasörünü seçtiyse onu kullanır.
pub fn prepare_root(chosen: &Path) -> Result<PathBuf> {
    let name = chosen.file_name().and_then(|n| n.to_str());
    let root = if name == Some(DATA_ROOT_NAME) || name == Some(LEGACY_ROOT_NAME) {
        chosen.to_path_buf()
    } else if !chosen.join(DATA_ROOT_NAME).exists() && chosen.join(LEGACY_ROOT_NAME).is_dir() {
        // "EG ACİL" sürümlerinden kalan veri klasörü olduğu gibi kullanılır
        chosen.join(LEGACY_ROOT_NAME)
    } else {
        chosen.join(DATA_ROOT_NAME)
    };
    for s in SUBDIRS {
        std::fs::create_dir_all(root.join(s))?;
    }
    // yazılabilirlik denemesi
    let probe = root.join(".yazma-testi");
    std::fs::write(&probe, b"ok").map_err(|e| anyhow!("Klasöre yazılamıyor: {e}"))?;
    let _ = std::fs::remove_file(probe);
    Ok(root)
}

/// Veritabanındaki kayıtlı bir dosya yolunu geçerli veri klasörüne uyarlar. Klasör taşındığında
/// ya da USB belleğin sürücü harfi değiştiğinde (E:\\EG_AFET_Veri\\zim\\x.zim → F:\\…) eski mutlak
/// yollar böylece geçerli kalır. Veri klasörü dışındaki yollar değiştirilmez.
pub fn rebase(path: &Path, root: &Path) -> PathBuf {
    if path.starts_with(root) {
        return path.to_path_buf();
    }
    let parts: Vec<_> = path.components().collect();
    let at = parts.iter().rposition(|c| {
        let s = c.as_os_str().to_str();
        s == Some(DATA_ROOT_NAME) || s == Some(LEGACY_ROOT_NAME)
    });
    match at {
        Some(i) if i + 1 < parts.len() => root.join(parts[i + 1..].iter().collect::<PathBuf>()),
        _ => path.to_path_buf(),
    }
}

/// Taşıma hedefi: kullanıcı zaten `EG_AFET_Veri` adlı bir klasör seçtiyse onun içine
/// ikinci bir `EG_AFET_Veri` açılmaz (iç içe klasör hatası).
pub fn move_target(chosen: &Path) -> PathBuf {
    let name = chosen.file_name().and_then(|n| n.to_str());
    if name == Some(DATA_ROOT_NAME) || name == Some(LEGACY_ROOT_NAME) {
        chosen.to_path_buf()
    } else {
        chosen.join(DATA_ROOT_NAME)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DiskInfo {
    pub mount: String,
    pub name: String,
    pub total: u64,
    pub free: u64,
    pub removable: bool,
}

/// Tüm diskleri listeler.
pub fn disks() -> Vec<DiskInfo> {
    let d = sysinfo::Disks::new_with_refreshed_list();
    d.list()
        .iter()
        .map(|x| DiskInfo {
            mount: x.mount_point().to_string_lossy().to_string(),
            name: x.name().to_string_lossy().to_string(),
            total: x.total_space(),
            free: x.available_space(),
            removable: x.is_removable(),
        })
        .collect()
}

/// Verilen yolun bulunduğu diskin bilgisini döndürür (en uzun bağlama noktası eşleşmesi).
pub fn disk_for(path: &Path) -> Option<DiskInfo> {
    let p = path.to_string_lossy().to_lowercase().replace('\\', "/");
    disks()
        .into_iter()
        .filter(|d| p.starts_with(&d.mount.to_lowercase().replace('\\', "/")))
        .max_by_key(|d| d.mount.len())
}

/// Klasör boyutu (bayt).
pub fn dir_size(path: &Path) -> u64 {
    let mut total = 0;
    if let Ok(rd) = std::fs::read_dir(path) {
        for e in rd.flatten() {
            match e.metadata() {
                Ok(m) if m.is_dir() => total += dir_size(&e.path()),
                Ok(m) => total += m.len(),
                Err(_) => {}
            }
        }
    }
    total
}

fn collect_files(base: &Path, dir: &Path, out: &mut Vec<(PathBuf, u64)>) -> Result<()> {
    for e in std::fs::read_dir(dir)? {
        let e = e?;
        let m = e.metadata()?;
        if m.is_dir() {
            collect_files(base, &e.path(), out)?;
        } else {
            out.push((e.path().strip_prefix(base)?.to_path_buf(), m.len()));
        }
    }
    Ok(())
}

/// Veri klasörünü yeni konuma kopyalayarak taşır; `progress(kopyalanan, toplam)`.
/// Kopyalama yarıda kalırsa oluşturulan dosyalar geri alınır ve eski klasör olduğu gibi kalır.
/// Kopya tamamlanınca eski klasör silinir; dönen değer eski klasörün tamamen silinip silinmediğidir
/// (açık bir dosya yüzünden silinemezse veriler yine de yeni konumdadır).
pub fn move_data(from: &Path, to_root: &Path, mut progress: impl FnMut(u64, u64)) -> Result<bool> {
    if to_root.starts_with(from) {
        return Err(anyhow!("Hedef klasör mevcut veri klasörünün içinde olamaz"));
    }
    let mut files = Vec::new();
    collect_files(from, from, &mut files)?;
    let total: u64 = files.iter().map(|f| f.1).sum();
    if let Some(d) = disk_for(to_root) {
        if d.free < total {
            return Err(anyhow!("Hedef diskte yeterli boş alan yok"));
        }
    }
    let mut created = Vec::new();
    if let Err(e) = copy_all(from, to_root, &files, total, &mut created, &mut progress) {
        for f in &created {
            let _ = std::fs::remove_file(f);
        }
        remove_empty_dirs(to_root);
        return Err(anyhow!("Veriler kopyalanamadı ({e}); eski klasör değişmedi"));
    }
    Ok(std::fs::remove_dir_all(from).is_ok())
}

fn copy_all(from: &Path, to_root: &Path, files: &[(PathBuf, u64)], total: u64, created: &mut Vec<PathBuf>, progress: &mut impl FnMut(u64, u64)) -> Result<()> {
    use std::io::{Read, Write};
    let mut copied = 0u64;
    let mut buf = vec![0u8; 4 << 20];
    for (rel, _) in files {
        let dst = to_root.join(rel);
        if let Some(p) = dst.parent() {
            std::fs::create_dir_all(p)?;
        }
        let mut r = std::fs::File::open(from.join(rel))?;
        let mut w = std::fs::OpenOptions::new().write(true).create_new(true).open(&dst)?;
        created.push(dst);
        loop {
            let n = r.read(&mut buf)?;
            if n == 0 {
                break;
            }
            w.write_all(&buf[..n])?;
            copied += n as u64;
            progress(copied, total);
        }
        // eski kopya silinmeden önce yenisi gerçekten diske inmiş olmalı
        w.sync_all()?;
    }
    for s in SUBDIRS {
        std::fs::create_dir_all(to_root.join(s))?;
    }
    Ok(())
}

/// Boş alt klasörleri (ve boş kaldıysa klasörün kendisini) siler; dolu klasöre dokunmaz.
fn remove_empty_dirs(dir: &Path) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.path().is_dir() {
            remove_empty_dirs(&e.path());
        }
    }
    let _ = std::fs::remove_dir(dir);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepares_structure_and_moves() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        let root = prepare_root(a.path()).unwrap();
        assert!(root.ends_with(DATA_ROOT_NAME));
        for s in SUBDIRS {
            assert!(root.join(s).is_dir());
        }
        std::fs::write(root.join("zim").join("x.zim"), vec![1u8; 1000]).unwrap();
        let target = b.path().join(DATA_ROOT_NAME);
        let mut last = (0, 0);
        assert!(move_data(&root, &target, |c, t| last = (c, t)).unwrap());
        assert_eq!(last, (1000, 1000));
        assert!(target.join("zim").join("x.zim").is_file());
        assert!(!root.exists());
    }

    #[test]
    fn failed_move_rolls_back_and_keeps_source() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        let root = prepare_root(a.path()).unwrap();
        std::fs::write(root.join("maps").join("a.pmtiles"), b"harita").unwrap();
        std::fs::write(root.join("zim").join("x.zim"), b"yeni").unwrap();
        let target = b.path().join(DATA_ROOT_NAME);
        // hedefte aynı adlı dosya var: üzerine yazılmaz, işlem geri alınır
        std::fs::create_dir_all(target.join("zim")).unwrap();
        std::fs::write(target.join("zim").join("x.zim"), b"var olan").unwrap();
        assert!(move_data(&root, &target, |_, _| {}).is_err());
        assert_eq!(std::fs::read(root.join("maps").join("a.pmtiles")).unwrap(), b"harita");
        assert_eq!(std::fs::read(target.join("zim").join("x.zim")).unwrap(), b"var olan");
        assert!(!target.join("maps").exists());
    }

    #[test]
    fn rebase_follows_moved_folder() {
        let root = Path::new("/yeni/EG_AFET_Veri");
        assert_eq!(rebase(Path::new("/eski/EG_AFET_Veri/zim/x.zim"), root), root.join("zim").join("x.zim"));
        assert_eq!(rebase(Path::new("/eski/EG_ACIL_Veri/maps/a.pmtiles"), root), root.join("maps").join("a.pmtiles"));
        assert_eq!(rebase(&root.join("zim").join("x.zim"), root), root.join("zim").join("x.zim"));
        assert_eq!(rebase(Path::new("/baska/dosya.zim"), root), PathBuf::from("/baska/dosya.zim"));
    }

    #[test]
    fn move_target_does_not_nest() {
        let p = Path::new("/x/EG_AFET_Veri");
        assert_eq!(move_target(p), PathBuf::from("/x/EG_AFET_Veri"));
        assert_eq!(move_target(Path::new("/x/USB")), PathBuf::from("/x/USB").join(DATA_ROOT_NAME));
    }
}
