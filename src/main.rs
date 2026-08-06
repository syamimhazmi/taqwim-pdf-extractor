//! CLI entry: parse args → extract PDF text → library extract → write file.

use clap::{CommandFactory, Parser, ValueEnum, ValueHint};
use clap_complete::{generate, Shell};
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;
use taqwim_pdf_extractor::{
    default_output_path, detect_country, extract_month, write_rows, Country, OutputFormat,
    TAQWIM_YEAR,
};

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

#[derive(Debug, Clone, Copy, ValueEnum, Default)]
enum CliCountry {
    /// Detect from PDF text (Brunei vs Singapore markers)
    #[default]
    Auto,
    /// Brunei Taqwim layout
    Brunei,
    /// Singapore prayer timetable layout
    Singapore,
}

impl CliCountry {
    fn resolve(self, full_text: &str) -> Result<Country, String> {
        match self {
            CliCountry::Auto => detect_country(full_text).map_err(|e| e.to_string()),
            CliCountry::Brunei => Ok(Country::Brunei),
            CliCountry::Singapore => Ok(Country::Singapore),
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "taqwim-pdf-extractor",
    about = "Extract one month of prayer times (Brunei Taqwim or Singapore timetable) to xlsx or csv"
)]
struct Args {
    /// Path to the prayer timetable PDF
    #[arg(
        long,
        value_hint = ValueHint::FilePath,
        required_unless_present = "generate_completion"
    )]
    pdf: Option<PathBuf>,

    /// Gregorian month 1–12 (required). Example: --month 8 for August.
    #[arg(
        long,
        value_parser = clap::value_parser!(u32).range(1..=12),
        required_unless_present = "generate_completion"
    )]
    month: Option<u32>,

    /// Country / PDF layout [default: auto]
    #[arg(long, value_enum, default_value_t = CliCountry::Auto)]
    country: CliCountry,

    /// Output file format [default: xlsx]
    #[arg(long, value_enum, default_value_t = CliFormat::Xlsx)]
    format: CliFormat,

    /// Output path (default: out/{country}_2026_MM.<format>)
    #[arg(long, value_hint = ValueHint::AnyPath)]
    out: Option<PathBuf>,

    /// Print shell completion script to stdout and exit (hidden; see README)
    #[arg(long = "generate-completion", value_enum, hide = true)]
    generate_completion: Option<Shell>,
}

fn print_completions(shell: Shell) {
    let mut cmd = Args::command();
    let name = cmd.get_name().to_string();
    generate(shell, &mut cmd, name, &mut io::stdout());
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

    if let Some(shell) = args.generate_completion {
        print_completions(shell);
        return Ok(());
    }

    let pdf = args
        .pdf
        .ok_or("missing required argument --pdf (clap should have enforced this)")?;
    let month = args
        .month
        .ok_or("missing required argument --month (clap should have enforced this)")?;
    let format = OutputFormat::from(args.format);

    // Drop PDF bytes as soon as text exists (do not hold both in memory).
    let full_text = {
        let bytes = std::fs::read(&pdf).map_err(|e| format!("read pdf {}: {e}", pdf.display()))?;
        pdf_extract::extract_text_from_mem(&bytes).map_err(|e| format!("pdf extract: {e}"))?
    };

    let country = args.country.resolve(&full_text)?;
    let out = args
        .out
        .unwrap_or_else(|| default_output_path(country, TAQWIM_YEAR, month, format));

    let rows = extract_month(&full_text, month, country)?;
    write_rows(&out, format, &rows).map_err(|e| format!("write {}: {e}", format.extension()))?;

    println!(
        "wrote {} rows → {} ({}, {})",
        rows.len(),
        out.display(),
        country.as_str(),
        format.extension()
    );
    if let Some(first) = rows.first() {
        println!(
            "first: {} | {} | {} … {}",
            first.date_mmddyyyy(),
            first.hijri_display(),
            first.time_display(0),
            first.time_display(7)
        );
    }
    Ok(())
}
