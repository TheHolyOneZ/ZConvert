use crate::converters;
use crate::detect;
use crate::error::AppError;
use crate::job::queue::{CancelMap, Limiter};
use crate::job::{ConversionJob, FileEntry, JobStatus};
use crate::presets::Preset;
use crate::settings::{self, AppSettings};
use crate::sidecar::Tools;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::State;
use uuid::Uuid;

pub struct AppState {
    pub cancel_map: CancelMap,
    pub limiter: Arc<Limiter>,
}

#[tauri::command]
pub async fn detect_files(paths: Vec<String>) -> Result<Vec<FileEntry>, AppError> {
    converters::blocking(move || {
        let mut entries = Vec::new();
        for p in paths {
            let path = Path::new(&p);
            if path.is_dir() {
                continue;
            }
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            let detected_format = detect::detect(path).ok();
            entries.push(FileEntry {
                id: Uuid::new_v4().to_string(),
                path: p,
                name,
                size,
                detected_format,
            });
        }
        Ok(entries)
    })
    .await
}

#[tauri::command]
pub fn list_presets() -> Vec<Preset> {
    Preset::builtins()
}

#[tauri::command]
pub async fn start_job(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    mut job: ConversionJob,
) -> Result<String, AppError> {
    if job.output_targets.is_empty() {
        return Err(AppError::Other(
            "Pick at least one format to convert to.".into(),
        ));
    }
    if job.files.is_empty() {
        return Err(AppError::Other("There are no files to convert.".into()));
    }
    if job.id.is_empty() {
        job.id = Uuid::new_v4().to_string();
    }
    job.status = JobStatus::Running;
    let job_id = job.id.clone();
    let cancels = Arc::clone(&state.cancel_map);
    let limiter = Arc::clone(&state.limiter);
    tauri::async_runtime::spawn(crate::job::queue::run_job(app, job, cancels, limiter));
    Ok(job_id)
}

#[tauri::command]
pub async fn cancel_job(state: State<'_, AppState>, job_id: String) -> Result<(), AppError> {
    if let Some(tx) = state.cancel_map.lock().await.get(&job_id) {
        let _ = tx.send(true);
    }
    Ok(())
}

#[tauri::command]
pub async fn reveal_file(app: tauri::AppHandle, path: String) -> Result<(), AppError> {
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .reveal_item_in_dir(&path)
        .map_err(|e| AppError::Other(e.to_string()))
}

#[tauri::command]
pub async fn open_url(app: tauri::AppHandle, url: String) -> Result<(), AppError> {
    use tauri_plugin_opener::OpenerExt;
    if !url.starts_with("https://") {
        return Err(AppError::Other("Only https links can be opened.".into()));
    }
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|e| AppError::Other(e.to_string()))
}

#[tauri::command]
pub async fn load_settings(app: tauri::AppHandle) -> AppSettings {
    settings::load(&app)
}

#[tauri::command]
pub async fn save_settings(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    cfg: AppSettings,
) -> Result<(), AppError> {
    state.limiter.resize(cfg.max_parallel_jobs as usize);
    settings::save(&app, &cfg)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SidecarStatus {
    pub pandoc: bool,
    pub soffice: bool,
    pub heic: bool,
    pub avif: bool,
    pub pandoc_path: Option<String>,
    pub soffice_path: Option<String>,
}

#[tauri::command]
pub async fn check_sidecars() -> Result<SidecarStatus, AppError> {
    converters::blocking(|| {
        let tools = Tools::locate();
        let decoders = converters::decoders();
        let shown = |p: &Option<PathBuf>| p.as_ref().map(|p| p.to_string_lossy().into_owned());
        Ok(SidecarStatus {
            pandoc: tools.pandoc.is_some(),
            soffice: tools.soffice.is_some(),
            heic: decoders.heic,
            avif: decoders.avif,
            pandoc_path: shown(&tools.pandoc),
            soffice_path: shown(&tools.soffice),
        })
    })
    .await
}

#[tauri::command]
pub async fn thumbnail(path: String) -> Result<tauri::ipc::Response, AppError> {
    let bytes = converters::blocking(move || {
        let path = PathBuf::from(path);
        let size = std::fs::metadata(&path)?.len();
        if size > 200 * 1024 * 1024 {
            return Err(AppError::Other("Too large for a preview.".into()));
        }
        let format = detect::detect(&path)?;
        if format.category() != "image" {
            return Err(AppError::Other("No preview for this kind of file.".into()));
        }
        converters::image::thumbnail(&path, format, 96)
    })
    .await?;
    Ok(tauri::ipc::Response::new(bytes))
}
