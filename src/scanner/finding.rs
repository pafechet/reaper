use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FindingKind {
    Function,
    Class,
    Variable,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    Python,
    JavaScript,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub file: PathBuf,
    pub line: usize,
    pub name: String,
    pub kind: FindingKind,
    pub language: Language,
    pub confidence: u8,
    /// Up to 5 surrounding lines for display (line numbers + content)
    pub context: Vec<(usize, String)>,
}

impl Finding {
    pub fn kind_label(&self) -> &'static str {
        match self.kind {
            FindingKind::Function => "fn",
            FindingKind::Class => "class",
            FindingKind::Variable => "var",
        }
    }

    pub fn lang_label(&self) -> &'static str {
        match self.language {
            Language::Python => "py",
            Language::JavaScript => "js",
        }
    }
}
