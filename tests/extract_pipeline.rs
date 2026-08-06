//! Integration tests for the extract use-case (library API).

use taqwim_pdf_extractor::extract_month;
use taqwim_pdf_extractor::parse::split_month_sections;
use taqwim_pdf_extractor::{Country, Hmm};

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

fn singapore_pdf_path() -> Option<std::path::PathBuf> {
    if let Ok(p) = std::env::var("SINGAPORE_PDF") {
        let path = std::path::PathBuf::from(p);
        if path.is_file() {
            return Some(path);
        }
    }
    let default = std::path::PathBuf::from(
        "/Users/syamimhazmi/Documents/TheNoor/Prayer time/Singapore/Prayer Timetable 2026.pdf",
    );
    default.is_file().then_some(default)
}

fn load_text() -> Option<String> {
    let pdf = pdf_path()?;
    let bytes = std::fs::read(pdf).ok()?;
    pdf_extract::extract_text_from_mem(&bytes).ok()
}

fn load_singapore_text() -> Option<String> {
    let pdf = singapore_pdf_path()?;
    let bytes = std::fs::read(pdf).ok()?;
    pdf_extract::extract_text_from_mem(&bytes).ok()
}

#[test]
fn reject_invalid_month() {
    let err = extract_month("anything", 0, Country::Brunei).unwrap_err();
    assert!(err.to_string().contains("month"));
    let err = extract_month("anything", 13, Country::Singapore).unwrap_err();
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

    let rows = extract_month(&text, 1, Country::Brunei).unwrap();
    assert_eq!(rows.len(), 31);
    assert_eq!(rows[0].hijri_display(), "11 Rejab 1447");
    assert_eq!(rows[0].times[0], Hmm::new(4, 55));
    assert_eq!(rows[0].times[7], Hmm::new(19, 34));
    assert_eq!(rows[0].date_mmddyyyy(), "01/01/2026");
}

#[test]
fn july_anchors_from_real_pdf() {
    let Some(text) = load_text() else {
        eprintln!("skip: no PDF");
        return;
    };
    let rows = extract_month(&text, 7, Country::Brunei).unwrap();
    assert_eq!(rows.len(), 31);
    assert_eq!(rows[0].hijri_display(), "15 Muharram 1448");
    let expected = [
        Hmm::new(4, 37),
        Hmm::new(4, 47),
        Hmm::new(6, 12),
        Hmm::new(6, 36),
        Hmm::new(12, 25),
        Hmm::new(15, 51),
        Hmm::new(18, 36),
        Hmm::new(19, 52),
    ];
    assert_eq!(rows[0].times, expected);
}

#[test]
fn february_ramadhan_anchor() {
    let Some(text) = load_text() else {
        eprintln!("skip: no PDF");
        return;
    };
    let rows = extract_month(&text, 2, Country::Brunei).unwrap();
    assert_eq!(rows.len(), 28);
    assert_eq!(rows[18].hijri_display(), "1 Ramadhan 1447"); // day 19
}

#[test]
fn singapore_january_from_real_pdf() {
    let Some(text) = load_singapore_text() else {
        eprintln!("skip: no Singapore PDF");
        return;
    };
    let rows = extract_month(&text, 1, Country::Singapore).unwrap();
    assert_eq!(rows.len(), 31);
    // Same Hijri as Brunei for 2026-01-01
    assert_eq!(rows[0].hijri_display(), "11 Rejab 1447");
    assert_eq!(rows[0].times[0], Hmm::new(5, 34)); // Imsak = Subuh − 10
    assert_eq!(rows[0].times[1], Hmm::new(5, 44));
    assert_eq!(rows[0].times[3], Hmm::new(7, 26)); // Dhuha = Syuruk + 18
    assert_eq!(rows[0].times[4], Hmm::new(13, 10));
}

#[test]
fn singapore_hijri_matches_brunei_for_shared_days() {
    let Some(bn) = load_text() else {
        eprintln!("skip: no Brunei PDF");
        return;
    };
    let Some(sg) = load_singapore_text() else {
        eprintln!("skip: no Singapore PDF");
        return;
    };
    let bn_rows = extract_month(&bn, 1, Country::Brunei).unwrap();
    let sg_rows = extract_month(&sg, 1, Country::Singapore).unwrap();
    for d in 0..31 {
        assert_eq!(
            bn_rows[d].hijri,
            sg_rows[d].hijri,
            "hijri mismatch on day {}",
            d + 1
        );
    }
}
