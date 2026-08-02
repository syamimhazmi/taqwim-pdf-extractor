//! Export rows as XLSX (default) or CSV.

use rust_xlsxwriter::{ExcelDateTime, Format, Workbook, XlsxError};
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct DayRow {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    /// Display helper / validation: `MM/DD/YYYY`
    pub date_mmddyyyy: String,
    pub hijri: String,
    /// 24h `HH:mm` strings for validation, CSV, and logging
    pub times_24h: [String; 8],
}

fn parse_hhmm(s: &str) -> Result<(u16, u8, u8), String> {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 2 {
        return Err(format!("bad time {s}"));
    }
    let h: u16 = parts[0].parse().map_err(|_| format!("bad hour in {s}"))?;
    let m: u8 = parts[1].parse().map_err(|_| format!("bad minute in {s}"))?;
    Ok((h, m, 0))
}

fn ensure_parent(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    Ok(())
}

/// UTF-8 CSV with BOM (WPS/Excel friendly). All values as text.
pub fn write_csv(path: &Path, rows: &[DayRow]) -> io::Result<()> {
    ensure_parent(path)?;
    let mut f = File::create(path)?;
    f.write_all(&[0xEF, 0xBB, 0xBF])?;
    writeln!(
        f,
        "Date,Hijri date,Imsak,Subuh,Syuruk,Dhuha,Zohor,Asar,Maghrib,Isyak"
    )?;
    for r in rows {
        writeln!(
            f,
            "{},{},{},{},{},{},{},{},{},{}",
            r.date_mmddyyyy,
            r.hijri,
            r.times_24h[0],
            r.times_24h[1],
            r.times_24h[2],
            r.times_24h[3],
            r.times_24h[4],
            r.times_24h[5],
            r.times_24h[6],
            r.times_24h[7],
        )?;
    }
    Ok(())
}

/// Real Excel date/time cells for WPS/Excel.
pub fn write_xlsx(path: &Path, rows: &[DayRow]) -> Result<(), XlsxError> {
    ensure_parent(path)
        .map_err(|e| XlsxError::IoError(std::io::Error::new(e.kind(), e.to_string())))?;

    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("Prayer times")?;

    let header_fmt = Format::new().set_bold();
    let date_fmt = Format::new().set_num_format("mm/dd/yyyy");
    let time_fmt = Format::new().set_num_format("hh:mm");

    let headers = [
        "Date",
        "Hijri date",
        "Imsak",
        "Subuh",
        "Syuruk",
        "Dhuha",
        "Zohor",
        "Asar",
        "Maghrib",
        "Isyak",
    ];
    for (col, h) in headers.iter().enumerate() {
        worksheet.write_string_with_format(0, col as u16, *h, &header_fmt)?;
    }

    for (i, r) in rows.iter().enumerate() {
        let row = (i + 1) as u32;
        let excel_date = ExcelDateTime::from_ymd(r.year, r.month, r.day)?;
        worksheet.write_with_format(row, 0, &excel_date, &date_fmt)?;
        worksheet.write_string(row, 1, &r.hijri)?;

        for (j, t) in r.times_24h.iter().enumerate() {
            let (h, m, s) = parse_hhmm(t).map_err(|e| {
                XlsxError::IoError(std::io::Error::new(std::io::ErrorKind::InvalidData, e))
            })?;
            let excel_time = ExcelDateTime::from_hms(h, m, s)?;
            worksheet.write_with_format(row, (2 + j) as u16, &excel_time, &time_fmt)?;
        }
    }

    worksheet.set_column_width(0, 12)?;
    worksheet.set_column_width(1, 22)?;
    for col in 2..=9 {
        worksheet.set_column_width(col, 8)?;
    }

    workbook.save(path)?;
    Ok(())
}
