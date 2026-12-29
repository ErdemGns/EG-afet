//! Uygulama durumu ve komutlar için ortak yardımcılar.

use crate::config::Config;
use crate::tasks::TaskManager;
use anyhow::Result;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, RwLock};
use tauri::{AppHandle, Manager};

/// Zehirlenmiş (tutan iş parçacığı çökmüş) kilidi de açan yardımcı: tek bir hatalı işlem
/// uygulamanın geri kalanını kullanılamaz hâle getirmez.
pub trait Guard<T> {
    fn guard(&self) -> MutexGuard<'_, T>;
}

impl<T> Guard<T> for Mutex<T> {
    fn guard(&self) -> MutexGuard<'_, T> {
        self.lock().unwrap_or_else(|e| e.into_inner())
    }
}

pub type CmdResult<T> = std::result::Result<T, String>;

pub fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

pub struct AppState {
    pub cfg_path: PathBuf,
    pub cfg: RwLock<Config>,
    pub db: Mutex<Option<Connection>>,
    pub http: reqwest::Client,
    pub tasks: TaskManager,
    pub kiwix: tokio::sync::Mutex<crate::kiwix::Server>,
    pub vault: Mutex<Option<crate::vault::Session>>,
    pub llm: tokio::sync::Mutex<crate::llm::Server>,
}

impl AppState {
    pub fn new(cfg_path: PathBuf) -> Self {
        let cfg = Config::load(&cfg_path);
        Self {
            cfg_path,
            cfg: RwLock::new(cfg),
            db: Mutex::new(None),
            http: crate::net::client(),
            tasks: TaskManager::default(),
            kiwix: tokio::sync::Mutex::new(crate::kiwix::Server::default()),
            vault: Mutex::new(None),
            llm: tokio::sync::Mutex::new(crate::llm::Server::default()),
        }
    }

    pub fn cfg(&self) -> Config {
        self.cfg.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn update_cfg(&self, f: impl FnOnce(&mut Config)) -> Result<Config> {
        let mut c = self.cfg.write().unwrap_or_else(|e| e.into_inner());
        // Diske yazılamazsa bellekteki ayar da değişmez (ikisi ayrışmasın)
        let mut next = c.clone();
        f(&mut next);
        next.save(&self.cfg_path)?;
        *c = next.clone();
        Ok(next)
    }

    /// Veri klasörü seçiliyse veritabanını açar ve yerleşik içeriği indeksler.
    pub fn open_db(&self) -> Result<()> {
        let cfg = self.cfg();
        if cfg.data_dir.is_none() {
            return Ok(());
        }
        crate::config::prepare_root(&cfg.data()?)?;
        let conn = crate::db::open(&cfg.db_path()?)?;
        crate::library::index_bundled_guide(&conn)?;
        crate::places::seed_builtin(&conn)?;
        crate::turkiye::repair_afad_provinces(&conn)?;
        *self.db.guard() = Some(conn);
        Ok(())
    }

    pub fn close_db(&self) {
        *self.db.guard() = None;
    }

    pub fn with_db<T>(&self, f: impl FnOnce(&Connection) -> Result<T>) -> CmdResult<T> {
        let g = self.db.guard();
        let conn = g.as_ref().ok_or_else(|| "Veri klasörü henüz seçilmedi".to_string())?;
        f(conn).map_err(err)
    }

    pub fn try_db<T>(&self, f: impl FnOnce(&Connection) -> Result<T>) -> Option<T> {
        let g = self.db.guard();
        g.as_ref().and_then(|c| f(c).ok())
    }
}

pub fn st(app: &AppHandle) -> tauri::State<'_, AppState> {
    app.state::<AppState>()
}
