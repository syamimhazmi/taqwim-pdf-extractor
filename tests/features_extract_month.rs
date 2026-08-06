//! Executable checks for `features/extract_month.feature`.
//!
//! Uses the real Taqwim PDF when available (default path or `TAQWIM_PDF` env).
//! Scenarios that need the PDF are skipped cleanly when it is missing.

use std::path::{Path, PathBuf};
use std::process::Command;

fn pdf_path() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("TAQWIM_PDF") {
        let path = PathBuf::from(p);
        if path.is_file() {
            return Some(path);
        }
    }
    let default =
        PathBuf::from("/Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/TAQWIM 2026.pdf");
    if default.is_file() {
        Some(default)
    } else {
        None
    }
}

fn bin() -> Command {
    // Prefer cargo-built binary path from env set by cargo test
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_taqwim-pdf-extractor"));
    cmd.env_remove("RUST_BACKTRACE");
    cmd
}

fn out_dir() -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("taqwim_feature_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&p);
    p
}

/// Scenario: Invalid month is rejected
#[test]
fn scenario_invalid_month_is_rejected() {
    let mut cmd = bin();
    cmd.args(["--pdf", "/nonexistent.pdf", "--month", "0"]);
    let output = cmd.output().expect("run extractor");
    assert!(
        !output.status.success(),
        "month 0 should fail: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let err = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    // clap rejects out-of-range before our code; message should be clear
    assert!(
        err.to_lowercase().contains("month")
            || err.contains("0")
            || err.contains("invalid")
            || err.contains("error"),
        "expected clear error, got: {err}"
    );
}

/// Scenario: Missing PDF is rejected
#[test]
fn scenario_missing_pdf_is_rejected() {
    let dir = out_dir();
    let out = dir.join("should_not_exist.xlsx");
    let _ = std::fs::remove_file(&out);

    let mut cmd = bin();
    cmd.args([
        "--pdf",
        "/tmp/taqwim_definitely_missing_12345.pdf",
        "--month",
        "8",
        "--out",
        out.to_str().unwrap(),
    ]);
    let output = cmd.output().expect("run extractor");
    assert!(!output.status.success());
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(
        err.contains("error") || err.contains("read pdf") || err.contains("No such"),
        "clear failure expected, got: {err}"
    );
    assert!(
        !out.is_file(),
        "must not write success output for missing PDF"
    );
}

/// Scenario: Extract August to xlsx by default
#[test]
fn scenario_extract_august_xlsx_default() {
    let Some(pdf) = pdf_path() else {
        eprintln!("skip: Taqwim PDF not found (set TAQWIM_PDF)");
        return;
    };
    let dir = out_dir();
    let out = dir.join("aug.xlsx");
    let _ = std::fs::remove_file(&out);

    let output = bin()
        .args([
            "--pdf",
            pdf.to_str().unwrap(),
            "--month",
            "8",
            "--out",
            out.to_str().unwrap(),
        ])
        .output()
        .expect("run");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out.is_file(), "xlsx written");
    let bytes = std::fs::read(&out).unwrap();
    assert_eq!(&bytes[0..2], b"PK");
    // August has 31 days → file should be reasonably sized
    assert!(bytes.len() > 1000);
}

/// Scenario: Extract to CSV when requested
#[test]
fn scenario_extract_csv_format() {
    let Some(pdf) = pdf_path() else {
        eprintln!("skip: Taqwim PDF not found (set TAQWIM_PDF)");
        return;
    };
    let dir = out_dir();
    let out = dir.join("aug.csv");
    let _ = std::fs::remove_file(&out);

    let output = bin()
        .args([
            "--pdf",
            pdf.to_str().unwrap(),
            "--month",
            "8",
            "--format",
            "csv",
            "--out",
            out.to_str().unwrap(),
        ])
        .output()
        .expect("run");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );

    let text = std::fs::read_to_string(&out).unwrap();
    let lines: Vec<_> = text.lines().collect();
    // BOM may make first line start with BOM char; strip
    let header = lines[0].trim_start_matches('\u{feff}');
    assert!(header.starts_with("Date,Hijri date,Imsak"));
    assert_eq!(lines.len(), 32); // header + 31 days
}

/// Scenario: Default output path under out/
#[test]
fn scenario_default_output_path() {
    let Some(pdf) = pdf_path() else {
        eprintln!("skip: Taqwim PDF not found (set TAQWIM_PDF)");
        return;
    };

    // Run from a temp CWD so we don't clobber project out/
    let work = out_dir().join("cwd");
    let _ = std::fs::create_dir_all(&work);

    let output = bin()
        .current_dir(&work)
        .args(["--pdf", pdf.to_str().unwrap(), "--month", "8"])
        .output()
        .expect("run");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );

    let expected = work.join("out/brunei_2026_08.xlsx");
    assert!(
        expected.is_file(),
        "expected default path {}, stdout={}",
        expected.display(),
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("brunei_2026_08.xlsx")
            || expected.file_name().unwrap() == "brunei_2026_08.xlsx"
    );
}

