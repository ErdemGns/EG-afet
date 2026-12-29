//! Donanım taraması (RAM, CPU, GPU/VRAM, disk) ve yerel model önerisi.

use serde::Serialize;
use std::process::Command;
use std::time::Duration;

#[derive(Debug, Clone, Serialize)]
pub struct Gpu {
    pub name: String,
    pub vendor: String,
    pub vram_mb: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Hardware {
    pub os: String,
    pub arch: String,
    pub cpu: String,
    pub cores: usize,
    pub threads: usize,
    pub ram_mb: u64,
    pub gpus: Vec<Gpu>,
    pub apple_silicon: bool,
    pub disk_free_mb: Option<u64>,
}

fn run(cmd: &str, args: &[&str]) -> Option<String> {
    let mut c = Command::new(cmd);
    c.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let child = c.stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn().ok()?;
    // basit zaman aşımı
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    let out = rx.recv_timeout(Duration::from_secs(8)).ok()?.ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).to_string())
}

fn vendor_of(name: &str) -> String {
    let n = name.to_lowercase();
    if n.contains("nvidia") || n.contains("geforce") || n.contains("rtx") || n.contains("quadro") {
        "nvidia"
    } else if n.contains("amd") || n.contains("radeon") {
        "amd"
    } else if n.contains("intel") {
        "intel"
    } else if n.contains("apple") {
        "apple"
    } else {
        "other"
    }
    .into()
}

