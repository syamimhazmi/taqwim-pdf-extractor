# taqwim-extractor

Rust CLI: extract **one month** of prayer times from Brunei **TAQWIM 2026.pdf** (Brunei/Muara & Temburong).

**Default output: `.xlsx`**. Optional CSV via `--format csv`.

## Requirements

- Rust toolchain (`cargo`)
- The Taqwim PDF (2026)

## Build & run

From this directory:

```bash
cd taqwim-extractor
```

### Extract one month to Excel (default)

```bash
cargo run --release -- \
  --pdf "/Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/TAQWIM 2026.pdf" \
  --month 8 \
  --out "/Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/2026/Brunei-August.xlsx"
```

On success you should see something like:

```text
wrote 31 rows → /Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/2026/Brunei-August.xlsx (xlsx)
```

That path is where the file actually is — open it there, or check Finder at the printed location.

### Using `~` for home (optional)

`~` expands only when it is **outside** single quotes and not combined with a full `/Users/...` path:

```bash
# Good: ~ replaces the home directory
cargo run --release -- \
  --pdf ~/Documents/TheNoor/Prayer\ time/Brunei/TAQWIM\ 2026.pdf \
  --month 8 \
  --out ~/Documents/TheNoor/Prayer\ time/Brunei/2026/Brunei-August.xlsx
```

```bash
# Also good: absolute paths (recommended; no ambiguity)
cargo run --release -- \
  --pdf "/Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/TAQWIM 2026.pdf" \
  --month 8 \
  --out "/Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/2026/Brunei-August.xlsx"
```

### Extract to CSV

```bash
cargo run --release -- \
  --pdf "/Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/TAQWIM 2026.pdf" \
  --month 8 \
  --format csv \
  --out "/Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/2026/Brunei-August.csv"
```

### Default output path (omit `--out`)

If you skip `--out`, the file is written under the project `out/` folder:

```bash
cargo run --release -- \
  --pdf "/Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/TAQWIM 2026.pdf" \
  --month 8
```

→ `out/taqwim_2026_08.xlsx` (or `.csv` if `--format csv`)

Project-local example:

```bash
cargo run --release -- \
  --pdf "/Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/TAQWIM 2026.pdf" \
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

**Do not** write `~/Users/syamimhazmi/...`.

| What you write | What the shell resolves to |
|----------------|----------------------------|
| `~/Documents/...` | `/Users/syamimhazmi/Documents/...` ✅ |
| `/Users/syamimhazmi/Documents/...` | `/Users/syamimhazmi/Documents/...` ✅ |
| `~/Users/syamimhazmi/Documents/...` | `/Users/syamimhazmi/Users/syamimhazmi/Documents/...` ❌ |

That last form still “works” (the tool may create nested folders and write the file), but the file will **not** appear under your real Documents folder — it ends up under a nested `Users/syamimhazmi` inside your home directory.

If you cannot find the output:

1. Re-read the `wrote N rows → ...` line from the terminal (that is the real path).
2. Or search from home:

```bash
find ~ -name 'Brunei-August.xlsx' 2>/dev/null
```

Move a misplaced file to the intended folder:

```bash
mv "/Users/syamimhazmi/Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/2026/Brunei-August.xlsx" \
   "/Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/2026/"
```

**Spaces in paths:** either quote the whole path, or escape spaces with `\`:

```bash
--out "/Users/.../Prayer time/Brunei/2026/Brunei-August.xlsx"
# or
--out ~/Documents/TheNoor/Prayer\ time/Brunei/2026/Brunei-August.xlsx
```

Ensure the **parent directory** of `--out` already exists (the tool writes the file; it may create intermediate dirs depending on usage, but prefer creating the year folder yourself if needed):

```bash
mkdir -p "/Users/syamimhazmi/Documents/TheNoor/Prayer time/Brunei/2026"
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

## Tests

```bash
cargo test
```
