//! Integration: export writers create readable CSV and non-empty XLSX.

use std::fs;
use std::path::PathBuf;
use taqwim_pdf_extractor::{write_rows, DayRow, HijriDate, Hmm, OutputFormat, EXPORT_HEADERS};

fn sample() -> Vec<DayRow> {
    vec![
        DayRow::new(
            2026,
            1,
            1,
            HijriDate {
                day: 11,
                month_idx: 6,
                year: 1447,
            },
            [
                Hmm::new(4, 55),
                Hmm::new(5, 5),
                Hmm::new(6, 28),
                Hmm::new(6, 52),
                Hmm::new(12, 25),
                Hmm::new(15, 46),
                Hmm::new(18, 19),
                Hmm::new(19, 34),
            ],
        ),
        DayRow::new(
            2026,
            1,
            2,
            HijriDate {
                day: 12,
                month_idx: 6,
                year: 1447,
            },
            [
                Hmm::new(4, 55),
                Hmm::new(5, 5),
                Hmm::new(6, 29),
                Hmm::new(6, 53),
                Hmm::new(12, 25),
                Hmm::new(15, 47),
                Hmm::new(18, 19),
                Hmm::new(19, 34),
            ],
        ),
    ]
}

fn tmp(name: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("taqwim_it_{name}_{}", std::process::id()));
    p
}

#[test]
fn csv_has_bom_header_and_two_days() {
    let path = tmp("export.csv");
    let _ = fs::remove_file(&path);
    write_rows(&path, OutputFormat::Csv, &sample()).unwrap();

    let bytes = fs::read(&path).unwrap();
    assert_eq!(&bytes[0..3], &[0xEF, 0xBB, 0xBF], "UTF-8 BOM");
    let text = String::from_utf8_lossy(&bytes[3..]);
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines[0], EXPORT_HEADERS.join(","));
    assert_eq!(lines.len(), 3); // header + 2 rows
    assert!(lines[1].starts_with("01/01/2026,11 Rejab 1447,04:55"));
    let _ = fs::remove_file(&path);
}

#[test]
fn xlsx_is_nonempty_zip() {
    let path = tmp("export.xlsx");
    let _ = fs::remove_file(&path);
    write_rows(&path, OutputFormat::Xlsx, &sample()).unwrap();
    let bytes = fs::read(&path).unwrap();
    // XLSX is a ZIP: PK magic
    assert_eq!(&bytes[0..2], b"PK");
    assert!(bytes.len() > 500);
    let _ = fs::remove_file(&path);
}
