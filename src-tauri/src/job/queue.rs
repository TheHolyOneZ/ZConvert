use crate::converters::{self, Options, Request};
use crate::detect;
use crate::error::AppError;
use crate::job::{ConversionJob, FileEntry, FileStatus, OutputTarget, ProgressEvent};
use crate::settings::ConflictResolution;
use crate::sidecar::{self, Tools};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::{watch, Mutex, OwnedSemaphorePermit, Semaphore};

pub type CancelMap = Arc<Mutex<HashMap<String, watch::Sender<bool>>>>;

pub struct Limiter {
    semaphore: Arc<Semaphore>,
    size: std::sync::Mutex<usize>,
}

impl Limiter {
    pub fn new(size: usize) -> Limiter {
        let size = size.clamp(1, 16);
        Limiter {
            semaphore: Arc::new(Semaphore::new(size)),
            size: std::sync::Mutex::new(size),
        }
    }

    pub fn size(&self) -> usize {
        *self.size.lock().unwrap()
    }

    pub fn resize(&self, wanted: usize) {
        let wanted = wanted.clamp(1, 16);
        let mut size = self.size.lock().unwrap();
        if wanted > *size {
            self.semaphore.add_permits(wanted - *size);
        } else if wanted < *size {
            let shrink = (*size - wanted) as u32;
            let semaphore = Arc::clone(&self.semaphore);
            tauri::async_runtime::spawn(async move {
                if let Ok(permits) = semaphore.acquire_many_owned(shrink).await {
                    permits.forget();
                }
            });
        }
        *size = wanted;
    }

    pub async fn acquire(&self) -> OwnedSemaphorePermit {
        Arc::clone(&self.semaphore)
            .acquire_owned()
            .await
            .expect("the job limiter is never closed")
    }
}

struct Reporter<'a> {
    app: &'a AppHandle,
    job_id: &'a str,
    file_total: usize,
    target_total: usize,
}

impl Reporter<'_> {
    #[allow(clippy::too_many_arguments)]
    fn emit(
        &self,
        file: &FileEntry,
        file_index: usize,
        target: &OutputTarget,
        target_index: usize,
        status: FileStatus,
        output_path: Option<&Path>,
        error: Option<String>,
    ) {
        let _ = self.app.emit(
            "job://progress",
            ProgressEvent {
                job_id: self.job_id.into(),
                file_id: file.id.clone(),
                target_id: target.id.clone(),
                file_index,
                file_total: self.file_total,
                target_index,
                target_total: self.target_total,
                status,
                output_path: output_path.map(|p| p.to_string_lossy().into_owned()),
                error,
            },
        );
    }
}

pub async fn run_job(
    app: AppHandle,
    job: ConversionJob,
    cancels: CancelMap,
    limiter: Arc<Limiter>,
) {
    let (tx, mut cancel) = watch::channel(false);
    cancels.lock().await.insert(job.id.clone(), tx);

    let reporter = Reporter {
        app: &app,
        job_id: &job.id,
        file_total: job.files.len(),
        target_total: job.output_targets.len(),
    };

    let permit = tokio::select! {
        permit = limiter.acquire() => Some(permit),
        _ = sidecar::wait_cancelled(&mut cancel) => None,
    };

    if permit.is_some() {
        let tools = converters::blocking(|| Ok(Tools::locate()))
            .await
            .unwrap_or_default();
        for (file_index, file) in job.files.iter().enumerate() {
            run_file(&reporter, &job, file, file_index, &tools, &mut cancel).await;
        }
    } else {
        for (file_index, file) in job.files.iter().enumerate() {
            for (target_index, target) in job.output_targets.iter().enumerate() {
                reporter.emit(
                    file,
                    file_index,
                    target,
                    target_index,
                    FileStatus::Skipped,
                    None,
                    None,
                );
            }
        }
    }
    drop(permit);

    cancels.lock().await.remove(&job.id);
    let _ = app.emit("job://done", &job.id);
}

