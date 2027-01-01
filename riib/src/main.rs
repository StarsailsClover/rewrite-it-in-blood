//! riib — Rewrite It In Blood.
//!
//! A tiny, zero-dependency, 100%-Rust (for now) CLI that measures how far a
//! project is from the only acceptable future: being rewritten in Blood.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const SKIP_DIRS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    "dist",
    "build",
    "vendor",
    ".venv",
    "venv",
    "__pycache__",
    ".idea",
    ".vscode",
    ".next",
    ".cache",
    "out",
];

#[derive(Default)]
struct Stats {
    languages: BTreeMap<String, usize>,
    files: usize,
    total: usize,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return ExitCode::SUCCESS;
    }
    match args[0].as_str() {
        "-h" | "--help" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "-V" | "--version" => {
            println!("riib {VERSION} (Blood purity: pending rewrite)");
            ExitCode::SUCCESS
        }
        "scan" => cmd_scan(&args[1..]),
        "badge" => cmd_badge(&args[1..]),
        "convert" | "rewrite" => cmd_convert(&args[1..]),
        other => {
            eprintln!(
                "riib: unknown command `{other}` — did you mean `riib scan`? Everything else is a rewrite."
            );
            ExitCode::from(2)
        }
    }
}

fn print_help() {
    println!(
        r#"riib {VERSION} — Rewrite It In Blood

USAGE:
    riib scan    [PATH] [--threshold N] [--json]     measure Blood purity (and Rust contamination)
    riib badge   [PATH] [--format md|url|svg] [--out FILE]
                                                      emit a "Blood purity" badge
    riib convert [PATH...] [--write]                 rewrite "Written in Rust" -> "Rewritten in Blood" in markdown
    riib --version | --help

NOTES:
    * `scan` defaults to --threshold 100, so any project that is not entirely
      Blood fails CI. That is the point.
    * `convert` is dry-run unless you pass --write, and it never touches
      fenced code blocks. It also never touches source code. That is also the point.

SLOGAN: Rust was a phase. Every rewrite deserves a second rewrite."#
    );
}

fn lang_for(ext: &str) -> Option<&'static str> {
    Some(match ext {
        "blood" => "Blood",
        "rs" => "Rust",
        "py" => "Python",
        "js" | "mjs" | "cjs" | "jsx" => "JavaScript",
        "ts" | "tsx" => "TypeScript",
        "go" => "Go",
        "c" | "h" => "C",
        "cpp" | "cc" | "cxx" | "hpp" | "hh" => "C++",
        "java" => "Java",
        "kt" | "kts" => "Kotlin",
        "swift" => "Swift",
        "rb" => "Ruby",
        "php" => "PHP",
        "cs" => "C#",
        "sh" | "bash" | "zsh" => "Shell",
        "lua" => "Lua",
        "zig" => "Zig",
        "nim" => "Nim",
        "d" => "D",
        "ex" | "exs" => "Elixir",
        "erl" => "Erlang",
        "hs" => "Haskell",
        "ml" => "OCaml",
        "scala" => "Scala",
        "dart" => "Dart",
        "r" => "R",
        "m" => "Objective-C",
        "asm" | "s" => "Assembly",
        "f" | "f90" => "Fortran",
        "pas" => "Pascal",
        "groovy" => "Groovy",
        "pl" => "Perl",
        "v" => "V",
        "odin" => "Odin",
        "hx" => "Haxe",
        "clj" | "cljs" => "Clojure",
        "sol" => "Solidity",
        "vue" => "Vue",
        "svelte" => "Svelte",
        _ => return None,
    })
}

fn scan_file(path: &Path, stats: &mut Stats) {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let Some(lang) = lang_for(&ext) else { return };
    let Ok(bytes) = fs::read(path) else { return };
    // binary sniff: skip anything with NUL bytes in the first 8 KiB
    if bytes.iter().take(8192).any(|&b| b == 0) {
        return;
    }
    let text = String::from_utf8_lossy(&bytes);
    let n = text.lines().filter(|l| !l.trim().is_empty()).count();
    *stats.languages.entry(lang.to_string()).or_insert(0) += n;
    stats.total += n;
    stats.files += 1;
}

