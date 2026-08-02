//! CLI entry: parse args → extract PDF text → library extract → write file.

use clap::{Parser, ValueEnum};
use std::path::PathBuf;
use std::process::ExitCode;
use taqwim_pdf_extractor::{default_output_path, extract_month, write_rows, OutputFormat, TAQWIM_YEAR};

#[derive(Debug, Clone, Copy, ValueEnum, Default)]
enum CliFormat {
    /// Excel workbook (.xlsx) — default
    #[default]
    Xlsx,
    /// UTF-8 CSV with BOM
    Csv,
}

impl From<CliFormat> for OutputFormat {
    fn from(f: CliFormat) -> Self {
        match f {
            CliFormat::Xlsx => OutputFormat::Xlsx,
            CliFormat::Csv => OutputFormat::Csv,
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "taqwim-pdf-extractor",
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
    #[arg(long, value_enum, default_value_t = CliFormat::Xlsx)]
    format: CliFormat,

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
    let format = OutputFormat::from(args.format);
    let out = args
        .out
        .unwrap_or_else(|| default_output_path(TAQWIM_YEAR, args.month, format));

    let bytes =
        std::fs::read(&args.pdf).map_err(|e| format!("read pdf {}: {e}", args.pdf.display()))?;
    let full_text =
        pdf_extract::extract_text_from_mem(&bytes).map_err(|e| format!("pdf extract: {e}"))?;

    let rows = extract_month(&full_text, args.month)?;
    write_rows(&out, format, &rows).map_err(|e| format!("write {}: {e}", format.extension()))?;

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
