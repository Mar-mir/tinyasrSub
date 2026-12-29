use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Instant;

use crate::engine::Engine;
use crate::packs;
use crate::settings::Settings;
use crate::subtitle::{self, Cue};

#[derive(Debug, Clone)]
pub enum JobEvent {
    Progress {
        file_name: String,
        cue: usize,
        total_cues: usize,
        file_index: usize,
        total_files: usize,
        elapsed_secs: u64,
    },
    FileDone {
        input: PathBuf,
        output: PathBuf,
        failed_cues: Vec<usize>,
        warnings: Vec<String>,
    },
    Done,
    Cancelled,
    Error(String),
}

pub fn output_path_for(input: &PathBuf, settings: &Settings) -> PathBuf {
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "subtitle".to_string());
    // Drop a trailing language code like movie.en -> movie
    let base = match stem.rsplit_once('.') {
        Some((head, tail))
            if (2..=3).contains(&tail.len())
                && tail.chars().all(|c| c.is_ascii_alphabetic()) =>
        {
            head.to_string()
        }
        _ => stem,
    };
    let name = format!("{base}.fa.srt");
    if settings.output_folder.is_empty() {
        input.with_file_name(name)
    } else {
        PathBuf::from(&settings.output_folder).join(name)
    }
}

pub fn run_translation(
    files: Vec<PathBuf>,
    settings: Settings,
    cancel: Arc<AtomicBool>,
    tx: Sender<JobEvent>,
) {
    let started = Instant::now();
    // The English to Persian model is embedded in the exe itself.
    let mut engine = match Engine::load(&settings.source_language) {
        Ok(e) => e,
        Err(e) => {
            let _ = tx.send(JobEvent::Error(e));
            return;
        }
    };
    let total_files = files.len();
    for (file_index, input) in files.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            let _ = tx.send(JobEvent::Cancelled);
            return;
        }
        let file_name = input
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let data = match std::fs::read(input) {
            Ok(d) => d,
            Err(e) => {
                let _ = tx.send(JobEvent::Error(format!("خواندن {file_name} ناموفق بود: {e}")));
                return;
            }
        };
        let parsed = match subtitle::parse_bytes(&data) {
            Ok(p) => p,
            Err(e) => {
                let _ = tx.send(JobEvent::Error(format!("{file_name}: {e}")));
                return;
            }
        };
        let total_cues = parsed.cues.len();
        let mut out_cues: Vec<Cue> = Vec::with_capacity(total_cues);
        let mut failed: Vec<usize> = Vec::new();
        for (i, cue) in parsed.cues.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                let _ = tx.send(JobEvent::Cancelled);
                return;
            }
            let _ = tx.send(JobEvent::Progress {
                file_name: file_name.clone(),
                cue: i + 1,
                total_cues,
                file_index,
                total_files,
                elapsed_secs: started.elapsed().as_secs(),
            });
            if subtitle::is_passthrough(&cue.text) {
                out_cues.push(cue.clone());
                continue;
            }
            let flat = cue.text.replace('\n', " ");
            match engine.translate(&flat, settings.tone.ctrl_mask(), settings.beam) {
                Ok(translated) if !translated.trim().is_empty() => {
                    out_cues.push(Cue {
                        start_ms: cue.start_ms,
                        end_ms: cue.end_ms,
                        text: subtitle::wrap_persian(translated.trim()),
                    });
                }
                _ => {
                    failed.push(i + 1);
                    out_cues.push(cue.clone());
                }
            }
        }
        let output = output_path_for(input, &settings);
        let bytes = subtitle::write_srt(&out_cues, &settings.subtitle_color);
        if let Err(e) = packs::write_atomic(&output, &bytes) {
            let _ = tx.send(JobEvent::Error(format!(
                "نوشتن فایل خروجی ناموفق بود: {e}"
            )));
            return;
        }
        let _ = tx.send(JobEvent::FileDone {
            input: input.clone(),
            output,
            failed_cues: failed,
            warnings: parsed.warnings,
        });
    }
    let _ = tx.send(JobEvent::Done);
}
