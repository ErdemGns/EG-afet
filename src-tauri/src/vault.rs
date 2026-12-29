//! Belge Kasası: belgeler AES-256-GCM ile şifrelenir; anahtar paroladan
//! Argon2id ile türetilir. Parola hiçbir yerde saklanmaz.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use anyhow::{anyhow, Result};
use argon2::{Algorithm, Argon2, Params, Version};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const CHECK: &[u8] = b"EG-ACIL-KASA-v1";
/// Kasaya eklenebilecek en büyük dosya.
const MAX_FILE: u64 = 200 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
struct VaultFile {
    version: u32,
    salt: String,
    m_cost: u32,
    t_cost: u32,
    p_cost: u32,
    check: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub mime: String,
    pub size: u64,
    pub added_at: String,
    pub include_ai: bool,
    pub note: Option<String>,
}

pub struct Session {
    pub dir: PathBuf,
    key: [u8; 32],
    pub items: Vec<Item>,
    /// Yapay zekâ araması için çözülmüş metinler (yalnızca bellekte).
    pub texts: Vec<(String, String)>,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.key.iter_mut().for_each(|b| *b = 0);
    }
}

fn derive(password: &str, salt: &[u8], m: u32, t: u32, p: u32) -> Result<[u8; 32]> {
    let params = Params::new(m, t, p, Some(32)).map_err(|e| anyhow!("{e}"))?;
    let mut key = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params).hash_password_into(password.as_bytes(), salt, &mut key).map_err(|e| anyhow!("{e}"))?;
    Ok(key)
}

fn encrypt(key: &[u8; 32], plain: &[u8]) -> Result<Vec<u8>> {
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| anyhow!("{e}"))?;
    let nonce: [u8; 12] = rand::random();
    let mut out = nonce.to_vec();
    out.extend(cipher.encrypt(Nonce::from_slice(&nonce), plain).map_err(|_| anyhow!("şifreleme hatası"))?);
    Ok(out)
}

fn decrypt(key: &[u8; 32], data: &[u8]) -> Result<Vec<u8>> {
    if data.len() < 28 {
        return Err(anyhow!("bozuk veri"));
    }
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| anyhow!("{e}"))?;
    cipher.decrypt(Nonce::from_slice(&data[..12]), &data[12..]).map_err(|_| anyhow!("Şifreli veri açılamadı (dosya bozulmuş olabilir)"))
}

fn vault_json(dir: &Path) -> PathBuf {
    dir.join("vault.json")
}

pub fn exists(dir: &Path) -> bool {
    vault_json(dir).is_file()
}

/// Dosyayı önce geçici ada yazar, sonra tek adımda yerine koyar (yarım dosya kalmaz).
fn write_atomic(path: &Path, data: &[u8]) -> Result<()> {
    use std::io::Write;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(data)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(tmp, path)?;
    Ok(())
}

fn pending(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(".new");
    PathBuf::from(s)
}

/// Yarıda kalmış parola değişimini tamamlar: geçerli anahtarla açılabilen `.new` dosyaları
/// yerine konur, açılamayanlar (değişim onaylanmadan kesilmiş) silinir.
fn finish_rekey(dir: &Path, key: &[u8; 32]) -> Result<()> {
    for e in std::fs::read_dir(dir)?.flatten() {
        let p = e.path();
        match p.extension().and_then(|x| x.to_str()) {
            Some("new") => {}
            Some("tmp") => {
                std::fs::remove_file(&p)?; // yarım yazılmış geçici dosya
                continue;
            }
            _ => continue,
        }
        if decrypt(key, &std::fs::read(&p)?).is_ok() {
            std::fs::rename(&p, p.with_extension(""))?;
        } else {
            std::fs::remove_file(&p)?;
        }
    }
    Ok(())
}

/// Yeni kasa oluşturur. `m_cost` KiB cinsinden bellek maliyetidir.
pub fn create(dir: &Path, password: &str, m_cost: u32) -> Result<Session> {
    if password.chars().count() < 8 {
        return Err(anyhow!("Parola en az 8 karakter olmalı"));
    }
    if exists(dir) {
        return Err(anyhow!("Kasa zaten var"));
    }
    std::fs::create_dir_all(dir)?;
    let salt: [u8; 16] = rand::random();
    let (t, p) = (3, 1);
    let key = derive(password, &salt, m_cost, t, p)?;
    let vf = VaultFile { version: 1, salt: hex::encode(salt), m_cost, t_cost: t, p_cost: p, check: hex::encode(encrypt(&key, CHECK)?) };
    let s = Session { dir: dir.to_path_buf(), key, items: vec![], texts: vec![] };
    s.save_index()?;
    write_atomic(&vault_json(dir), &serde_json::to_vec_pretty(&vf)?)?;
    Ok(s)
}