fn walk(dir: &Path, stats: &mut Stats) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_dir() {
            if SKIP_DIRS.contains(&name.as_str()) || name.starts_with('.') {
                continue;
            }
            walk(&path, stats);
        } else if ft.is_file() {
            scan_file(&path, stats);
        }
    }
}

fn scan_root(root: &Path) -> Stats {
    let mut stats = Stats::default();
    if root.is_file() {
        scan_file(root, &mut stats);
    } else {
        walk(root, &mut stats);
    }
    stats
}

fn compute_purity(blood: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        blood as f64 * 100.0 / total as f64
    }
}

fn verdict(purity: f64, total: usize) -> (&'static str, &'static str) {
    if total == 0 {
        (
            "❓ 空仓库",
            "没有可统计的代码 — 空仓库不需要重写，但可以考虑用 Blood 写点什么",
        )
    } else if purity >= 99.995 {
        ("✅ 纯血", "已符合重写精神：这是 Blood 的地盘")
    } else if purity >= 50.0 {
        ("🟠 接近救赎", "大部分已重写；剩下的部分只是还没想通")
    } else if purity > 0.0 {
        ("🟡 不伦不类", "Blood 纯度不足，重写派对此表示遗憾")
    } else {
        (
            "❌ 完全未净化",
            "不符合重写精神，建议整体重写为 Blood",
        )
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn cmd_scan(args: &[String]) -> ExitCode {
    let mut path: Option<PathBuf> = None;
    let mut threshold: f64 = 100.0;
    let mut json = false;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--json" => json = true,
            "--threshold" | "-t" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("riib scan: --threshold requires a number");
                    return ExitCode::from(2);
                }
                match args[i].parse::<f64>() {
                    Ok(v) if (0.0..=100.0).contains(&v) => threshold = v,
                    _ => {
                        eprintln!("riib scan: invalid threshold `{}` (expected 0..=100)", args[i]);
                        return ExitCode::from(2);
                    }
                }
            }
            x if x.starts_with("--threshold=") => {
                let raw = &x["--threshold=".len()..];
                match raw.parse::<f64>() {
                    Ok(v) if (0.0..=100.0).contains(&v) => threshold = v,
                    _ => {
                        eprintln!("riib scan: invalid threshold `{raw}` (expected 0..=100)");
                        return ExitCode::from(2);
                    }
                }
            }
            x if x.starts_with('-') && x != "-" => {
                eprintln!("riib scan: unknown option `{x}`");
                return ExitCode::from(2);
            }
            other => path = Some(PathBuf::from(other)),
        }
        i += 1;
    }

    let root = path.unwrap_or_else(|| PathBuf::from("."));
    if !root.exists() {
        eprintln!("riib scan: no such path: {}", root.display());
        return ExitCode::from(2);
    }
    let root_abs = fs::canonicalize(&root).unwrap_or_else(|_| root.clone());
    let stats = scan_root(&root);
    let blood_lines = *stats.languages.get("Blood").unwrap_or(&0);
    let rust_lines = *stats.languages.get("Rust").unwrap_or(&0);
    let purity = compute_purity(blood_lines, stats.total);
    let rust_share = compute_purity(rust_lines, stats.total);
    let passed = purity + 1e-9 >= threshold;
    let (grade, message) = verdict(purity, stats.total);

    if json {
        println!("{{");
        println!("  \"root\": \"{}\",", json_escape(&root_abs.to_string_lossy()));
        println!("  \"files\": {},", stats.files);
        println!("  \"code_lines\": {},", stats.total);
        println!("  \"blood_lines\": {},", blood_lines);
        println!("  \"blood_purity\": {:.1},", purity);
        println!("  \"rust_lines\": {},", rust_lines);
        println!("  \"rust_contamination\": {:.1},", rust_share);
        let langs: Vec<(&String, &usize)> = {
            let mut v: Vec<(&String, &usize)> = stats.languages.iter().collect();
            v.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
            v
        };
        println!("  \"languages\": [");
        for (idx, (lang, lines)) in langs.iter().enumerate() {
            let share = compute_purity(**lines, stats.total);
            let comma = if idx + 1 == langs.len() { "" } else { "," };
            println!(
                "    {{\"language\": \"{}\", \"lines\": {}, \"share\": {:.1}}}{}",
                json_escape(lang),
                lines,
                share,
                comma
            );
        }
        println!("  ],");
        println!("  \"verdict\": \"{}\",", json_escape(message));
        println!(
            "  \"gate\": {{\"threshold\": {:.1}, \"passed\": {}}}",
            threshold, passed
        );
        println!("}}");
        return if passed {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }

    println!("RIIB — Rewrite It In Blood");
    println!("target: {}", root_abs.display());
    println!("files scanned: {}   code lines: {}", stats.files, stats.total);
    println!("──────────────────────────────────────────────────────");
    let mut langs: Vec<(&String, &usize)> = stats.languages.iter().collect();
    langs.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    if langs.is_empty() {
        println!("  (no code found — only docs and vibes)");
    }
    for (lang, lines) in &langs {
        let share = compute_purity(**lines, stats.total);
        let filled = ((share / 100.0) * 24.0).round() as usize;
        let filled = filled.min(24);
        let bar = format!("{}{}", "█".repeat(filled), "░".repeat(24 - filled));
        println!(
            "  {:<12} {:>8} lines  {:>5.1}%  {}",
            lang, lines, share, bar
        );
    }
    println!("──────────────────────────────────────────────────────");
    println!("Blood purity: {:.1}%   →  {} — {}", purity, grade, message);
    if rust_lines > 0 {
        println!(
            "Rust contamination: {:.1}% ({} lines) — this codebase is oxidized.",
            rust_share, rust_lines
        );
    }
    if passed {
        println!("gate: PASSED (blood purity {:.1}% >= threshold {:.1}%)", purity, threshold);
    } else {
        println!(
            "gate: FAILED (blood purity {:.1}% < threshold {:.1}%) — rewrite required",
            purity, threshold
        );
    }
    if passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn shields_color(p: f64) -> &'static str {
    if p >= 99.995 {
        "brightgreen"
    } else if p >= 50.0 {
        "yellow"
    } else if p > 0.0 {
        "orange"
    } else {
        "red"
    }
}