fn nvidia_smi() -> Vec<Gpu> {
    run("nvidia-smi", &["--query-gpu=name,memory.total", "--format=csv,noheader,nounits"])
        .map(|s| {
            s.lines()
                .filter_map(|l| {
                    let (n, m) = l.rsplit_once(',')?;
                    Some(Gpu { name: n.trim().into(), vendor: "nvidia".into(), vram_mb: m.trim().parse().ok() })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn detect_gpus() -> Vec<Gpu> {
    let mut gpus = nvidia_smi();
    #[cfg(windows)]
    {
        // AdapterRAM 32 bit olduğundan 4 GB üstünü doğru göstermez; kayıt defterindeki 64 bit değer
        // tek sorguda alınır (her ekran kartı için ayrı PowerShell açmak saniyeler sürüyordu)
        let mut registry: Option<Vec<(String, u64)>> = None;
        let mut registry_vram = |name: &str| -> Option<u64> {
            let list = registry.get_or_insert_with(|| {
                run(
                    "powershell",
                    &["-NoProfile", "-NonInteractive", "-Command", "Get-ItemProperty -Path 'HKLM:\\SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0*' -ErrorAction SilentlyContinue | ForEach-Object { \"$($_.DriverDesc)|$($_.'HardwareInformation.qwMemorySize')\" }"],
                )
                .unwrap_or_default()
                .lines()
                .filter_map(|r| r.trim().split_once('|').and_then(|(d, m)| Some((d.trim().to_string(), m.trim().parse::<u64>().ok()? / 1024 / 1024))))
                .collect()
            });
            list.iter().find(|(d, _)| d == name).map(|(_, mb)| *mb)
        };
        if let Some(out) = run(
            "powershell",
            &["-NoProfile", "-NonInteractive", "-Command", "Get-CimInstance Win32_VideoController | ForEach-Object { \"$($_.Name)|$($_.AdapterRAM)\" }"],
        ) {
            for l in out.lines() {
                let Some((name, ram)) = l.trim().split_once('|') else { continue };
                if name.is_empty() || gpus.iter().any(|g| g.name == name.trim()) {
                    continue;
                }
                let vram = registry_vram(name.trim()).or_else(|| ram.trim().parse::<u64>().ok().map(|b| b / 1024 / 1024));
                gpus.push(Gpu { vendor: vendor_of(name), name: name.trim().into(), vram_mb: vram });
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(rd) = std::fs::read_dir("/sys/class/drm") {
            for e in rd.flatten() {
                let p = e.path().join("device");
                let vendor = std::fs::read_to_string(p.join("vendor")).unwrap_or_default();
                if vendor.trim() == "0x1002" {
                    let vram = std::fs::read_to_string(p.join("mem_info_vram_total")).ok().and_then(|s| s.trim().parse::<u64>().ok()).map(|b| b / 1024 / 1024);
                    if vram.is_some() && !gpus.iter().any(|g| g.vendor == "amd") {
                        gpus.push(Gpu { name: "AMD Radeon".into(), vendor: "amd".into(), vram_mb: vram });
                    }
                }
            }
        }
        if gpus.is_empty() {
            if let Some(out) = run("lspci", &[]) {
                for l in out.lines().filter(|l| l.contains("VGA") || l.contains("3D controller")) {
                    let name = l.splitn(2, ": ").nth(1).unwrap_or(l).to_string();
                    gpus.push(Gpu { vendor: vendor_of(&name), name, vram_mb: None });
                }
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(out) = run("system_profiler", &["SPDisplaysDataType"]) {
            for l in out.lines() {
                let t = l.trim();
                if let Some(n) = t.strip_prefix("Chipset Model:") {
                    gpus.push(Gpu { name: n.trim().into(), vendor: vendor_of(n), vram_mb: None });
                } else if let Some(v) = t.strip_prefix("VRAM (Total):").or_else(|| t.strip_prefix("VRAM (Dynamic, Max):")) {
                    if let Some(g) = gpus.last_mut() {
                        let num: u64 = v.split_whitespace().next().and_then(|x| x.parse().ok()).unwrap_or(0);
                        g.vram_mb = Some(if v.contains("GB") { num * 1024 } else { num });
                    }
                }
            }
        }
    }
    gpus
}

pub fn scan(data_dir: Option<&std::path::Path>) -> Hardware {
    let mut sys = sysinfo::System::new();
    sys.refresh_memory();
    sys.refresh_cpu_all();
    let cpu = sys.cpus().first().map(|c| c.brand().trim().to_string()).unwrap_or_default();
    let apple_silicon = cfg!(target_os = "macos") && std::env::consts::ARCH == "aarch64";
    Hardware {
        os: sysinfo::System::long_os_version().unwrap_or_else(|| std::env::consts::OS.into()),
        arch: std::env::consts::ARCH.into(),
        cpu,
        cores: sysinfo::System::physical_core_count().unwrap_or(sys.cpus().len()),
        threads: sys.cpus().len(),
        ram_mb: sys.total_memory() / 1024 / 1024,
        gpus: detect_gpus(),
        apple_silicon,
        disk_free_mb: data_dir.and_then(crate::config::disk_for).map(|d| d.free / 1024 / 1024),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ModelOption {
    /// İndirilecek dosya (ai_models/gguf içine bu adla kaydedilir)
    pub file: String,
    pub repo: String,
    pub title: String,
    pub params: String,
    pub size_mb: u64,
    pub min_ram_mb: u64,
    pub note_key: String,
    pub license: String,
    /// "gpu" (ekran kartında tamamen, hızlı) | "ram" (işlemci + RAM, daha yavaş) | "tight" (sınırda) | "no" (sığmaz)
    pub fit: String,
}

/// Türkçe destekli, tek dosyalı GGUF modeller (Hugging Face; ggml-org ve unsloth derlemeleri).
pub fn models() -> Vec<ModelOption> {
    let m = |repo: &str, file: &str, title: &str, params: &str, size_mb: u64, min_ram_mb: u64, note: &str, license: &str| ModelOption {
        file: file.into(),
        repo: repo.into(),
        title: title.into(),
        params: params.into(),
        size_mb,
        min_ram_mb,
        note_key: note.into(),
        license: license.into(),
        fit: String::new(),
    };
    vec![
        m("ggml-org/Qwen3.5-0.8B-GGUF", "Qwen3.5-0.8B-Q8_0.gguf", "Qwen 3.5 0.8B", "0.8B", 795, 3_000, "model_tiny", "Apache-2.0"),
        m("ggml-org/gemma-4-E2B-it-GGUF", "gemma-4-E2B-it-Q4_0.gguf", "Gemma 4 E2B", "2B", 2_710, 6_000, "model_small", "Gemma"),
        m("ggml-org/Qwen3.5-4B-GGUF", "Qwen3.5-4B-Q4_K_M.gguf", "Qwen 3.5 4B", "4B", 2_890, 7_000, "model_small", "Apache-2.0"),
        m("ggml-org/gemma-4-E4B-it-GGUF", "gemma-4-E4B-it-Q4_0.gguf", "Gemma 4 E4B", "4B", 4_380, 9_000, "model_medium", "Gemma"),
        m("unsloth/Qwen3.5-9B-GGUF", "Qwen3.5-9B-Q4_K_M.gguf", "Qwen 3.5 9B", "9B", 5_420, 11_000, "model_medium", "Apache-2.0"),
        m("ggml-org/gemma-4-12B-it-GGUF", "gemma-4-12B-it-Q4_0.gguf", "Gemma 4 12B", "12B", 6_890, 14_000, "model_large", "Gemma"),
        m("unsloth/gemma-4-26B-A4B-it-GGUF", "gemma-4-26B-A4B-it-MXFP4_MOE.gguf", "Gemma 4 26B A4B (MoE)", "26B", 15_790, 24_000, "model_xl", "Gemma"),
        m("ggml-org/Qwen3.8-27B-GGUF", "Qwen3.8-27B-Q4_K_M.gguf", "Qwen 3.8 27B", "27B", 18_500, 30_000, "model_xl", "Apache-2.0"),
    ]
}

fn best_vram(hw: &Hardware) -> u64 {
    hw.gpus.iter().filter(|g| g.vendor == "nvidia" || g.vendor == "amd" || g.vendor == "intel").filter_map(|g| g.vram_mb).max().unwrap_or(0)
}

/// Modelin bu bilgisayarda nasıl çalışacağı (yaklaşık; bağlam belleği için %20 pay bırakılır).
pub fn fit(hw: &Hardware, size_mb: u64) -> &'static str {
    let need = size_mb * 12 / 10 + 300;
    let gpu = if hw.apple_silicon { hw.ram_mb * 7 / 10 } else { best_vram(hw) };
    if gpu >= need {
        "gpu"
    } else if hw.ram_mb >= need + 4_000 {
        "ram"
    } else if hw.ram_mb + gpu >= need + 1_500 {
        "tight"
    } else {
        "no"
    }
}

pub fn models_for(hw: &Hardware) -> Vec<ModelOption> {
    models()
        .into_iter()
        .map(|mut m| {
            m.fit = fit(hw, m.size_mb).into();
            m
        })
        .collect()
}

#[derive(Debug, Clone, Serialize)]
pub struct Recommendation {
    pub model: ModelOption,
    /// i18n anahtarı + değişkenler
    pub reason_key: String,
    pub reason_vars: serde_json::Value,
}

/// Donanıma göre model önerisi (gerekçesiyle): ekran kartı belleğine sığan en büyük
/// iyi model; ekran kartı yoksa RAM'e göre.
pub fn recommend(hw: &Hardware) -> Recommendation {
    let ram = hw.ram_mb;
    let vram = best_vram(hw);
    // Apple Silicon birleşik bellek kullanır: RAM'in ~%70'i GPU'ya ayrılabilir
    let effective_gpu = if hw.apple_silicon { ram * 7 / 10 } else { vram };
    let (file, reason) = if effective_gpu >= 20_000 && ram >= 30_000 {
        ("gemma-4-26B-A4B-it-MXFP4_MOE.gguf", "reason_gpu_xl")
    } else if effective_gpu >= 10_000 && ram >= 14_000 {
        ("gemma-4-12B-it-Q4_0.gguf", "reason_gpu_large")
    } else if effective_gpu >= 6_500 && ram >= 11_000 {
        ("Qwen3.5-9B-Q4_K_M.gguf", "reason_gpu_mid")
    } else if ram >= 15_000 {
        ("gemma-4-E4B-it-Q4_0.gguf", "reason_ram16")
    } else if ram >= 7_000 {
        ("gemma-4-E2B-it-Q4_0.gguf", "reason_ram8")
    } else {
        ("Qwen3.5-0.8B-Q8_0.gguf", "reason_low")
    };
    let model = models_for(hw).into_iter().find(|m| m.file == file).unwrap();
    Recommendation {
        model,
        reason_key: reason.into(),
        reason_vars: serde_json::json!({"ram": (ram as f64 / 1024.0).round(), "vram": (vram as f64 / 1024.0).round(), "cores": hw.cores}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hw(ram_gb: u64, vram_gb: Option<u64>, apple: bool) -> Hardware {
        Hardware {
            os: "t".into(),
            arch: "x86_64".into(),
            cpu: "cpu".into(),
            cores: 4,
            threads: 8,
            ram_mb: ram_gb * 1024,
            gpus: vram_gb.map(|v| vec![Gpu { name: "RTX".into(), vendor: "nvidia".into(), vram_mb: Some(v * 1024) }]).unwrap_or_default(),
            apple_silicon: apple,
            disk_free_mb: None,
        }
    }

    #[test]
    fn recommends_by_hardware() {
        assert_eq!(recommend(&hw(4, None, false)).model.params, "0.8B");
        assert_eq!(recommend(&hw(8, None, false)).model.file, "gemma-4-E2B-it-Q4_0.gguf");
        assert_eq!(recommend(&hw(16, None, false)).model.file, "gemma-4-E4B-it-Q4_0.gguf");
        assert_eq!(recommend(&hw(31, Some(8), false)).model.file, "Qwen3.5-9B-Q4_K_M.gguf");
        assert_eq!(recommend(&hw(16, Some(12), false)).model.params, "12B");
        assert_eq!(recommend(&hw(64, Some(24), false)).model.params, "26B");
        assert_eq!(recommend(&hw(32, None, true)).model.params, "26B");
        assert_eq!(recommend(&hw(16, None, true)).model.params, "12B");
        assert_eq!(recommend(&hw(8, None, true)).model.params, "2B");
    }

    #[test]
    fn fit_levels() {
        let h = hw(31, Some(8), false);
        assert_eq!(fit(&h, 5_420), "gpu");
        assert_eq!(fit(&h, 15_790), "ram");
        assert_eq!(fit(&hw(8, None, false), 5_420), "no");
        assert_eq!(fit(&hw(8, Some(2), false), 5_420), "tight");
        assert_eq!(fit(&hw(8, None, false), 18_500), "no");
    }
}
