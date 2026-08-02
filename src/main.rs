mod digits;
mod export;
mod hijri;
mod order;
mod parse;
mod times;

use clap::{Parser, ValueEnum};
use export::{write_csv, write_xlsx, DayRow};
use hijri::walk_hijri;
use order::{days_in_month_2026, recover_day_times};
use parse::{
    date_extract_order, is_identity_date_order, parse_date_rows, parse_month_times,
    split_month_sections,
};
use std::path::PathBuf;
use std::process::ExitCode;
use times::to_24h_strings;

#[derive(Debug, Clone, Copy, ValueEnum, Default)]
enum OutputFormat {
    /// Excel workbook (.xlsx) — default
    #[default]
    Xlsx,
    /// UTF-8 CSV with BOM
    Csv,
}

impl OutputFormat {
    fn extension(self) -> &'static str {
        match self {
            OutputFormat::Xlsx => "xlsx",
            OutputFormat::Csv => "csv",
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "taqwim-extractor",
    about = "Extract one month of Brunei Taqwim 2026 prayer times (xlsx or csv)"
)]
struct Args {
    /// Path to TAQWIM 2026.pdf
    #[arg(long)]
    pdf: PathBuf,

    /// Gregorian month 1–12 (required). Example: --month 8 for August.
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=12))]
    month: u32,

    /// Output file format [default: xlsx]
    #[arg(long, value_enum, default_value_t = OutputFormat::Xlsx)]
    format: OutputFormat,

    /// Output path (default: out/taqwim_2026_MM.<format>)
    #[arg(long)]
    out: Option<PathBuf>,
}

fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let month = args.month;
    let format = args.format;
    let out = args.out.unwrap_or_else(|| {
        PathBuf::from(format!("out/taqwim_2026_{month:02}.{}", format.extension()))
    });

    let bytes =
        std::fs::read(&args.pdf).map_err(|e| format!("read pdf {}: {e}", args.pdf.display()))?;
    let full_text =
        pdf_extract::extract_text_from_mem(&bytes).map_err(|e| format!("pdf extract: {e}"))?;

    let sections = split_month_sections(&full_text)?;
    if sections.len() != 12 {
        return Err(format!("expected 12 month sections, got {}", sections.len()).into());
    }

    // Date maps for months 1..=month (hijri walk)
    let mut hijri_days_by_month: Vec<Vec<u32>> = Vec::new();
    for m in 1..=month {
        let n = days_in_month_2026(m) as u32;
        let map = parse_date_rows(&sections[(m - 1) as usize], 2026, m, n)?;
        let days: Vec<u32> = (1..=n).map(|d| map.get(&d).unwrap().0).collect();
        hijri_days_by_month.push(days);
    }
    let hijri_walk = walk_hijri(&hijri_days_by_month, month)?;
    let hijri_for_month = &hijri_walk[(month - 1) as usize];

    // Recover times for months 1..=requested, chaining continuity (order fix).
    let n = days_in_month_2026(month);
    let mut prev_last: Option<[times::Hmm; 8]> = None;
    let mut by_day = Vec::new();
    for m in 1..=month {
        let mn = days_in_month_2026(m);
        let section = &sections[(m - 1) as usize];
        let mut time_rows = parse_month_times(section)?;
        if time_rows.len() > mn {
            time_rows.truncate(mn);
        } else if time_rows.len() < mn {
            return Err(format!(
                "month {m}: expected {mn} time rows, got {}",
                time_rows.len()
            )
            .into());
        }
        let dorder = date_extract_order(section, mn as u32)?;
        let date_id = is_identity_date_order(&dorder);
        by_day = recover_day_times(m, time_rows, prev_last, date_id)?;
        prev_last = by_day.last().copied();
    }

    let mut rows = Vec::with_capacity(n);
    for day in 1..=n {
        let times = to_24h_strings(&by_day[day - 1]);
        let hijri = &hijri_for_month[day - 1];
        rows.push(DayRow {
            year: 2026,
            month: month as u8,
            day: day as u8,
            date_mmddyyyy: format!("{month:02}/{day:02}/2026"),
            hijri: hijri.format_display(),
            times_24h: times,
        });
    }

    validate_month(month, &rows)?;

    match format {
        OutputFormat::Xlsx => {
            write_xlsx(&out, &rows).map_err(|e| format!("write xlsx: {e}"))?;
        }
        OutputFormat::Csv => {
            write_csv(&out, &rows).map_err(|e| format!("write csv: {e}"))?;
        }
    }

    println!(
        "wrote {} rows → {} ({})",
        rows.len(),
        out.display(),
        format.extension()
    );
    if let Some(first) = rows.first() {
        println!(
            "first: {} | {} | {} … {}",
            first.date_mmddyyyy, first.hijri, first.times_24h[0], first.times_24h[7]
        );
    }
    Ok(())
}

fn validate_month(month: u32, rows: &[DayRow]) -> Result<(), String> {
    let n = days_in_month_2026(month);
    if rows.len() != n {
        return Err(format!("row count {} != {n}", rows.len()));
    }
    for (i, r) in rows.iter().enumerate() {
        for t in &r.times_24h {
            if t.is_empty() {
                return Err(format!("blank time on day {}", i + 1));
            }
        }
    }
    if month == 1 {
        let r = &rows[0];
        if r.hijri != "11 Rejab 1447" {
            return Err(format!("Jan 1 hijri got {}", r.hijri));
        }
        let exp = [
            "04:55", "05:05", "06:28", "06:52", "12:25", "15:46", "18:19", "19:34",
        ];
        if r.times_24h != exp.map(|s| s.to_string()) {
            return Err(format!("Jan 1 times got {:?}", r.times_24h));
        }
    }
    if month == 7 {
        let r = &rows[0];
        if r.hijri != "15 Muharram 1448" {
            return Err(format!("Jul 1 hijri got {}", r.hijri));
        }
        let exp = [
            "04:37", "04:47", "06:12", "06:36", "12:25", "15:51", "18:36", "19:52",
        ];
        if r.times_24h != exp.map(|s| s.to_string()) {
            return Err(format!("Jul 1 times got {:?}", r.times_24h));
        }
    }
    if month == 2 {
        let r = &rows[18]; // day 19
        if r.hijri != "1 Ramadhan 1447" {
            return Err(format!("Feb 19 hijri got {}", r.hijri));
        }
    }
    Ok(())
}