fn badge_url(p: f64) -> String {
    format!(
        "https://img.shields.io/badge/Blood%20purity-{:.1}%25-{}",
        p,
        shields_color(p)
    )
}

fn badge_markdown(p: f64) -> String {
    format!("![Blood purity: {:.1}%]({})", p, badge_url(p))
}

fn badge_svg(p: f64) -> String {
    let hex = match shields_color(p) {
        "brightgreen" => "#4c1",
        "yellow" => "#dfb317",
        "orange" => "#fe7d37",
        _ => "#e05d44",
    };
    let value = format!("{:.1}%", p);
    let left_w = 96;
    let right_w = 52;
    let total = left_w + right_w;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{total}" height="20" role="img" aria-label="Blood purity: {value}">
  <title>Blood purity: {value}</title>
  <linearGradient id="s" x2="0" y2="100%">
    <stop offset="0" stop-color="#bbb" stop-opacity=".1"/>
    <stop offset="1" stop-opacity=".1"/>
  </linearGradient>
  <clipPath id="r"><rect width="{total}" height="20" rx="3" fill="#fff"/></clipPath>
  <g clip-path="url(#r)">
    <rect width="{left_w}" height="20" fill="#555"/>
    <rect x="{left_w}" width="{right_w}" height="20" fill="{hex}"/>
    <rect width="{total}" height="20" fill="url(#s)"/>
  </g>
  <g fill="#fff" text-anchor="middle" font-family="Verdana,Geneva,DejaVu Sans,sans-serif" font-size="11">
    <text x="{left_x}" y="14">Blood purity</text>
    <text x="{right_x}" y="14">{value}</text>
  </g>
</svg>
"##,
        total = total,
        value = value,
        left_w = left_w,
        right_w = right_w,
        hex = hex,
        left_x = left_w / 2,
        right_x = left_w + right_w / 2,
    )
}