async fn run_file(
    reporter: &Reporter<'_>,
    job: &ConversionJob,
    file: &FileEntry,
    file_index: usize,
    tools: &Tools,
    cancel: &mut watch::Receiver<bool>,
) {
    let input = PathBuf::from(&file.path);
    let fail_all = |message: String| {
        for (target_index, target) in job.output_targets.iter().enumerate() {
            reporter.emit(
                file,
                file_index,
                target,
                target_index,
                FileStatus::Failed,
                None,
                Some(message.clone()),
            );
        }
    };

    if !input.is_file() {
        fail_all(format!(
            "{} is no longer there. It may have been moved or deleted.",
            file.name
        ));
        return;
    }
    let from = match detect::detect(&input) {
        Ok(format) => format,
        Err(e) => {
            fail_all(e.to_string());
            return;
        }
    };

    for (target_index, target) in job.output_targets.iter().enumerate() {
        if *cancel.borrow() {
            reporter.emit(
                file,
                file_index,
                target,
                target_index,
                FileStatus::Skipped,
                None,
                None,
            );
            continue;
        }
        reporter.emit(
            file,
            file_index,
            target,
            target_index,
            FileStatus::Converting,
            None,
            None,
        );

        match convert_target(
            &input,
            from,
            target,
            &job.conflict_resolution,
            tools,
            cancel,
        )
        .await
        {
            Ok(Some(path)) => reporter.emit(
                file,
                file_index,
                target,
                target_index,
                FileStatus::Done,
                Some(&path),
                None,
            ),
            Ok(None) => reporter.emit(
                file,
                file_index,
                target,
                target_index,
                FileStatus::Skipped,
                None,
                Some("A file with that name already exists, so it was left alone.".into()),
            ),
            Err(AppError::Cancelled) => reporter.emit(
                file,
                file_index,
                target,
                target_index,
                FileStatus::Skipped,
                None,
                None,
            ),
            Err(e) => reporter.emit(
                file,
                file_index,
                target,
                target_index,
                FileStatus::Failed,
                None,
                Some(e.to_string()),
            ),
        }
    }
}

pub fn desired_path(input: &Path, out_dir: &Path, extension: &str) -> PathBuf {
    let stem = converters::file_stem(input);
    let desired = out_dir.join(format!("{stem}.{extension}"));
    let folded = |p: &Path| {
        p.components()
            .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
            .collect::<Vec<_>>()
    };
    if folded(&desired) == folded(input) {
        out_dir.join(format!("{stem}_converted.{extension}"))
    } else {
        desired
    }
}

async fn convert_target(
    input: &Path,
    from: detect::Format,
    target: &OutputTarget,
    conflict: &ConflictResolution,
    tools: &Tools,
    cancel: &mut watch::Receiver<bool>,
) -> Result<Option<PathBuf>, AppError> {
    let out_dir = target
        .output_dir
        .as_deref()
        .filter(|d| !d.trim().is_empty())
        .map(PathBuf::from)
        .or_else(|| input.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    std::fs::create_dir_all(&out_dir).map_err(|e| {
        AppError::ConversionFailed(format!(
            "Could not create the folder {}: {e}",
            out_dir.display()
        ))
    })?;

    let desired = desired_path(input, &out_dir, target.format.extension());
    if matches!(resolve_conflict(&desired, conflict), ConflictAction::Skip) {
        return Ok(None);
    }

    let tmp = tempfile::Builder::new()
        .prefix(".zconvert-")
        .tempfile_in(&out_dir)
        .map_err(|e| {
            AppError::ConversionFailed(format!("Could not write to {}: {e}", out_dir.display()))
        })?;

    let request = Request {
        input: input.to_path_buf(),
        output: tmp.path().to_path_buf(),
        from,
        to: target.format,
        options: Options {
            quality: target.quality,
            max_dimension: target.max_dimension,
            strip_metadata: target.strip_metadata,
        },
    };
    converters::convert(request, tools, cancel).await?;

    place(tmp, &desired, conflict)
}

fn place(
    mut tmp: tempfile::NamedTempFile,
    desired: &Path,
    conflict: &ConflictResolution,
) -> Result<Option<PathBuf>, AppError> {
    for _ in 0..8 {
        let target = match resolve_conflict(desired, conflict) {
            ConflictAction::Write(path) => path,
            ConflictAction::Skip => return Ok(None),
        };
        let persisted = if *conflict == ConflictResolution::Overwrite {
            tmp.persist(&target)
        } else {
            tmp.persist_noclobber(&target)
        };
        match persisted {
            Ok(file) => {
                drop(file);
                make_readable(&target);
                return Ok(Some(target));
            }
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => tmp = e.file,
            Err(e) => return Err(AppError::Io(e.error)),
        }
    }
    Err(AppError::ConversionFailed(
        "Could not find a free file name.".into(),
    ))
}

#[cfg(unix)]
fn make_readable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644));
}

#[cfg(not(unix))]
fn make_readable(_path: &Path) {}

enum ConflictAction {
    Write(PathBuf),
    Skip,
}

