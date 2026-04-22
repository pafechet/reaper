use anyhow::Result;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::scanner::finding::{Finding, FindingKind};

pub struct HtmlReporter;

impl HtmlReporter {
    pub fn new() -> Self {
        HtmlReporter
    }

    pub fn report(&self, findings: &[Finding], root: &Path, out: &Path) -> Result<()> {
        let html = self.render(findings, root);
        std::fs::write(out, html)?;
        Ok(())
    }

    fn render(&self, findings: &[Finding], root: &Path) -> String {
        let mut by_file: BTreeMap<&PathBuf, Vec<&Finding>> = BTreeMap::new();
        for f in findings {
            by_file.entry(&f.file).or_default().push(f);
        }

        let sidebar_items: String = by_file
            .iter()
            .map(|(file, items)| {
                let rel = file.strip_prefix(root).unwrap_or(file);
                let file_id = sanitize_id(&file.display().to_string());
                let badges: String = items
                    .iter()
                    .map(|f| {
                        let cls = match f.kind {
                            FindingKind::Function => "badge-fn",
                            FindingKind::Class => "badge-cls",
                            FindingKind::Variable => "badge-var",
                        };
                        format!(
                            "<a class=\"sidebar-item {cls}\" href=\"#{file_id}-{line}\">{name} <span class=\"lnum\">:{line}</span></a>",
                            cls = cls,
                            file_id = file_id,
                            line = f.line,
                            name = escape_html(&f.name),
                        )
                    })
                    .collect();
                format!(
                    r#"<div class="sidebar-file"><div class="sidebar-filename">{rel}</div>{badges}</div>"#,
                    rel = escape_html(&rel.display().to_string()),
                    badges = badges
                )
            })
            .collect();

        let main_content: String = by_file
            .iter()
            .map(|(file, items)| {
                let rel = file.strip_prefix(root).unwrap_or(file);
                let file_id = sanitize_id(&file.display().to_string());

                let dead_lines: std::collections::HashSet<usize> =
                    items.iter().map(|f| f.line).collect();

                // Read full file content
                let source = std::fs::read_to_string(file).unwrap_or_default();
                let all_lines: Vec<&str> = source.lines().collect();

                let code_rows: String = all_lines
                    .iter()
                    .enumerate()
                    .map(|(i, line)| {
                        let ln = i + 1;
                        let is_dead = dead_lines.contains(&ln);
                        let row_class = if is_dead { "dead-line" } else { "" };
                        let anchor = if is_dead {
                            let id = format!("{file_id}-{ln}");
                            format!(r#" id="{id}""#)
                        } else {
                            String::new()
                        };
                        let marker = if is_dead { "◀" } else { "" };
                        format!(
                            r#"<tr class="{row_class}"{anchor}><td class="ln">{ln}</td><td class="marker">{marker}</td><td class="code">{code}</td></tr>"#,
                            row_class = row_class,
                            anchor = anchor,
                            ln = ln,
                            marker = marker,
                            code = escape_html(line),
                        )
                    })
                    .collect();

                format!(
                    r#"<div class="file-block">
  <div class="file-header">
    <span class="file-icon">📄</span>
    <span class="file-path">{rel}</span>
    <span class="finding-count">{count} dead symbol{s}</span>
  </div>
  <div class="code-wrapper">
    <table class="code-table"><tbody>{rows}</tbody></table>
  </div>
</div>"#,
                    rel = escape_html(&rel.display().to_string()),
                    count = items.len(),
                    s = if items.len() == 1 { "" } else { "s" },
                    rows = code_rows
                )
            })
            .collect();

        let total = findings.len();
        let files = by_file.len();
        let summary = if findings.is_empty() {
            "<p style='color:#4ade80;font-size:1.2rem'>✓ No dead code found!</p>".to_string()
        } else {
            format!(
                "<p>{total} dead symbol{s} across {files} file{fs}</p>",
                total = total,
                s = if total == 1 { "" } else { "s" },
                files = files,
                fs = if files == 1 { "" } else { "s" }
            )
        };

        format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>reaper report</title>
<style>
*, *::before, *::after {{ box-sizing: border-box; margin: 0; padding: 0; }}
:root {{
  --bg: #0d1117; --surface: #161b22; --border: #30363d;
  --text: #e6edf3; --muted: #8b949e; --accent: #58a6ff;
  --dead: #ff6b6b; --dead-bg: #3d1a1a; --dead-border: #8b1a1a;
  --fn-color: #58a6ff; --cls-color: #bc8cff; --var-color: #ffa657;
}}
body {{ font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  background: var(--bg); color: var(--text); display: flex; height: 100vh; overflow: hidden; }}

/* Sidebar */
#sidebar {{ width: 280px; min-width: 280px; background: var(--surface); border-right: 1px solid var(--border);
  overflow-y: auto; display: flex; flex-direction: column; }}
#sidebar-header {{ padding: 16px; border-bottom: 1px solid var(--border); }}
#sidebar-header h1 {{ font-size: 1rem; font-weight: 700; color: var(--accent); }}
#sidebar-header .summary {{ font-size: 0.75rem; color: var(--muted); margin-top: 4px; }}
.sidebar-file {{ padding: 8px 12px; border-bottom: 1px solid var(--border); }}
.sidebar-filename {{ font-size: 0.7rem; color: var(--muted); margin-bottom: 4px; font-weight: 600;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
.sidebar-item {{ display: block; font-size: 0.78rem; padding: 3px 6px; border-radius: 4px;
  text-decoration: none; color: var(--text); margin: 2px 0;
  border-left: 3px solid transparent; transition: background 0.15s; }}
.sidebar-item:hover {{ background: var(--border); }}
.badge-fn {{ border-left-color: var(--fn-color); color: var(--fn-color); }}
.badge-cls {{ border-left-color: var(--cls-color); color: var(--cls-color); }}
.badge-var {{ border-left-color: var(--var-color); color: var(--var-color); }}
.line-ref {{ color: var(--muted); font-size: 0.7rem; }}

/* Main */
#main {{ flex: 1; overflow-y: auto; padding: 24px; }}
#topbar {{ display: flex; align-items: center; gap: 12px; margin-bottom: 24px; }}
#topbar h2 {{ font-size: 1.5rem; font-weight: 700; }}
#topbar .badge {{ background: var(--dead); color: #fff; padding: 2px 10px;
  border-radius: 999px; font-size: 0.8rem; font-weight: 700; }}

.file-block {{ margin-bottom: 32px; border: 1px solid var(--border); border-radius: 8px; overflow: hidden; }}
.file-header {{ display: flex; align-items: center; gap: 8px; padding: 10px 16px;
  background: var(--surface); border-bottom: 1px solid var(--border); font-size: 0.85rem; }}
.file-path {{ font-weight: 600; flex: 1; }}
.finding-count {{ font-size: 0.75rem; color: var(--dead); background: var(--dead-bg);
  padding: 2px 8px; border-radius: 999px; }}
.code-wrapper {{ overflow-x: auto; }}
.code-table {{ width: 100%; border-collapse: collapse; font-family: 'JetBrains Mono', 'Fira Code', monospace; font-size: 0.78rem; }}
.code-table td {{ padding: 1px 8px; white-space: pre; vertical-align: top; }}
.ln {{ color: var(--muted); text-align: right; user-select: none; min-width: 40px; border-right: 1px solid var(--border); }}
.marker {{ color: var(--dead); width: 14px; text-align: center; user-select: none; }}
.code {{ color: var(--text); }}
tr.dead-line {{ background: var(--dead-bg); border-left: 3px solid var(--dead-border); }}
tr.dead-line .code {{ color: var(--dead); font-weight: 600; }}
tr:hover {{ background: rgba(255,255,255,0.03); }}
tr.dead-line:hover {{ background: #4a1f1f; }}
::-webkit-scrollbar {{ width: 6px; height: 6px; }}
::-webkit-scrollbar-track {{ background: var(--bg); }}
::-webkit-scrollbar-thumb {{ background: var(--border); border-radius: 3px; }}
</style>
</head>
<body>
<nav id="sidebar">
  <div id="sidebar-header">
    <h1>🔍 reaper</h1>
    <div class="summary">{summary}</div>
  </div>
  {sidebar}
</nav>
<main id="main">
  <div id="topbar">
    <h2>Dead Code Report</h2>
    <span class="badge">{total} found</span>
  </div>
  {content}
</main>
<script>
// Smooth scroll to anchor on sidebar click
document.querySelectorAll('.sidebar-item').forEach(a => {{
  a.addEventListener('click', e => {{
    e.preventDefault();
    const target = document.getElementById(a.getAttribute('href').slice(1));
    if (target) target.scrollIntoView({{ behavior: 'smooth', block: 'center' }});
  }});
}});
</script>
</body>
</html>"#,
            summary = summary,
            sidebar = sidebar_items,
            total = total,
            content = main_content,
        )
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn sanitize_id(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect()
}