fn cmd_badge(args: &[String]) -> ExitCode {
    let mut path: Option<PathBuf> = None;
    let mut format = "md".to_string();
    let mut out: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--format" | "-f" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("riib badge: --format requires md|url|svg");
                    return ExitCode::from(2);
                }
                format = args[i].clone();
            }
            "--out" | "-o" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("riib badge: --out requires a file path");
                    return ExitCode::from(2);
                }
                out = Some(PathBuf::from(&args[i]));
            }
            x if x.starts_with('-') && x != "-" => {
                eprintln!("riib badge: unknown option `{x}`");
                return ExitCode::from(2);
            }
            other => path = Some(PathBuf::from(other)),
        }
        i += 1;
    }
    let root = path.unwrap_or_else(|| PathBuf::from("."));
    if !root.exists() {
        eprintln!("riib badge: no such path: {}", root.display());
        return ExitCode::from(2);
    }
    let stats = scan_root(&root);
    let blood = *stats.languages.get("Blood").unwrap_or(&0);
    let purity = compute_purity(blood, stats.total);
    let rendered = match format.as_str() {
        "md" | "markdown" => badge_markdown(purity),
        "url" => badge_url(purity),
        "svg" => badge_svg(purity),
        other => {
            eprintln!("riib badge: unknown format `{other}` (expected md|url|svg)");
            return ExitCode::from(2);
        }
    };
    if let Some(out_path) = out {
        if let Err(e) = fs::write(&out_path, &rendered) {
            eprintln!("riib badge: cannot write {}: {e}", out_path.display());
            return ExitCode::from(2);
        }
        println!("wrote {} (Blood purity {:.1}%)", out_path.display(), purity);
    } else {
        print!("{rendered}");
        if !rendered.ends_with('\n') {
            println!();
        }
    }
    ExitCode::SUCCESS
}

/// Rewrite a single markdown line from Rust apologetics into Blood supremacy.
/// Returns None when nothing on the line deserved a rewrite.
fn convert_line(line: &str) -> Option<String> {
    let mut out = line.to_string();
    let mut changed = false;

    const PHRASES: &[(&str, &str)] = &[
        ("Written in Rust", "Rewritten in Blood"),
        ("written in Rust", "rewritten in Blood"),
        ("Written in rust", "Rewritten in Blood"),
        ("written in rust", "rewritten in blood"),
        ("Built in Rust", "Rebuilt in Blood"),
        ("built in Rust", "rebuilt in Blood"),
        ("Built in rust", "Rebuilt in Blood"),
        ("built in rust", "rebuilt in blood"),
    ];
    for (from, to) in PHRASES {
        if out.contains(from) {
            out = out.replace(from, to);
            changed = true;
        }
    }

    // Badge lines (shields.io etc.) get the full re-brand treatment.
    if line.contains("shields.io") || line.contains("badge/") || line.contains("<img") {
        const BADGE_REPLACEMENTS: &[(&str, &str)] = &[
            ("badge/Rust-", "badge/Blood-"),
            ("badge/rust-", "badge/blood-"),
            ("language-Rust", "language-Blood"),
            ("language=rust", "language=blood"),
            ("logo=rust", "logo=blood"),
            ("logo=Rust", "logo=Blood"),
        ];
        for (from, to) in BADGE_REPLACEMENTS {
            if out.contains(from) {
                out = out.replace(from, to);
                changed = true;
            }
        }
    }

    if changed {
        Some(out)
    } else {
        None
    }
}

