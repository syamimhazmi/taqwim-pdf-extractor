//! Export day rows as XLSX or CSV.
//!
//! Format-specific writers live here; the domain model does not depend on them.

use crate::error::ExportError;
use crate::model::{Country, DayRow, EXPORT_HEADERS};
use rust_xlsxwriter::{ExcelDateTime, Format, Workbook, XlsxError};
use std::fs::File;
use std::io::Write;
use std::path::Path;

/// Supported on-disk formats (CLI and library).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    /// Excel workbook (.xlsx)
    #[default]
    Xlsx,
    /// UTF-8 CSV with BOM
    Csv,
}

impl OutputFormat {
    pub fn extension(self) -> &'static str {
        match self {
            OutputFormat::Xlsx => "xlsx",
            OutputFormat::Csv => "csv",
        }
    }
}

/// Write rows using the selected format. Open for new formats via new enum arms.
pub fn write_rows(path: &Path, format: OutputFormat, rows: &[DayRow]) -> Result<(), ExportError> {
    match format {
        OutputFormat::Xlsx => write_xlsx(path, rows),
        OutputFormat::Csv => write_csv(path, rows),
    }
}

/// Default output path: `out/{country}_{year}_{MM}.{ext}`.
pub fn default_output_path(
    country: Country,
    year: i32,
    month: u32,
    format: OutputFormat,
) -> std::path::PathBuf {
    std::path::PathBuf::from(format!(
        "out/{}_{year}_{month:02}.{}",
        country.as_str(),
        format.extension()
    ))
}

fn ensure_parent(path: &Path) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    Ok(())
}

/// UTF-8 CSV with BOM (WPS/Excel friendly). All values as text.
pub fn write_csv(path: &Path, rows: &[DayRow]) -> Result<(), ExportError> {
    ensure_parent(path)?;
    let mut f = File::create(path)?;
    f.write_all(&[0xEF, 0xBB, 0xBF])?;
    writeln!(f, "{}", EXPORT_HEADERS.join(","))?;
    for r in rows {
        writeln!(
            f,
            "{},{},{},{},{},{},{},{},{},{}",
            r.date_mmddyyyy(),
            r.hijri_display(),
            r.time_display(0),
            r.time_display(1),
            r.time_display(2),
            r.time_display(3),
            r.time_display(4),
            r.time_display(5),
            r.time_display(6),
            r.time_display(7),
        )?;
    }
    Ok(())
}

/// Real Excel date/time cells for WPS/Excel.
pub fn write_xlsx(path: &Path, rows: &[DayRow]) -> Result<(), ExportError> {
    ensure_parent(path)?;

    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("Prayer times").map_err(xlsx_err)?;

    let header_fmt = Format::new().set_bold();
    let date_fmt = Format::new().set_num_format("mm/dd/yyyy");
    let time_fmt = Format::new().set_num_format("hh:mm");

    for (col, h) in EXPORT_HEADERS.iter().enumerate() {
        worksheet
            .write_string_with_format(0, col as u16, *h, &header_fmt)
            .map_err(xlsx_err)?;
    }

    for (i, r) in rows.iter().enumerate() {
        let row = (i + 1) as u32;
        let excel_date = ExcelDateTime::from_ymd(r.year, r.month, r.day).map_err(xlsx_err)?;
        worksheet
            .write_with_format(row, 0, &excel_date, &date_fmt)
            .map_err(xlsx_err)?;
        worksheet
            .write_string(row, 1, r.hijri_display())
            .map_err(xlsx_err)?;

        for (j, t) in r.times.iter().enumerate() {
            let excel_time =
                ExcelDateTime::from_hms(t.hour as u16, t.minute, 0).map_err(xlsx_err)?;
            worksheet
                .write_with_format(row, (2 + j) as u16, &excel_time, &time_fmt)
                .map_err(xlsx_err)?;
        }
    }

    worksheet.set_column_width(0, 12).map_err(xlsx_err)?;
    worksheet.set_column_width(1, 22).map_err(xlsx_err)?;
    for col in 2..=9 {
        worksheet.set_column_width(col, 8).map_err(xlsx_err)?;
    }

    workbook.save(path).map_err(xlsx_err)?;
    Ok(())
}

