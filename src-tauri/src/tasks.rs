//! İndirme ve paket görev yöneticisi: kuyruk, eşzamanlılık sınırı, duraklatma,
//! devam, iptal, hash doğrulama ve kurulum sonrası işlemler.

use crate::download::{self, Outcome, STOP_CANCEL, STOP_NONE, STOP_PAUSE};
use crate::state::{st, Guard};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::sync::Notify;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Job {
    Http { url: String, dest: String, sha256: Option<String>, md5: Option<String>, size: Option<u64> },
    Extract { source: String, dest: String, bbox: [f64; 4], maxzoom: u8 },
    Import { what: String, arg: Option<String> },
    /// Yerel dosyayı kopyalayıp doğrular (ör. Ollama'dan model aktarma).
    Copy { src: String, dest: String, sha256: Option<String> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PostAction {
    /// Paketi "kurulu" olarak kaydet (ve türüne göre işle: zim → kiwix yeniden başlat).
    Register { kind: String, title: String, version: Option<String>, meta: Option<serde_json::Value> },
    InstallKiwixTools,
    InstallPmtilesTool,
    InstallLlamaEngine { version: String },
    IndexLibrary { lang: String, title: Option<String>, publisher: Option<String> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskSpec {
    pub id: String,
    pub label: String,
    pub section: String,
    pub package_id: Option<String>,
    pub job: Job,
    pub then: Vec<PostAction>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    Queued,
    Running,
    Paused,
    Verifying,
    Done,
    Error,
    Canceled,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskInfo {
    pub id: String,
    pub label: String,
    pub section: String,
    pub package_id: Option<String>,
    pub kind: String,
    pub state: TaskState,
    pub downloaded: u64,
    pub total: u64,
    pub speed: f64,
    pub message: Option<String>,
    pub error: Option<String>,
}

struct Entry {
    spec: TaskSpec,
    info: TaskInfo,
    stop: Arc<AtomicU8>,
    last_emit: Instant,
    last_bytes: (Instant, u64),
}

#[derive(Default)]
pub struct TaskManager {
    entries: Mutex<HashMap<String, Entry>>,
    order: Mutex<Vec<String>>,
    running: AtomicUsize,
    notify: Notify,
}

fn job_kind(j: &Job) -> &'static str {
    match j {
        Job::Http { .. } => "download",
        Job::Extract { .. } => "map_extract",
        Job::Import { .. } => "import",
        Job::Copy { .. } => "ai_model",
    }
}

pub fn new_id() -> String {
    let n: u64 = rand::random();
    format!("t{:x}{:x}", chrono::Utc::now().timestamp_millis(), n & 0xffff)
}

impl TaskManager {
    pub fn list(&self) -> Vec<TaskInfo> {
        let e = self.entries.guard();
        self.order.guard().iter().filter_map(|id| e.get(id).map(|x| x.info.clone())).collect()
    }

    pub fn is_active(&self, package_id: &str) -> bool {
        self.entries.guard().values().any(|e| {
            e.spec.package_id.as_deref() == Some(package_id)
                && matches!(e.info.state, TaskState::Queued | TaskState::Running | TaskState::Verifying | TaskState::Paused)
        })
    }

    fn insert(&self, spec: TaskSpec, state: TaskState, downloaded: u64, total: u64) -> TaskInfo {
        let info = TaskInfo {
            id: spec.id.clone(),
            label: spec.label.clone(),
            section: spec.section.clone(),
            package_id: spec.package_id.clone(),
            kind: job_kind(&spec.job).into(),
            state,
            downloaded,
            total,
            speed: 0.0,
            message: None,
            error: None,
        };
        let id = spec.id.clone();
        self.entries.guard().insert(
            id.clone(),
            Entry { spec, info: info.clone(), stop: Arc::new(AtomicU8::new(STOP_NONE)), last_emit: Instant::now(), last_bytes: (Instant::now(), downloaded) },
        );
        let mut o = self.order.guard();
        o.retain(|x| x != &id);
        o.push(id);
        info
    }

    /// Paketin duraklatılmış görevi varsa onu sürdürür ve kimliğini döndürür.
    pub fn resume_package(&self, app: &AppHandle, package_id: &str) -> Option<String> {
        let id = self.entries.guard().values().find(|x| x.spec.package_id.as_deref() == Some(package_id) && x.info.state == TaskState::Paused).map(|x| x.spec.id.clone())?;
        self.resume(app, &id);
        Some(id)
    }

    /// Yeni görev ekler ve başlatır. Aynı paketin görevi sürüyorsa onu döndürür, duraklatılmışsa
    /// sürdürür; hatalı ya da bitmiş eski kayıtları listeden kaldırır.
    pub fn enqueue(&self, app: &AppHandle, spec: TaskSpec) -> String {
        if let Some(pid) = &spec.package_id {
            let same = |x: &Entry| x.spec.package_id.as_deref() == Some(pid.as_str());
            if let Some(id) = self.entries.guard().values().find(|x| same(x) && matches!(x.info.state, TaskState::Queued | TaskState::Running | TaskState::Verifying)).map(|x| x.spec.id.clone()) {
                return id;
            }
            if let Some(id) = self.resume_package(app, pid) {
                return id;
            }
            let stale: Vec<String> = self.entries.guard().values().filter(|x| same(x)).map(|x| x.spec.id.clone()).collect();
            self.forget(app, &stale);
        }
        let id = spec.id.clone();
        let info = self.insert(spec, TaskState::Queued, 0, 0);
        persist(app, &id);
        let _ = app.emit("task", &info);
        spawn(app.clone(), id.clone());
        id
    }

    /// Görevleri listeden ve veritabanından siler (dosyalara dokunmaz).
    fn forget(&self, app: &AppHandle, ids: &[String]) {
        if ids.is_empty() {
            return;
        }
        {
            let mut e = self.entries.guard();
            ids.iter().for_each(|id| {
                e.remove(id);
            });
        }
        self.order.guard().retain(|x| !ids.contains(x));
        let _ = st(app).try_db(|c| {
            for id in ids {
                c.execute("DELETE FROM tasks WHERE id = ?1", [id])?;
            }
            Ok(())
        });
        let _ = app.emit("tasks-changed", ());
    }

    /// Veri klasörü değişmeden önce süren görevleri duraklatır ve gerçekten durmalarını bekler.
    /// Duraklatılan görevlerin kimliklerini döndürür (taşıma sonrası sürdürmek için).
    pub async fn pause_all(&self, app: &AppHandle) -> Result<Vec<String>> {
        let busy = |x: &Entry| matches!(x.info.state, TaskState::Queued | TaskState::Running | TaskState::Verifying);
        let ids: Vec<String> = self.entries.guard().values().filter(|x| busy(x)).map(|x| x.spec.id.clone()).collect();
        ids.iter().for_each(|id| self.pause(app, id));
        for _ in 0..150 {
            if !self.entries.guard().values().any(busy) {
                return Ok(ids);
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        ids.iter().for_each(|id| self.resume(app, id));
        Err(anyhow!("Süren bir kurulum var; bitmesini bekleyip yeniden deneyin"))
    }

    /// Bellekteki görev listesini boşaltır (başka bir veri klasörüne geçerken; kayıtlar eski
    /// klasörün veritabanında kalır).
    pub fn reset(&self, app: &AppHandle) {
        self.entries.guard().clear();
        self.order.guard().clear();
        let _ = app.emit("tasks-changed", ());
    }

    /// Uygulama açılışında yarım kalan görevleri "duraklatıldı" olarak geri yükler.
    pub fn restore(&self, app: &AppHandle) {
        let root = st(app).cfg().data_dir;
        let rows: Vec<(String, String, i64, i64)> = st(app)
            .try_db(|c| {
                let mut s = c.prepare("SELECT spec, state, COALESCE(downloaded,0), COALESCE(total,0) FROM tasks WHERE state NOT IN ('done','canceled')")?;
                let r = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?.collect::<std::result::Result<Vec<_>, _>>()?;
                Ok(r)
            })
            .unwrap_or_default();
        for (raw, state, d, t) in rows {
            match serde_json::from_str::<TaskSpec>(&raw) {
                Ok(mut spec) => {
                    if self.entries.guard().contains_key(&spec.id) {
                        continue;
                    }
                    // veri klasörü taşınmış ya da sürücü harfi değişmiş olabilir
                    if let (Some(root), Job::Http { dest, .. } | Job::Extract { dest, .. } | Job::Copy { dest, .. }) = (&root, &mut spec.job) {
                        *dest = crate::config::rebase(std::path::Path::new(dest), root).to_string_lossy().into();
                    }
                    let s = if state == "error" { TaskState::Error } else { TaskState::Paused };
                    self.insert(spec, s, d.max(0) as u64, t.max(0) as u64);
                }
                // Artık desteklenmeyen iş türleri (ör. eski Ollama indirmeleri) kayıttan silinir.
                Err(_) => {
                    let _ = st(app).try_db(|c| Ok(c.execute("DELETE FROM tasks WHERE spec = ?1", [&raw])?));
                }
            }
        }
    }

    pub fn pause(&self, app: &AppHandle, id: &str) {
        match self.entries.guard().get_mut(id) {
            Some(e) if matches!(e.info.state, TaskState::Queued | TaskState::Running | TaskState::Verifying) => {
                e.stop.store(STOP_PAUSE, Ordering::Relaxed);
                if e.info.state == TaskState::Queued {
                    e.info.state = TaskState::Paused;
                }
            }
            _ => return,
        }
        emit(app, id, true);
        persist(app, id);
    }

    pub fn resume(&self, app: &AppHandle, id: &str) {
        let ok = {
            let mut e = self.entries.guard();
            match e.get_mut(id) {
                Some(x) if matches!(x.info.state, TaskState::Paused | TaskState::Error) => {
                    x.stop = Arc::new(AtomicU8::new(STOP_NONE));
                    x.info.state = TaskState::Queued;
                    x.info.error = None;
                    x.info.speed = 0.0;
                    x.last_bytes = (Instant::now(), x.info.downloaded);
                    true
                }
                _ => false,
            }
        };
        if ok {
            emit(app, id, true);
            spawn(app.clone(), id.to_string());
        }
    }

    pub fn cancel(&self, app: &AppHandle, id: &str) {
        let (spec, was_running) = {
            let mut e = self.entries.guard();
            match e.get_mut(id) {
                // bitmiş görev iptal edilemez ("kurulu" bir paket iptal edilmiş görünmesin)
                Some(x) if x.info.state != TaskState::Done => {
                    x.stop.store(STOP_CANCEL, Ordering::Relaxed);
                    let running = matches!(x.info.state, TaskState::Running | TaskState::Verifying);
                    if !running {
                        x.info.state = TaskState::Canceled;
                    }
                    (Some(x.spec.clone()), running)
                }
                _ => return,
            }
        };
        if let (Some(spec), false) = (spec, was_running) {
            tauri::async_runtime::spawn(async move { remove_partial(&spec).await });
        }
        emit(app, id, true);
        persist(app, id);
    }

    pub fn clear_finished(&self, app: &AppHandle) {
        let mut e = self.entries.guard();
        let ids: Vec<String> = e.iter().filter(|(_, x)| matches!(x.info.state, TaskState::Done | TaskState::Canceled)).map(|(k, _)| k.clone()).collect();
        for id in &ids {
            e.remove(id);
        }
        self.order.guard().retain(|x| !ids.contains(x));
        drop(e);
        let _ = st(app).try_db(|c| {
            c.execute("DELETE FROM tasks WHERE state IN ('done','canceled')", [])?;
            Ok(())
        });
    }

    /// Yalnızca bu çalıştırmaya (durdurma bayrağına) ait görevi günceller. Hızlı duraklat → sürdür
    /// sonrasında eski döngünün yeni çalıştırmanın durumunu ezmesini önler.
    fn set_own<F: FnOnce(&mut TaskInfo)>(&self, id: &str, stop: &Arc<AtomicU8>, f: F) -> bool {
        match self.entries.guard().get_mut(id) {
            Some(e) if Arc::ptr_eq(&e.stop, stop) => {
                f(&mut e.info);
                true
            }
            _ => false,
        }
    }

    fn set<F: FnOnce(&mut TaskInfo)>(&self, id: &str, f: F) {
        if let Some(e) = self.entries.guard().get_mut(id) {
            f(&mut e.info);
        }
    }

    fn stop_flag(&self, id: &str) -> Option<Arc<AtomicU8>> {
        self.entries.guard().get(id).map(|e| e.stop.clone())
    }

    fn spec(&self, id: &str) -> Option<TaskSpec> {
        self.entries.guard().get(id).map(|e| e.spec.clone())
    }
}

/// İptal edilen görevin yarım dosyasını siler. Yazan süreç yeni kapatıldıysa Windows dosyayı
/// kısa süre kilitli tutabilir; bu yüzden birkaç kez denenir.
async fn remove_partial(spec: &TaskSpec) {
    if let Job::Http { dest, .. } | Job::Extract { dest, .. } | Job::Copy { dest, .. } = &spec.job {
        let part = part_path(&PathBuf::from(dest));
        for _ in 0..15 {
            match std::fs::remove_file(&part) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => tokio::time::sleep(Duration::from_millis(200)).await,
                _ => return,
            }
        }
    }
}

pub fn part_path(dest: &std::path::Path) -> PathBuf {
    let mut s = dest.as_os_str().to_owned();
    s.push(".part");
    PathBuf::from(s)
}

fn emit(app: &AppHandle, id: &str, force: bool) {
    let st = st(app);
    let info = {
        let mut e = st.tasks.entries.guard();
        let Some(x) = e.get_mut(id) else { return };
        if !force && x.last_emit.elapsed() < Duration::from_millis(250) {
            return;
        }
        x.last_emit = Instant::now();
        x.info.clone()
    };
    let _ = app.emit("task", &info);
}

fn persist(app: &AppHandle, id: &str) {
    let st = st(app);
    let data = {
        let e = st.tasks.entries.guard();
        e.get(id).map(|x| (serde_json::to_string(&x.spec).unwrap_or_default(), serde_json::to_value(x.info.state).ok(), x.info.downloaded, x.info.total, x.info.error.clone()))
    };
    if let Some((spec, state, d, t, er)) = data {
        let state = state.and_then(|v| v.as_str().map(|s| s.to_string())).unwrap_or_default();
        let _ = st.try_db(|c| {
            c.execute(
                "INSERT INTO tasks(id, spec, state, downloaded, total, error) VALUES(?1,?2,?3,?4,?5,?6)
                 ON CONFLICT(id) DO UPDATE SET spec=excluded.spec, state=excluded.state, downloaded=excluded.downloaded, total=excluded.total, error=excluded.error",
                rusqlite::params![id, spec, state, d as i64, t as i64, er],
            )?;
            Ok(())
        });
    }
}

/// Görev ilerleme bildirici.
#[derive(Clone)]
pub struct Progress {
    pub app: AppHandle,
    pub id: String,
}

impl Progress {
    pub fn bytes(&self, done: u64, total: u64) {
        let st = st(&self.app);
        if let Some(e) = st.tasks.entries.guard().get_mut(&self.id) {
            let (t0, b0) = e.last_bytes;
            let dt = t0.elapsed().as_secs_f64();
            if dt >= 1.0 {
                let inst = (done.saturating_sub(b0)) as f64 / dt;
                e.info.speed = if e.info.speed == 0.0 { inst } else { e.info.speed * 0.6 + inst * 0.4 };
                e.last_bytes = (Instant::now(), done);
            }
            e.info.downloaded = done;
            e.info.total = total;
        }
        emit(&self.app, &self.id, false);
    }

    pub fn message(&self, msg: impl Into<String>) {
        let m = msg.into();
        st(&self.app).tasks.set(&self.id, |i| i.message = Some(m));
        emit(&self.app, &self.id, true);
    }
}

fn spawn(app: AppHandle, id: String) {
    tauri::async_runtime::spawn(async move {
        let Some(stop) = st(&app).tasks.stop_flag(&id) else { return };
        // Ayrı görevde çalışır: beklenmedik bir çökme (panic) görevi sonsuza dek "sürüyor" bırakmasın
        if tauri::async_runtime::spawn(run(app.clone(), id.clone(), stop.clone())).await.is_err() {
            let set = st(&app).tasks.set_own(&id, &stop, |i| {
                i.state = TaskState::Error;
                i.error = Some("Beklenmeyen bir hata oluştu; ▶ ile yeniden deneyin".into());
                i.speed = 0.0;
            });
            if set {
                emit(&app, &id, true);
                persist(&app, &id);
            }
        }
    });
}

/// Eşzamanlılık yuvası; hata ya da çökme olsa da bırakılır.
struct Slot(AppHandle);

impl Drop for Slot {
    fn drop(&mut self) {
        let s = st(&self.0);
        s.tasks.running.fetch_sub(1, Ordering::SeqCst);
        s.tasks.notify.notify_waiters();
    }
}

async fn run(app: AppHandle, id: String, stop: Arc<AtomicU8>) {
    // Küçük yardımcı araç indirmeleri (kiwix-serve, go-pmtiles) eşzamanlılık sınırına takılmaz:
    // onlara bağlı harita görevleri bir yuvayı tutarken araç kuyrukta kalıp kilitlenmesin.
    let is_tool = st(&app).tasks.spec(&id).and_then(|s| s.package_id).map(|p| p.starts_with("tool-")).unwrap_or(false);
    // eşzamanlılık kapısı
    loop {
        if stop.load(Ordering::Relaxed) != STOP_NONE {
            let canceled = stop.load(Ordering::Relaxed) == STOP_CANCEL;
            if st(&app).tasks.set_own(&id, &stop, |i| i.state = if canceled { TaskState::Canceled } else { TaskState::Paused }) {
                emit(&app, &id, true);
                persist(&app, &id);
            }
            return;
        }
        let max = st(&app).cfg().max_concurrent.clamp(1, 8);
        let mgr = &st(&app).tasks;
        let cur = mgr.running.load(Ordering::SeqCst);
        if is_tool {
            mgr.running.fetch_add(1, Ordering::SeqCst);
            break;
        }
        if cur < max && mgr.running.compare_exchange(cur, cur + 1, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            break;
        }
        let s = st(&app);
        let n = s.tasks.notify.notified();
        let _ = tokio::time::timeout(Duration::from_secs(1), n).await;
    }
    let _slot = Slot(app.clone());
    let started = st(&app).tasks.set_own(&id, &stop, |i| {
        i.state = TaskState::Running;
        i.message = None;
    });
    if !started {
        return;
    }
    emit(&app, &id, true);
    persist(&app, &id);

    let spec = st(&app).tasks.spec(&id);
    let result = match spec.clone() {
        // Duraklat/iptal anında etkili olsun: iş kendi kontrol noktasına gelmeyi beklemeden kesilir.
        // Kesilen indirmenin .part dosyası kalır (kaldığı yerden sürer); veritabanı yazımları
        // eşzamanlı (await içermeyen) bloklarda olduğu için yarım kalmaz; alt süreçler kill_on_drop ile kapanır.
        Some(spec) => tokio::select! {
            r = execute(&app, &spec, &stop) => r,
            _ = crate::turkiye::until_stopped(&stop) => Ok(Outcome::Interrupted),
        },
        None => Err(anyhow!("görev bulunamadı")),
    };
    let final_state = match result {
        Ok(Outcome::Completed) => {
            let mut post_err = None;
            if let Some(spec) = &spec {
                for a in &spec.then {
                    if let Err(e) = crate::packages::post_action(&app, spec, a).await {
                        post_err = Some(e.to_string());
                        break;
                    }
                }
            }
            match post_err {
                None => (TaskState::Done, None),
                Some(e) => (TaskState::Error, Some(e)),
            }
        }
        Ok(Outcome::Interrupted) => {
            if stop.load(Ordering::Relaxed) == STOP_CANCEL {
                if let Some(s) = &spec {
                    remove_partial(s).await;
                }
                (TaskState::Canceled, None)
            } else {
                (TaskState::Paused, None)
            }
        }
        Err(e) => (TaskState::Error, Some(e.to_string())),
    };
    let own = st(&app).tasks.set_own(&id, &stop, |i| {
        i.state = final_state.0;
        i.error = final_state.1.clone();
        i.speed = 0.0;
        if i.state == TaskState::Done && i.total > 0 {
            i.downloaded = i.total;
        }
    });
    if own {
        emit(&app, &id, true);
        persist(&app, &id);
    }
    if final_state.0 == TaskState::Done {
        let _ = app.emit("installed-changed", &id);
    }
}

async fn execute(app: &AppHandle, spec: &TaskSpec, stop: &AtomicU8) -> Result<Outcome> {
    let progress = Progress { app: app.clone(), id: spec.id.clone() };
    match &spec.job {
        Job::Http { url, dest, sha256, md5, size } => {
            let cfg = st(app).cfg();
            crate::net::check_url(url, &cfg.extra_hosts)?;
            let dest = PathBuf::from(dest);
            let part = part_path(&dest);
            let client = st(app).http.clone();
            let mut attempt = 0;
            loop {
                let before = tokio::fs::metadata(&part).await.map(|m| m.len()).unwrap_or(0);
                attempt += 1;
                let p = progress.clone();
                match download::download_resumable(&client, url, &part, *size, stop, move |d, t| p.bytes(d, t)).await {
                    Ok(Outcome::Interrupted) => return Ok(Outcome::Interrupted),
                    Ok(Outcome::Completed) => break,
                    // Geçici ağ sorunlarında 8 kez, artan aralıklarla (en çok 30 sn) yeniden dene;
                    // her deneme indirilen kısmı korur (HTTP Range).
                    Err(e) if attempt < 8 && stop.load(Ordering::Relaxed) == STOP_NONE && !e.is::<download::Permanent>() => {
                        // büyük dosyalarda her kopmada biraz ilerleniyorsa deneme hakkı tükenmesin
                        if tokio::fs::metadata(&part).await.map(|m| m.len()).unwrap_or(0) > before + (1 << 20) {
                            attempt = 1;
                        }
                        progress.message(format!("Bağlantı sorunu, yeniden deneniyor ({attempt}/7): {e}"));
                        tokio::time::sleep(Duration::from_secs((2u64 << attempt.min(4)).min(30))).await;
                    }
                    Err(e) => return Err(e),
                }
            }
            st(app).tasks.set(&spec.id, |i| i.state = TaskState::Verifying);
            emit(app, &spec.id, true);
            let (sha, md) = (sha256.clone(), md5.clone());
            let part2 = part.clone();
            let verified = tokio::task::spawn_blocking(move || download::verify(&part2, sha.as_deref(), md.as_deref())).await?;
            if let Err(e) = verified {
                let _ = std::fs::remove_file(&part);
                return Err(e);
            }
            if dest.exists() {
                let _ = std::fs::remove_file(&dest);
            }
            std::fs::rename(&part, &dest)?;
            Ok(Outcome::Completed)
        }
        Job::Extract { source, dest, bbox, maxzoom } => crate::maps::run_extract(app, source, dest, *bbox, *maxzoom, stop, &progress).await,
        Job::Import { what, arg } => crate::turkiye::run_import(app, what, arg.as_deref(), stop, &progress).await,
        Job::Copy { src, dest, sha256 } => crate::llm::copy_verified(src, dest, sha256.as_deref(), stop, &progress).await,
    }
}