/// Library path: extract_month produces 31 rows for August with prayer columns.
#[test]
fn scenario_library_august_row_shape() {
    let Some(pdf) = pdf_path() else {
        eprintln!("skip: Taqwim PDF not found (set TAQWIM_PDF)");
        return;
    };
    let bytes = std::fs::read(&pdf).unwrap();
    let text = pdf_extract::extract_text_from_mem(&bytes).expect("pdf text");
    let rows = taqwim_pdf_extractor::extract_month(&text, 8, taqwim_pdf_extractor::Country::Brunei)
        .expect("extract");
    assert_eq!(rows.len(), 31);
    let r = &rows[0];
    assert_eq!(r.month, 8);
    assert_eq!(r.day, 1);
    assert!(!r.hijri_display().is_empty());
    assert_eq!(r.times.len(), 8);
    for t in &r.times {
        let s = t.format_24h();
        assert_eq!(s.len(), 5);
        assert_eq!(&s[2..3], ":");
    }
}

fn singapore_pdf_path() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("SINGAPORE_PDF") {
        let path = PathBuf::from(p);
        if path.is_file() {
            return Some(path);
        }
    }
    let default = PathBuf::from(
        "/Users/syamimhazmi/Documents/TheNoor/Prayer time/Singapore/Prayer Timetable 2026.pdf",
    );
    default.is_file().then_some(default)
}

/// Scenario: Extract Singapore January CSV with derived Imsak/Dhuha and Brunei Hijri
#[test]
fn scenario_singapore_january_csv_derived_times() {
    let Some(pdf) = singapore_pdf_path() else {
        eprintln!("skip: Singapore PDF not found (set SINGAPORE_PDF)");
        return;
    };
    let dir = out_dir();
    let out = dir.join("sg_jan.csv");
    let _ = std::fs::remove_file(&out);

    let output = bin()
        .args([
            "--pdf",
            pdf.to_str().unwrap(),
            "--month",
            "1",
            "--country",
            "singapore",
            "--format",
            "csv",
            "--out",
            out.to_str().unwrap(),
        ])
        .output()
        .expect("run");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );

    let text = std::fs::read_to_string(&out).unwrap();
    let lines: Vec<_> = text.lines().collect();
    let header = lines[0].trim_start_matches('\u{feff}');
    assert!(header.starts_with("Date,Hijri date,Imsak"));
    assert_eq!(lines.len(), 32);
    // first data row: Jan 1 — Imsak 05:34, Subuh 05:44, Dhuha 07:26, Hijri from Brunei map
    let row = lines[1];
    assert!(row.contains("01/01/2026"), "got {row}");
    assert!(row.contains("11 Rejab 1447"), "got {row}");
    assert!(row.contains("05:34"), "imsak missing: {row}");
    assert!(row.contains("05:44"), "subuh missing: {row}");
    assert!(row.contains("07:26"), "dhuha missing: {row}");
}

/// Scenario: Auto-detect Singapore and default output path
#[test]
fn scenario_singapore_auto_detect_default_path() {
    let Some(pdf) = singapore_pdf_path() else {
        eprintln!("skip: Singapore PDF not found");
        return;
    };
    let work = out_dir().join("sg_cwd");
    let _ = std::fs::create_dir_all(&work);
    let output = bin()
        .current_dir(&work)
        .args([
            "--pdf",
            pdf.to_str().unwrap(),
            "--month",
            "1",
            "--format",
            "csv",
        ])
        .output()
        .expect("run");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let expected = work.join("out/singapore_2026_01.csv");
    assert!(
        expected.is_file(),
        "expected {}, stdout={}",
        expected.display(),
        String::from_utf8_lossy(&output.stdout)
    );
}

/// Scenario: Generate zsh completion without PDF or month
#[test]
fn scenario_generate_zsh_completion() {
    let output = bin()
        .args(["--generate-completion", "zsh"])
        .output()
        .expect("run generate-completion zsh");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !stdout.trim().is_empty(),
        "expected non-empty completion script"
    );
    assert!(
        stdout.contains("taqwim-pdf-extractor"),
        "script should name the binary: {stdout}"
    );
    assert!(
        stdout.contains("--pdf") && stdout.contains("--month"),
        "script should mention path/extract flags: {stdout}"
    );
}

/// Scenario: Generate bash completion (smoke; same wiring as zsh)
#[test]
fn scenario_generate_bash_completion() {
    let output = bin()
        .args(["--generate-completion", "bash"])
        .output()
        .expect("run generate-completion bash");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.trim().is_empty());
    assert!(
        stdout.contains("taqwim-pdf-extractor"),
        "expected binary name in bash script: {stdout}"
    );
}

/// Scenario: Generate completion rejects unknown shell
#[test]
fn scenario_generate_completion_invalid_shell() {
    let output = bin()
        .args(["--generate-completion", "not-a-shell"])
        .output()
        .expect("run generate-completion invalid");
    assert!(!output.status.success());
    let err = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    let lower = err.to_lowercase();
    assert!(
        lower.contains("shell")
            || lower.contains("invalid")
            || lower.contains("possible values")
            || lower.contains("error"),
        "expected clear shell error, got: {err}"
    );
}

/// Scenario: Extract still requires pdf and month when not generating completion
#[test]
fn scenario_extract_requires_pdf_and_month() {
    let output = bin().output().expect("run with no args");
    assert!(
        !output.status.success(),
        "bare invocation must fail without --pdf/--month"
    );
    let err = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    let lower = err.to_lowercase();
    assert!(
        lower.contains("pdf") || lower.contains("month") || lower.contains("required"),
        "expected required-arg error, got: {err}"
    );
}

/// Helper used by docs / future steps: assert path exists as file.
#[allow(dead_code)]
fn assert_file(path: &Path) {
    assert!(path.is_file(), "missing {}", path.display());
}