pub fn unlock(dir: &Path, password: &str) -> Result<Session> {
    let vf: VaultFile = serde_json::from_slice(&std::fs::read(vault_json(dir))?)?;
    let key = derive(password, &hex::decode(&vf.salt)?, vf.m_cost, vf.t_cost, vf.p_cost)?;
    if decrypt(&key, &hex::decode(&vf.check)?).ok().as_deref() != Some(CHECK) {
        return Err(anyhow!("Parola yanlış"));
    }
    finish_rekey(dir, &key)?;
    let idx = dir.join("index.enc");
    let items = if idx.is_file() { serde_json::from_slice(&decrypt(&key, &std::fs::read(idx)?)?)? } else { vec![] };
    let mut s = Session { dir: dir.to_path_buf(), key, items, texts: vec![] };
    s.refresh_texts();
    Ok(s)
}

pub fn guess_mime(name: &str) -> String {
    let ext = Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    match ext.as_str() {
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "txt" => "text/plain",
        "md" => "text/markdown",
        _ => "application/octet-stream",
    }
    .to_string()
}

impl Session {
    fn save_index(&self) -> Result<()> {
        write_atomic(&self.dir.join("index.enc"), &encrypt(&self.key, &serde_json::to_vec(&self.items)?)?)
    }

    fn blob(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.bin"))
    }

    pub fn add_bytes(&mut self, name: &str, data: &[u8], note: Option<String>) -> Result<Item> {
        let id = format!("{:x}{:08x}", chrono::Utc::now().timestamp_millis(), rand::random::<u32>());
        let blob = self.blob(&id);
        write_atomic(&blob, &encrypt(&self.key, data)?)?;
        let item = Item { id, name: name.to_string(), mime: guess_mime(name), size: data.len() as u64, added_at: crate::db::now(), include_ai: false, note };
        self.items.push(item.clone());
        if let Err(e) = self.save_index() {
            self.items.pop();
            let _ = std::fs::remove_file(blob);
            return Err(e);
        }
        Ok(item)
    }

    pub fn add_file(&mut self, path: &Path) -> Result<Item> {
        let name = path.file_name().ok_or_else(|| anyhow!("dosya adı yok"))?.to_string_lossy().to_string();
        // boyut, dosya belleğe alınmadan önce denetlenir
        if std::fs::metadata(path)?.len() > MAX_FILE {
            return Err(anyhow!("Dosya çok büyük (en fazla 200 MB)"));
        }
        self.add_bytes(&name, &std::fs::read(path)?, None)
    }

    pub fn read(&self, id: &str) -> Result<(Item, Vec<u8>)> {
        let item = self.items.iter().find(|i| i.id == id).cloned().ok_or_else(|| anyhow!("belge yok"))?;
        Ok((item, decrypt(&self.key, &std::fs::read(self.blob(id))?)?))
    }