fn resolve_conflict(desired: &Path, strategy: &ConflictResolution) -> ConflictAction {
    if !desired.exists() {
        return ConflictAction::Write(desired.to_path_buf());
    }
    match strategy {
        ConflictResolution::Overwrite => ConflictAction::Write(desired.to_path_buf()),
        ConflictResolution::Skip => ConflictAction::Skip,
        ConflictResolution::Rename => {
            let stem = desired
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("output");
            let ext = desired.extension().and_then(|e| e.to_str()).unwrap_or("");
            let parent = desired.parent().unwrap_or(Path::new("."));
            for i in 1..=9999u32 {
                let candidate = parent.join(format!("{stem}_{i}.{ext}"));
                if !candidate.exists() {
                    return ConflictAction::Write(candidate);
                }
            }
            ConflictAction::Skip
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn resolve_write_when_no_conflict() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("out.jpg");
        for strategy in [
            ConflictResolution::Rename,
            ConflictResolution::Overwrite,
            ConflictResolution::Skip,
        ] {
            match resolve_conflict(&p, &strategy) {
                ConflictAction::Write(path) => assert_eq!(path, p),
                ConflictAction::Skip => panic!("should not skip nonexistent file"),
            }
        }
    }

    #[test]
    fn resolve_overwrite_returns_same_path() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("out.jpg");
        std::fs::write(&p, b"existing").unwrap();
        assert!(
            matches!(resolve_conflict(&p, &ConflictResolution::Overwrite), ConflictAction::Write(path) if path == p)
        );
    }

    #[test]
    fn resolve_skip_returns_skip() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("out.jpg");
        std::fs::write(&p, b"existing").unwrap();
        assert!(matches!(
            resolve_conflict(&p, &ConflictResolution::Skip),
            ConflictAction::Skip
        ));
    }

    #[test]
    fn resolve_rename_skips_existing_suffixes() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("file.png");
        std::fs::write(&p, b"0").unwrap();
        std::fs::write(dir.path().join("file_1.png"), b"1").unwrap();
        std::fs::write(dir.path().join("file_2.png"), b"2").unwrap();
        assert!(
            matches!(resolve_conflict(&p, &ConflictResolution::Rename), ConflictAction::Write(path) if path == dir.path().join("file_3.png"))
        );
    }

    #[test]
    fn placing_with_rename_never_replaces_a_file_that_appeared_meanwhile() {
        let dir = tempdir().unwrap();
        let desired = dir.path().join("photo.webp");
        let first = tempfile::NamedTempFile::new_in(dir.path()).unwrap();
        std::fs::write(first.path(), b"first").unwrap();
        let second = tempfile::NamedTempFile::new_in(dir.path()).unwrap();
        std::fs::write(second.path(), b"second").unwrap();

        let a = place(first, &desired, &ConflictResolution::Rename)
            .unwrap()
            .unwrap();
        let b = place(second, &desired, &ConflictResolution::Rename)
            .unwrap()
            .unwrap();
        assert_eq!(a, desired);
        assert_eq!(b, dir.path().join("photo_1.webp"));
        assert_eq!(std::fs::read(&a).unwrap(), b"first");
        assert_eq!(std::fs::read(&b).unwrap(), b"second");
    }

    #[cfg(unix)]
    #[test]
    fn placed_files_are_readable_by_others() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempdir().unwrap();
        let tmp = tempfile::NamedTempFile::new_in(dir.path()).unwrap();
        let placed = place(tmp, &dir.path().join("x.png"), &ConflictResolution::Rename)
            .unwrap()
            .unwrap();
        assert_eq!(
            std::fs::metadata(placed).unwrap().permissions().mode() & 0o777,
            0o644
        );
    }

    #[test]
    fn output_next_to_an_input_with_the_same_name_gets_a_suffix() {
        let input = Path::new("/a/photo.PNG");
        assert_eq!(
            desired_path(input, Path::new("/a"), "png"),
            PathBuf::from("/a/photo_converted.png")
        );
        assert_eq!(
            desired_path(input, Path::new("/a"), "jpg"),
            PathBuf::from("/a/photo.jpg")
        );
    }

    #[tokio::test]
    async fn the_limiter_never_runs_more_than_its_size() {
        let limiter = Arc::new(Limiter::new(2));
        let running = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let peak = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut handles = Vec::new();
        for _ in 0..6 {
            let (limiter, running, peak) = (limiter.clone(), running.clone(), peak.clone());
            handles.push(tokio::spawn(async move {
                let _permit = limiter.acquire().await;
                let now = running.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                peak.fetch_max(now, std::sync::atomic::Ordering::SeqCst);
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                running.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
            }));
        }
        for h in handles {
            h.await.unwrap();
        }
        assert_eq!(peak.load(std::sync::atomic::Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn growing_the_limiter_adds_room() {
        let limiter = Limiter::new(1);
        let _a = limiter.acquire().await;
        limiter.resize(2);
        let b =
            tokio::time::timeout(std::time::Duration::from_millis(100), limiter.acquire()).await;
        assert!(b.is_ok());
        assert_eq!(limiter.size(), 2);
    }
}