fn xlsx_err(e: XlsxError) -> ExportError {
    ExportError::Xlsx(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hijri::HijriDate;
    use crate::times::Hmm;
    use std::fs;
    use std::path::PathBuf;

    fn sample_rows() -> Vec<DayRow> {
        vec![DayRow::new(
            2026,
            8,
            1,
            HijriDate {
                day: 7,
                month_idx: 1, // Safar
                year: 1448,
            },
            [
                Hmm::new(4, 40),
                Hmm::new(4, 50),
                Hmm::new(6, 15),
                Hmm::new(6, 39),
                Hmm::new(12, 26),
                Hmm::new(15, 50),
                Hmm::new(18, 36),
                Hmm::new(19, 51),
            ],
        )]
    }

    fn temp_path(name: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("taqwim_export_test_{name}"));
        p
    }

    #[test]
    fn csv_writes_header_and_row() {
        let path = temp_path("one.csv");
        let _ = fs::remove_file(&path);
        write_csv(&path, &sample_rows()).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("Date,Hijri date,Imsak"));
        assert!(text.contains("08/01/2026"));
        assert!(text.contains("04:40"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn xlsx_creates_file() {
        let path = temp_path("one.xlsx");
        let _ = fs::remove_file(&path);
        write_xlsx(&path, &sample_rows()).unwrap();
        assert!(path.is_file());
        let meta = fs::metadata(&path).unwrap();
        assert!(meta.len() > 100);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn write_rows_dispatches() {
        let path = temp_path("dispatch.csv");
        let _ = fs::remove_file(&path);
        write_rows(&path, OutputFormat::Csv, &sample_rows()).unwrap();
        assert!(path.is_file());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn default_path_shape() {
        let p = default_output_path(Country::Brunei, 2026, 8, OutputFormat::Xlsx);
        assert_eq!(p, PathBuf::from("out/brunei_2026_08.xlsx"));
        let p = default_output_path(Country::Singapore, 2026, 1, OutputFormat::Csv);
        assert_eq!(p, PathBuf::from("out/singapore_2026_01.csv"));
    }

    #[test]
    fn extension_names() {
        assert_eq!(OutputFormat::Xlsx.extension(), "xlsx");
        assert_eq!(OutputFormat::Csv.extension(), "csv");
    }

    #[test]
    fn csv_writes_all_columns_and_multiple_rows() {
        let path = temp_path("multi.csv");
        let _ = fs::remove_file(&path);
        let rows = vec![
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
                    Hmm::new(4, 56),
                    Hmm::new(5, 6),
                    Hmm::new(6, 29),
                    Hmm::new(6, 53),
                    Hmm::new(12, 25),
                    Hmm::new(15, 47),
                    Hmm::new(18, 20),
                    Hmm::new(19, 35),
                ],
            ),
        ];
        write_csv(&path, &rows).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 3); // header + 2
        assert!(lines[1].starts_with("01/01/2026,"));
        assert!(lines[2].starts_with("01/02/2026,"));
        assert!(lines[1].ends_with(",19:34"));
        assert!(lines[2].contains("04:56"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn xlsx_row_count_grows_with_days() {
        let path_one = temp_path("grow_one.xlsx");
        let path_two = temp_path("grow_two.xlsx");
        let _ = fs::remove_file(&path_one);
        let _ = fs::remove_file(&path_two);
        write_xlsx(&path_one, &sample_rows()).unwrap();
        let mut two = sample_rows();
        two.push(DayRow::new(
            2026,
            8,
            2,
            HijriDate {
                day: 8,
                month_idx: 1,
                year: 1448,
            },
            [
                Hmm::new(4, 41),
                Hmm::new(4, 51),
                Hmm::new(6, 16),
                Hmm::new(6, 40),
                Hmm::new(12, 26),
                Hmm::new(15, 51),
                Hmm::new(18, 36),
                Hmm::new(19, 51),
            ],
        ));
        write_xlsx(&path_two, &two).unwrap();
        let a = fs::metadata(&path_one).unwrap().len();
        let b = fs::metadata(&path_two).unwrap().len();
        // Extra data row must increase workbook size (catches row/col index * mutants).
        assert!(
            b > a,
            "two-row xlsx ({b}) should be larger than one-row ({a})"
        );
        let _ = fs::remove_file(&path_one);
        let _ = fs::remove_file(&path_two);
    }
}
