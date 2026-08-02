//! Integration tests for the extract use-case (library API).

use taqwim_pdf_extractor::extract_month;
use taqwim_pdf_extractor::parse::split_month_sections;

fn pdf_path() -> Option<std::path::PathBuf> {
    if let Ok(p) = std::env::var("TAQWIM_PDF") {
        let path = std::path::PathBuf::from(p);
        if path.is_file() {
            return Some(path);
        }
    }
    let default = std::path::PathBuf::from(
        "/Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/TAQWIM 2026.pdf",
    );
    default.is_file().then_some(default)
}

fn load_text() -> Option<String> {
    let pdf = pdf_path()?;
    let bytes = std::fs::read(pdf).ok()?;
    pdf_extract::extract_text_from_mem(&bytes).ok()
}

#[test]
fn reject_invalid_month() {
    let err = extract_month("anything", 0).unwrap_err();
    assert!(err.to_string().contains("month"));
    let err = extract_month("anything", 13).unwrap_err();
    assert!(err.to_string().contains("month"));
}

#[test]
fn january_anchors_from_real_pdf() {
    let Some(text) = load_text() else {
        eprintln!("skip: no PDF");
        return;
    };
    let sections = split_month_sections(&text).unwrap();
    assert_eq!(sections.len(), 12);

    let rows = extract_month(&text, 1).unwrap();
    assert_eq!(rows.len(), 31);
    assert_eq!(rows[0].hijri, "11 Rejab 1447");
    assert_eq!(rows[0].times_24h[0], "04:55");
    assert_eq!(rows[0].times_24h[7], "19:34");
    assert_eq!(rows[0].date_mmddyyyy, "01/01/2026");
}

#[test]
fn july_anchors_from_real_pdf() {
    let Some(text) = load_text() else {
        eprintln!("skip: no PDF");
        return;
    };
    let rows = extract_month(&text, 7).unwrap();
    assert_eq!(rows.len(), 31);
    assert_eq!(rows[0].hijri, "15 Muharram 1448");
    let expected: [String; 8] = [
        "04:37".into(),
        "04:47".into(),
        "06:12".into(),
        "06:36".into(),
        "12:25".into(),
        "15:51".into(),
        "18:36".into(),
        "19:52".into(),
    ];
    assert_eq!(rows[0].times_24h, expected);
}

#[test]
fn february_ramadhan_anchor() {
    let Some(text) = load_text() else {
        eprintln!("skip: no PDF");
        return;
    };
    let rows = extract_month(&text, 2).unwrap();
    assert_eq!(rows.len(), 28);
    assert_eq!(rows[18].hijri, "1 Ramadhan 1447"); // day 19
}
