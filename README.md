# 🔍 reaper

A **blazing-fast**, single-binary dead code finder for any codebase — inspired by [Ruff](https://github.com/astral-sh/ruff).

No git required. No runtime. Just drop the binary and run it on any folder.

```
reaper scan ./my-project
```

---

## Features

- 🦀 **Written in Rust** — single binary, zero dependencies at runtime
- ⚡ **Parallel analysis** via `rayon` — scales with your CPU
- 🌳 **Real AST parsing** via `tree-sitter` — not just regex
- 📁 **Works on any directory** — no git required; respects `.gitignore` / `.ignore` if present
- 🐍 **Python** — finds unused functions, classes, and variables
- 🟨 **JavaScript / TypeScript** — finds unused declarations and exports
- 🎨 **Beautiful terminal output** with inline code snippets
- 🌐 **HTML report** — self-contained, dark theme, clickable sidebar
- 🔧 **Interactive fix mode** — review and delete/comment/skip each finding
- 🚫 **Whitelist** — suppress false positives via `.reaper.toml`
- 🤖 **CI-friendly** — JSON output + non-zero exit code when dead code is found

---

## Installation

### From source (requires Rust)

```bash
# Install Rust if needed
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Clone and build
git clone https://github.com/pafechet/reaper
cd reaper
cargo build --release

# Add to PATH
cp target/release/reaper /usr/local/bin/
```

### Run without installing

```bash
cargo run -- scan ./my-project
```

---

## Usage

### `scan` — Find dead code

```bash
# Scan current directory, print to terminal
reaper scan .

# Scan a specific path
reaper scan ./src

# Only report high-confidence findings (default: 60)
reaper scan . --min-confidence 90

# Generate a self-contained HTML report
reaper scan . --format html --output report.html

# Open HTML report immediately in browser
reaper scan . --format html --open

# Output JSON for CI pipelines
reaper scan . --format json
reaper scan . --format json | jq '.[] | .name'
```

### `fix` — Interactively remove dead code

```bash
reaper fix .
```

For each dead symbol you'll be prompted:

```
  [1/5]  fn  sanitize_input  in utils.py:22
    21 │
  ▶ 22 │ def sanitize_input(text: str) -> str:
    23 │     return text.strip().lower().replace(" ", "_")

  > skip         — keep it, do nothing
    delete       — remove the line(s)
    comment out  — prefix with # or //
    whitelist    — never flag this name again
    quit         — stop fix mode
```

---

## Terminal Output

```
  ▸ src/utils.py
     fn  100%  line 22  sanitize_input  — never referenced
        21 │
      ▶ 22 │ def sanitize_input(text: str) -> str:
        23 │     return text.strip().lower()

     fn  100%  line 30  retry_request   — never referenced
        ...

  ◆ Found 5 dead symbols across 2 files
    3 functions
    2 classes

  → Run reaper fix <path> to interactively delete dead code.
```

---

## Configuration — `.reaper.toml`

Place a `.reaper.toml` in the root of your project:

```toml
# Names to never flag (false positives, framework hooks, etc.)
whitelist = [
  "on_event",
  "register",
  "celery_app",
]

# Glob patterns to skip
ignore_patterns = [
  "tests/**",
  "migrations/**",
  "**/fixtures/**",
]
```

The `fix` command's **whitelist** action writes to this file automatically.

---

## Supported Languages

| Language | Extensions | What's detected |
|---|---|---|
| Python | `.py` | Unused `def`, `class`, top-level variables |
| JavaScript | `.js`, `.mjs`, `.cjs` | Unused function/class/variable declarations |
| TypeScript | `.ts`, `.tsx`, `.jsx` | Same as JavaScript |

> **Note:** Dynamic dispatch, `eval()`, `getattr()`, and `__all__` exports can cause
> false positives. Use the whitelist to suppress them.

---

## CI Integration

```yaml
# .github/workflows/reaper.yml
- name: Check dead code
  run: |
    reaper scan . --format json --min-confidence 90 > dead.json
    cat dead.json | jq 'length'
```

`reaper scan` exits with code `1` if any findings are found, `0` if clean.

---

## How It Works

1. **Walk** the directory using `ignore` crate (respects `.gitignore`)
2. **Detect language** from file extension
3. **Parse** each file into an AST using `tree-sitter`
4. **Collect definitions** — all `def`/`class`/`function` declarations with their locations
5. **Collect usages** — all identifier occurrences across the whole project
6. **Cross-reference** — definitions with zero usages outside their own declaration line = dead code
7. **Report** results in your chosen format

---

## Comparison with other tools

| Tool | Language | Requires | Speed |
|---|---|---|---|
| **reaper** | Any dir | Nothing | ⚡⚡⚡ |
| Vulture | Python only | Python runtime | ⚡⚡ |
| Knip | JS/TS only | Node.js | ⚡ |
| deadcode | Python only | Python runtime | ⚡⚡ |

---

## License

MIT
