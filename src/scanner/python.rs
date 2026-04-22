use anyhow::{anyhow, Result};
use std::collections::HashMap;
use std::path::PathBuf;
use tree_sitter::{Parser, Query, QueryCursor};

use super::finding::{Finding, FindingKind, Language};

/// Names that are implicitly called or are entry points — skip them
fn should_skip(name: &str) -> bool {
    // Magic methods
    if name.starts_with("__") && name.ends_with("__") {
        return true;
    }
    // Private-by-convention
    if name.starts_with('_') {
        return true;
    }
    // Common entry points / framework hooks
    matches!(
        name,
        "main"
            | "setup"
            | "teardown"
            | "app"
            | "create_app"
            | "handler"
            | "lambda_handler"
            | "wsgi"
    )
}

/// Extract N lines of context around a given 1-indexed line
fn context_lines(lines: &[String], line: usize, radius: usize) -> Vec<(usize, String)> {
    let start = line.saturating_sub(radius + 1);
    let end = (line + radius).min(lines.len());
    lines[start..end]
        .iter()
        .enumerate()
        .map(|(i, l)| (start + i + 1, l.clone()))
        .collect()
}

pub fn analyze(files: &[PathBuf]) -> Result<Vec<Finding>> {
    let lang = tree_sitter_python::language();

    let def_query = Query::new(
        &lang,
        r#"
        (function_definition name: (identifier) @name)
        (class_definition name: (identifier) @name)
        "#,
    )
    .map_err(|e| anyhow!("Python def query error: {e}"))?;

    let id_query = Query::new(&lang, "(identifier) @id")
        .map_err(|e| anyhow!("Python id query error: {e}"))?;

    let name_idx = def_query.capture_index_for_name("name").unwrap();
    let id_idx = id_query.capture_index_for_name("id").unwrap();

    // Phase 1: collect definitions and file contents
    struct Def {
        name: String,
        file: PathBuf,
        line: usize,
        kind: FindingKind,
    }

    let mut definitions: Vec<Def> = Vec::new();
    // Map: name -> all (file, line) occurrences across the project
    let mut all_occurrences: HashMap<String, Vec<(PathBuf, usize)>> = HashMap::new();
    let mut file_lines: HashMap<PathBuf, Vec<String>> = HashMap::new();

    for file_path in files {
        let source = match std::fs::read_to_string(file_path) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let lines: Vec<String> = source.lines().map(|l| l.to_string()).collect();

        let mut parser = Parser::new();
        parser
            .set_language(&lang)
            .map_err(|e| anyhow!("Parser set_language error: {e}"))?;

        let tree = match parser.parse(&source, None) {
            Some(t) => t,
            None => continue,
        };
        let root = tree.root_node();
        let src_bytes = source.as_bytes();

        // Collect definitions
        let mut def_cursor = QueryCursor::new();
        for m in def_cursor.matches(&def_query, root, src_bytes) {
            for cap in m.captures {
                if cap.index == name_idx {
                    let name = cap.node.utf8_text(src_bytes).unwrap_or("").to_string();
                    let line = cap.node.start_position().row + 1;
                    let kind = cap.node.parent().map_or(FindingKind::Function, |p| {
                        if p.kind() == "class_definition" {
                            FindingKind::Class
                        } else {
                            FindingKind::Function
                        }
                    });
                    if !should_skip(&name) {
                        definitions.push(Def {
                            name: name.clone(),
                            file: file_path.clone(),
                            line,
                            kind,
                        });
                    }
                }
            }
        }

        // Collect all identifier occurrences
        let mut id_cursor = QueryCursor::new();
        for m in id_cursor.matches(&id_query, root, src_bytes) {
            for cap in m.captures {
                if cap.index == id_idx {
                    let name = cap.node.utf8_text(src_bytes).unwrap_or("").to_string();
                    let line = cap.node.start_position().row + 1;
                    all_occurrences
                        .entry(name)
                        .or_default()
                        .push((file_path.clone(), line));
                }
            }
        }

        file_lines.insert(file_path.clone(), lines);
    }

    // Phase 2: cross-reference
    let mut findings = Vec::new();

    for def in &definitions {
        let occurrences = all_occurrences.get(&def.name);

        // A definition is "used" if its name appears at any (file, line) that is NOT the
        // definition line itself
        let is_used = occurrences.map_or(false, |occ| {
            occ.iter()
                .any(|(f, l)| !(f == &def.file && *l == def.line))
        });

        if !is_used {
            let lines = file_lines.get(&def.file).cloned().unwrap_or_default();
            findings.push(Finding {
                file: def.file.clone(),
                line: def.line,
                name: def.name.clone(),
                kind: def.kind.clone(),
                language: Language::Python,
                confidence: 100,
                context: context_lines(&lines, def.line, 2),
            });
        }
    }

    Ok(findings)
}
