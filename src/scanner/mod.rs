pub mod finding;
mod javascript;
mod python;

use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use std::path::PathBuf;

use crate::config::Config;
use crate::walker::Walker;
use finding::Finding;

pub struct Scanner {
    pub root: PathBuf,
    pub config: Config,
    pub min_confidence: u8,
}

impl Scanner {
    pub fn new(root: PathBuf, config: Config, min_confidence: u8) -> Self {
        Scanner {
            root,
            config,
            min_confidence,
        }
    }

    pub fn scan(&self) -> Result<Vec<Finding>> {
        let walker = Walker::new(self.root.clone());

        let pb = ProgressBar::new_spinner();
        pb.set_style(
            ProgressStyle::default_spinner()
                .template("{spinner:.cyan} {msg}")
                .unwrap(),
        );
        pb.set_message("Collecting files...");
        pb.enable_steady_tick(std::time::Duration::from_millis(80));

        let py_files = walker.files_with_extensions(&["py"]);
        let js_files = walker.files_with_extensions(&["js", "ts", "jsx", "tsx", "mjs", "cjs"]);

        let total = py_files.len() + js_files.len();
        pb.set_message(format!("Analysing {total} files..."));

        // Run both analyzers in parallel
        let (py_result, js_result) = rayon::join(
            || python::analyze(&py_files),
            || javascript::analyze(&js_files),
        );

        pb.finish_and_clear();

        let mut findings: Vec<Finding> = Vec::new();

        match py_result {
            Ok(f) => findings.extend(f),
            Err(e) => eprintln!("⚠️  Python analyzer error: {e}"),
        }
        match js_result {
            Ok(f) => findings.extend(f),
            Err(e) => eprintln!("⚠️  JS analyzer error: {e}"),
        }

        // Apply config filters
        findings.retain(|f| {
            f.confidence >= self.min_confidence && !self.config.is_whitelisted(&f.name)
        });

        // Sort: by file path, then line number
        findings.sort_by(|a, b| a.file.cmp(&b.file).then(a.line.cmp(&b.line)));

        Ok(findings)
    }
}
