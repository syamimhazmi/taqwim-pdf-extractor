# taqwim-pdf-extractor

Rust CLI: extract **one month** of prayer times from multi-country PDF timetables to **Excel (default)** or **CSV**.

**Supported now:**

| Country       | Source PDF                                  | Notes                                                                                                                                        |
| ------------- | ------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| **Brunei**    | Taqwim 2026 (e.g. Brunei/Muara & Temburong) | 8 prayer columns in PDF; Hijri from the PDF                                                                                                  |
| **Singapore** | Prayer Timetable 2026                       | 6 columns in PDF; **Imsak** = Subuh − 10 min; **Dhuha** = Syuruk + 18 min; Hijri aligned with Brunei Taqwim 2026 for the same Gregorian date |

Export columns are always:

`Date | Hijri date | Imsak | Subuh | Syuruk | Dhuha | Zohor | Asar | Maghrib | Isyak`

## Requirements

- Rust toolchain (`cargo`)
- A supported 2026 prayer timetable PDF

## Build & run

```bash
cd taqwim-pdf-extractor
```

Release builds use a size-oriented Cargo profile (`opt-level = "z"`, fat LTO,
`codegen-units = 1`, symbol strip). Expect longer **link** times for
`cargo build --release` / `cargo run --release` / `cargo install --path .`.

### Brunei (auto-detected)

```bash
cargo run --release -- \
  --pdf path/to/TAQWIM\ 2026.pdf \
  --month 8 \
  --out out/Brunei-August.xlsx
```

### Singapore (auto-detected or explicit)

```bash
cargo run --release -- \
  --pdf path/to/Prayer\ Timetable\ 2026.pdf \
  --month 1 \
  --country singapore \
  --format csv \
  --out out/Singapore-January.csv
```

On success:

```text
wrote 31 rows → out/Singapore-January.csv (singapore, csv)
first: 01/01/2026 | 11 Rejab 1447 | 05:34 … 20:25
```

Country is **auto-detected** from PDF text unless you pass `--country brunei` or `--country singapore`.

### Using `~` for home (optional)

`~` expands only when it is **outside** single quotes:

```bash
cargo run --release -- \
  --pdf ~/Documents/TAQWIM\ 2026.pdf \
  --month 8 \
  --out ~/Documents/Brunei-August.xlsx
```

### Default output path (omit `--out`)

```bash
cargo run --release -- --pdf path/to/pdf --month 8
```

→ `out/brunei_2026_08.xlsx` or `out/singapore_2026_08.xlsx` depending on country (or `.csv` with `--format csv`).

## Flags

| Flag        | Required | Default                      | Notes                                               |
| ----------- | -------- | ---------------------------- | --------------------------------------------------- |
| `--pdf`     | yes      | —                            | Path to the timetable PDF. Quote paths with spaces. |
| `--month`   | yes      | —                            | Gregorian month `1`–`12`                            |
| `--country` | no       | `auto`                       | `auto`, `brunei`, or `singapore`                    |
| `--format`  | no       | `xlsx`                       | `xlsx` or `csv`                                     |
| `--out`     | no       | `out/{country}_2026_MM.xlsx` | Full path to create                                 |

```bash
cargo run --release -- --help
```

## Shell tab completion (paths)

After the binary is on your `PATH` as `taqwim-pdf-extractor`, install shell completions so **Tab** completes filesystem paths for `--pdf` and `--out` (and completes other flags).

The generator flag is **hidden** from `--help`:

```bash
# zsh (macOS)
mkdir -p ~/.zfunc
taqwim-pdf-extractor --generate-completion zsh > ~/.zfunc/_taqwim-pdf-extractor
```

Ensure `~/.zfunc` is on `fpath` and `compinit` runs in `~/.zshrc`, then open a new shell:

```bash
# in ~/.zshrc (once)
fpath=(~/.zfunc $fpath)
autoload -Uz compinit && compinit
```

Other shells:

```bash
taqwim-pdf-extractor --generate-completion bash
taqwim-pdf-extractor --generate-completion fish
```

Install the binary first if needed:

```bash
cargo install --path .
# or: cargo build --release && copy target/release/taqwim-pdf-extractor somewhere on PATH
```

Then:

```bash
taqwim-pdf-extractor --pdf <Tab>
taqwim-pdf-extractor --out <Tab>
```

**Note:** Tab completion applies to the installed binary name. Completing through `cargo run -- …` is unreliable.

## Path pitfalls

**Do not** write `~/Users/<you>/...` — that nests another `Users/...` under home.

| What you write                | Resolves to                          |
| ----------------------------- | ------------------------------------ |
| `~/Documents/...`             | `$HOME/Documents/...` ✅             |
| `/absolute/path/...`          | that absolute path ✅                |
| `~/Users/<you>/Documents/...` | `$HOME/Users/<you>/Documents/...` ❌ |

Ensure the **parent directory** of `--out` exists for custom folders:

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

## Architecture

Library + thin CLI:

| Module                                 | Responsibility                                   |
| -------------------------------------- | ------------------------------------------------ |
| `extract`                              | Use-case: PDF text + country → `Vec<DayRow>`     |
| `parse` / `times` / `digits` / `order` | Brunei text parsing and row order recovery       |
| `singapore`                            | Singapore layout, 6→8 expand, Imsak/Dhuha        |
| `hijri` / `calendar`                   | Shared Taqwim 2026 Hijri map + Gregorian lengths |
| `validate`                             | Country-aware anchors                            |
| `export` / `model`                     | Formats and domain rows                          |
| `main`                                 | CLI args, PDF I/O, write output                  |

## Tests

```bash
cargo test
cargo test --test features_extract_month
cargo llvm-cov --fail-under-lines 90
```

Optional env paths: `TAQWIM_PDF` (Brunei), `SINGAPORE_PDF` (Singapore).
