# taqwim-pdf-extractor

Rust CLI: extract **one month** of prayer times from Brunei **TAQWIM 2026.pdf** (Brunei/Muara & Temburong).

**Default output: `.xlsx`**. Optional CSV via `--format csv`.

## Requirements

- Rust toolchain (`cargo`)
- The Taqwim PDF (2026)

## Build & run

From this directory:

```bash
cd taqwim-pdf-extractor
```

### Extract one month to Excel (default)

```bash
cargo run --release -- \
  --pdf path/to/TAQWIM\ 2026.pdf \
  --month 8 \
  --out out/Brunei-August.xlsx
```

On success you should see something like:

```text
wrote 31 rows → out/Brunei-August.xlsx (xlsx)
```

That path is where the file actually is — open it there, or check the printed location.

### Using `~` for home (optional)

`~` expands only when it is **outside** single quotes:

```bash
# Good: ~ replaces the home directory
cargo run --release -- \
  --pdf ~/Documents/TAQWIM\ 2026.pdf \
  --month 8 \
  --out ~/Documents/Brunei-August.xlsx
```

```bash
# Also good: quote paths that contain spaces
cargo run --release -- \
  --pdf "path/to/TAQWIM 2026.pdf" \
  --month 8 \
  --out "path/to/output/Brunei-August.xlsx"
```

### Extract to CSV

```bash
cargo run --release -- \
  --pdf path/to/TAQWIM\ 2026.pdf \
  --month 8 \
  --format csv \
  --out out/Brunei-August.csv
```

### Default output path (omit `--out`)

If you skip `--out`, the file is written under the project `out/` folder:

```bash
cargo run --release -- \
  --pdf path/to/TAQWIM\ 2026.pdf \
  --month 8
```

→ `out/taqwim_2026_08.xlsx` (or `.csv` if `--format csv`)

Project-local example:

```bash
cargo run --release -- \
  --pdf path/to/TAQWIM\ 2026.pdf \
  --month 8 \
  --out out/august_2026_brunei.xlsx
```

## Flags

| Flag | Required | Default | Notes |
|------|----------|---------|--------|
| `--pdf` | yes | — | Path to `TAQWIM 2026.pdf`. Quote paths with spaces. |
| `--month` | yes | — | Gregorian month `1`–`12` (e.g. `8` = August). |
| `--format` | no | `xlsx` | `xlsx` or `csv` |
| `--out` | no | `out/taqwim_2026_MM.xlsx` (or `.csv`) | Full path to the file to create |

Help:

```bash
cargo run --release -- --help
```

## Path pitfalls (common mistake)

**Do not** write `~/Users/<you>/...` — that nests another `Users/...` under your home directory.

| What you write | What the shell resolves to |
|----------------|----------------------------|
| `~/Documents/...` | `$HOME/Documents/...` ✅ |
| `/absolute/path/to/...` | that absolute path ✅ |
| `~/Users/<you>/Documents/...` | `$HOME/Users/<you>/Documents/...` ❌ |

If you cannot find the output:

1. Re-read the `wrote N rows → ...` line from the terminal (that is the real path).
2. Or search from home:

```bash
find ~ -name 'Brunei-August.xlsx' 2>/dev/null
```

**Spaces in paths:** either quote the whole path, or escape spaces with `\`:

```bash
--out "path/to/Prayer time/Brunei-August.xlsx"
# or
--out path/to/Prayer\ time/Brunei-August.xlsx
```

Ensure the **parent directory** of `--out` exists when you need a custom folder:

```bash
mkdir -p path/to/output
```

## Output formats

### XLSX

- **Date** = real Excel date (`mm/dd/yyyy`)
- **Prayer times** = real Excel times (`hh:mm`, 24h)
- **Hijri date** = text

### CSV

- UTF-8 with BOM; all fields text (`MM/DD/YYYY`, `HH:mm`)

## Columns

`Date | Hijri date | Imsak | Subuh | Syuruk | Dhuha | Zohor | Asar | Maghrib | Isyak`

## Architecture

Library + thin CLI (SOLID-oriented layering):

| Module | Responsibility |
|--------|----------------|
| `extract` | Use-case: PDF text → `Vec<DayRow>` |
| `parse` / `times` / `digits` | Text and token parsing |
| `order` | Recover calendar-day order of time rows |
| `hijri` / `calendar` | Hijri walk and Gregorian month lengths |
| `validate` | Anchors and structural checks |
| `export` / `model` | Formats and domain rows |
| `main` | CLI args, PDF I/O, write output |

Core logic does not depend on clap or filesystem paths.

## Tests

```bash
cargo test
cargo test --test features_extract_month   # Gherkin scenarios (needs PDF for happy paths)
cargo llvm-cov --fail-under-lines 90
```