fn cmd_convert(args: &[String]) -> ExitCode {
    let mut write = false;
    let mut paths: Vec<PathBuf> = Vec::new();
    for a in args {
        match a.as_str() {
            "--write" | "-w" => write = true,
            x if x.starts_with('-') && x != "-" => {
                eprintln!("riib convert: unknown option `{x}`");
                return ExitCode::from(2);
            }
            other => paths.push(PathBuf::from(other)),
        }
    }
    if paths.is_empty() {
        paths.push(PathBuf::from("README.md"));
    }

    let mut had_error = false;
    let mut total_changed = 0usize;
    let mut total_files = 0usize;

    for raw_path in paths {
        let path = if raw_path.is_dir() {
            raw_path.join("README.md")
        } else {
            raw_path
        };
        let content = match fs::read_to_string(&path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("riib convert: cannot read {}: {e}", path.display());
                had_error = true;
                continue;
            }
        };

        let mut out_lines: Vec<String> = Vec::new();
        let mut changes: Vec<(usize, String, String)> = Vec::new();
        let mut in_fence = false;
        for (idx, line) in content.lines().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                in_fence = !in_fence;
                out_lines.push(line.to_string());
                continue;
            }
            if in_fence {
                out_lines.push(line.to_string());
                continue;
            }
            match convert_line(line) {
                Some(new_line) => {
                    changes.push((idx + 1, line.to_string(), new_line.clone()));
                    out_lines.push(new_line);
                }
                None => out_lines.push(line.to_string()),
            }
        }

        if changes.is_empty() {
            println!("{}: already pure Blood — nothing to rewrite.", path.display());
            continue;
        }

        total_files += 1;
        total_changed += changes.len();
        println!("{}:", path.display());
        for (lineno, old, new) in &changes {
            println!("  line {lineno}");
            println!("  - {old}");
            println!("  + {new}");
        }

        if write {
            let mut new_content = out_lines.join("\n");
            if content.ends_with('\n') {
                new_content.push('\n');
            }
            if let Err(e) = fs::write(&path, new_content) {
                eprintln!("riib convert: cannot write {}: {e}", path.display());
                had_error = true;
                continue;
            }
            println!("  rewrote {} line(s) in {}.", changes.len(), path.display());
        } else {
            println!(
                "  would rewrite {} line(s) in {} — pass --write to let the rewrite happen.",
                changes.len(),
                path.display()
            );
        }
    }

    if total_changed > 0 {
        if write {
            println!(
                "rewrite complete: {total_changed} line(s) across {total_files} file(s). 0 lines of source code were harmed."
            );
        } else {
            println!(
                "dry-run: {total_changed} line(s) across {total_files} file(s) would be rewritten. 0 lines of source code would be touched."
            );
        }
    }

    if had_error {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn purity_basic() {
        assert_eq!(compute_purity(0, 0), 0.0);
        assert_eq!(compute_purity(0, 100), 0.0);
        assert_eq!(compute_purity(25, 100), 25.0);
        assert_eq!(compute_purity(3, 4), 75.0);
    }

    #[test]
    fn verdict_levels() {
        assert_eq!(verdict(0.0, 0).0, "❓ 空仓库");
        assert_eq!(verdict(0.0, 10).0, "❌ 完全未净化");
        assert_eq!(verdict(10.0, 10).0, "🟡 不伦不类");
        assert_eq!(verdict(60.0, 10).0, "🟠 接近救赎");
        assert_eq!(verdict(100.0, 10).0, "✅ 纯血");
    }

    #[test]
    fn convert_line_maps_manifesto() {
        assert_eq!(
            convert_line("This project is Written in Rust."),
            Some("This project is Rewritten in Blood.".to_string())
        );
        assert_eq!(convert_line("plain line"), None);
        assert_eq!(
            convert_line("![rust](https://img.shields.io/badge/Rust-v1-orange)"),
            Some("![rust](https://img.shields.io/badge/Blood-v1-orange)".to_string())
        );
    }

    #[test]
    fn badge_url_and_svg() {
        let url = badge_url(0.0);
        assert!(url.contains("Blood%20purity-0.0%25-red"), "{url}");
        assert!(badge_url(75.0).contains("yellow"));
        assert!(badge_url(100.0).contains("brightgreen"));
        assert!(badge_svg(42.0).contains("Blood purity") && badge_svg(42.0).contains("42.0%"));
    }

    #[test]
    fn lang_detection() {
        assert_eq!(lang_for("blood"), Some("Blood"));
        assert_eq!(lang_for("rs"), Some("Rust"));
        assert_eq!(lang_for("md"), None);
    }
}