    pub fn remove(&mut self, id: &str) -> Result<()> {
        let Some(pos) = self.items.iter().position(|i| i.id == id) else { return Err(anyhow!("belge yok")) };
        let item = self.items.remove(pos);
        // Önce dizin: kaydedilemezse belge listede ve diskte kalır
        if let Err(e) = self.save_index() {
            self.items.insert(pos, item);
            return Err(e);
        }
        self.texts.retain(|t| t.0 != id);
        std::fs::remove_file(self.blob(id)).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) })?;
        Ok(())
    }

    pub fn set_ai(&mut self, id: &str, on: bool) -> Result<()> {
        if let Some(i) = self.items.iter_mut().find(|i| i.id == id) {
            i.include_ai = on;
        }
        self.save_index()?;
        self.refresh_texts();
        Ok(())
    }

    /// Yapay zekâya dahil edilen belgelerin metnini bellekte hazırlar.
    pub fn refresh_texts(&mut self) {
        let mut texts = Vec::new();
        for it in self.items.iter().filter(|i| i.include_ai) {
            let Ok((_, data)) = self.read(&it.id) else { continue };
            let text = match it.mime.as_str() {
                "text/plain" | "text/markdown" => crate::library::decode_text(&data),
                "application/pdf" => crate::library::extract_pdf_pages(&data).map(|p| p.into_iter().map(|x| x.body).collect::<Vec<_>>().join("\n\n")).unwrap_or_default(),
                _ => continue,
            };
            let mut header = it.name.clone();
            if let Some(n) = &it.note {
                header.push_str(" – ");
                header.push_str(n);
            }
            texts.push((it.id.clone(), format!("{header}\n{text}")));
        }
        self.texts = texts;
    }

    pub fn change_password(&mut self, new_password: &str) -> Result<()> {
        if new_password.chars().count() < 8 {
            return Err(anyhow!("Parola en az 8 karakter olmalı"));
        }
        let vf: VaultFile = serde_json::from_slice(&std::fs::read(vault_json(&self.dir))?)?;
        let salt: [u8; 16] = rand::random();
        let new_key = derive(new_password, &salt, vf.m_cost, vf.t_cost, vf.p_cost)?;
        // 1) Her şeyi yeni anahtarla yan dosyalara (.new) yaz; hata olursa kasa eski hâliyle kalır.
        if let Err(e) = self.write_rekeyed(&new_key) {
            let _ = finish_rekey(&self.dir, &self.key);
            return Err(e);
        }
        // 2) Onay noktası: vault.json tek adımda değişir. Bundan önce kesilirse eski parola,
        //    sonra kesilirse yeni parola geçerlidir; kalan .new dosyalarını unlock() tamamlar.
        let nvf = VaultFile { salt: hex::encode(salt), check: hex::encode(encrypt(&new_key, CHECK)?), ..vf };
        if let Err(e) = write_atomic(&vault_json(&self.dir), &serde_json::to_vec_pretty(&nvf)?) {
            let _ = finish_rekey(&self.dir, &self.key);
            return Err(e);
        }
        self.key = new_key;
        // 3) Yeni dosyaları yerlerine koy.
        finish_rekey(&self.dir, &self.key)
    }

    fn write_rekeyed(&self, new_key: &[u8; 32]) -> Result<()> {
        for it in &self.items {
            let blob = self.blob(&it.id);
            if !blob.is_file() {
                continue; // dosyası kaybolmuş belge parola değişimini engellemesin
            }
            let plain = decrypt(&self.key, &std::fs::read(&blob)?)?;
            write_atomic(&pending(&blob), &encrypt(new_key, &plain)?)?;
        }
        write_atomic(&pending(&self.dir.join("index.enc")), &encrypt(new_key, &serde_json::to_vec(&self.items)?)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const M: u32 = 1024; // testlerde hızlı olması için düşük bellek maliyeti

    #[test]
    fn roundtrip_and_wrong_password() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = create(dir.path(), "parola-1234", M).unwrap();
        let it = s.add_bytes("kimlik.txt", "Kan grubu: A Rh+".as_bytes(), None).unwrap();
        drop(s);
        // diskteki dosya düz metin içermemeli
        let raw = std::fs::read(dir.path().join(format!("{}.bin", it.id))).unwrap();
        assert!(!raw.windows(5).any(|w| w == b"grubu"));
        assert!(unlock(dir.path(), "yanlis-parola").is_err());
        let mut s = unlock(dir.path(), "parola-1234").unwrap();
        let (_, data) = s.read(&it.id).unwrap();
        assert_eq!(data, "Kan grubu: A Rh+".as_bytes());
        s.set_ai(&it.id, true).unwrap();
        assert!(s.texts[0].1.contains("Kan grubu"));
        s.change_password("yeni-parola-99").unwrap();
        drop(s);
        assert!(unlock(dir.path(), "parola-1234").is_err());
        let s = unlock(dir.path(), "yeni-parola-99").unwrap();
        assert_eq!(s.read(&it.id).unwrap().1, "Kan grubu: A Rh+".as_bytes());
    }

    #[test]
    fn interrupted_password_change_is_recovered() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = create(dir.path(), "eski-parola-1", M).unwrap();
        let it = s.add_bytes("not.txt", b"gizli", None).unwrap();
        let old_json = std::fs::read(vault_json(dir.path())).unwrap();
        let old_blob = std::fs::read(s.blob(&it.id)).unwrap();
        let old_index = std::fs::read(dir.path().join("index.enc")).unwrap();
        s.change_password("yeni-parola-1").unwrap();
        let (blob, index) = (s.blob(&it.id), dir.path().join("index.enc"));
        drop(s);
        // a) Onaydan SONRA kesilme: vault.json yeni, dosyalar hâlâ .new
        std::fs::rename(&blob, pending(&blob)).unwrap();
        std::fs::rename(&index, pending(&index)).unwrap();
        std::fs::write(&blob, &old_blob).unwrap();
        std::fs::write(&index, &old_index).unwrap();
        let s = unlock(dir.path(), "yeni-parola-1").unwrap();
        assert_eq!(s.read(&it.id).unwrap().1, b"gizli");
        drop(s);
        // b) Onaydan ÖNCE kesilme: vault.json eski, yeni anahtarlı .new dosyaları artık
        std::fs::rename(&blob, pending(&blob)).unwrap();
        std::fs::rename(&index, pending(&index)).unwrap();
        std::fs::write(&blob, &old_blob).unwrap();
        std::fs::write(&index, &old_index).unwrap();
        std::fs::write(vault_json(dir.path()), &old_json).unwrap();
        assert!(unlock(dir.path(), "yeni-parola-1").is_err());
        let s = unlock(dir.path(), "eski-parola-1").unwrap();
        assert_eq!(s.read(&it.id).unwrap().1, b"gizli");
        assert!(!pending(&blob).exists());
    }

    #[test]
    fn remove_deletes_blob_and_index_entry() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = create(dir.path(), "parola-1234", M).unwrap();
        let it = s.add_bytes("a.txt", b"x", None).unwrap();
        s.remove(&it.id).unwrap();
        assert!(!s.blob(&it.id).exists() && s.remove(&it.id).is_err());
        drop(s);
        assert!(unlock(dir.path(), "parola-1234").unwrap().items.is_empty());
    }

    #[test]
    fn short_password_rejected() {
        let dir = tempfile::tempdir().unwrap();
        assert!(create(dir.path(), "kisa", M).is_err());
    }
}
