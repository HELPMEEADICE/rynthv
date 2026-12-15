use super::Runtime;
use crate::synthesis::{
    dictionary_import,
    settings::PhonemeVersion,
    voice::{packages, svpk},
};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

enum Completed {
    Voices(usize, Vec<String>),
    Dictionary(PhonemeVersion, tempfile::TempDir),
}
#[derive(Default)]
pub(super) struct Imports {
    pending: Option<Receiver<Result<Completed, String>>>,
    feedback: Option<Result<String, String>>,
}

impl Runtime {
    pub fn importing(&self) -> bool {
        self.imports.pending.is_some()
    }
    pub fn import_feedback(&self) -> Option<&Result<String, String>> {
        self.imports.feedback.as_ref()
    }
    pub fn import_packages(&mut self, files: Vec<PathBuf>) {
        let root = self.library.settings.package_root();
        self.start_import(move || {
            let mut count = 0;
            let mut errors = Vec::new();
            for path in files {
                let result = if svpk::is_package(&path) {
                    svpk::import(&path, false)
                        .map(|_| 1)
                        .map_err(|e| e.to_string())
                } else {
                    root.as_ref().map_err(Clone::clone).and_then(|root| {
                        packages::import(&path, root)
                            .map(|v| v.len())
                            .map_err(|e| e.to_string())
                    })
                };
                match result {
                    Ok(n) => count += n,
                    Err(error) => errors.push(format!("{}: {error}", path.display())),
                }
            }
            Ok(Completed::Voices(count, errors))
        });
    }
    pub fn import_dictionary(&mut self, version: PhonemeVersion, file: PathBuf) {
        self.start_import(move || {
            dictionary_import::prepare(&file, false)
                .map(|dir| Completed::Dictionary(version, dir))
                .map_err(|e| e.to_string())
        });
    }
    fn start_import(&mut self, job: impl FnOnce() -> Result<Completed, String> + Send + 'static) {
        if self.importing() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let repaint = self.repaint.clone();
        self.imports.feedback = None;
        match thread::Builder::new()
            .name("resource-import".into())
            .spawn(move || {
                let _wake = super::events::WakeOnExit(repaint);
                let _ = tx.send(job());
            }) {
            Ok(_) => self.imports.pending = Some(rx),
            Err(error) => self.imports.feedback = Some(Err(error.to_string())),
        }
    }
    pub(super) fn poll_imports(&mut self) {
        let Some(rx) = &self.imports.pending else {
            return;
        };
        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("Resource import stopped".into()),
        };
        self.imports.pending = None;
        self.imports.feedback = Some(result.and_then(|done| match done {
            Completed::Voices(count, errors) => {
                if count > 0 {
                    self.rescan_voices();
                }
                let message = crate::lformat!("已导入 {} 个声库。", count);
                if errors.is_empty() {
                    Ok(message)
                } else {
                    Err(format!("{message}\n{}", errors.join("\n")))
                }
            }
            Completed::Dictionary(version, dir) => {
                let mut settings = self.library.settings.clone();
                settings
                    .phoneme_data
                    .set(version, Some(dir.path().to_owned()));
                if !self.library.update(settings) {
                    return Err(self
                        .library
                        .settings_error()
                        .unwrap_or("Cannot save dictionary settings")
                        .into());
                }
                let path = dir.keep();
                self.rescan_voices();
                Ok(format!("{} · {}", version.label(), path.display()))
            }
        }));
    }
}
