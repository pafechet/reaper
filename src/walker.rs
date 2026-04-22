use ignore::WalkBuilder;
use std::path::PathBuf;

/// Walks any directory respecting .gitignore/.ignore if present — no git required.
pub struct Walker {
    pub root: PathBuf,
}

impl Walker {
    pub fn new(root: PathBuf) -> Self {
        Walker { root }
    }

    pub fn files_with_extensions(&self, exts: &[&str]) -> Vec<PathBuf> {
        let mut files = Vec::new();
        let walker = WalkBuilder::new(&self.root)
            .hidden(false)
            .ignore(true)
            .git_ignore(true)
            .build();

        for entry in walker.flatten() {
            let path = entry.into_path();
            if path.is_file() {
                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    if exts.contains(&ext) {
                        files.push(path);
                    }
                }
            }
        }
        files
    }
}
