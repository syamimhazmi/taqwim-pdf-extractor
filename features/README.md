# Feature specs (Gherkin)

BDD scenarios for **taqwim-pdf-extractor**. Agents must keep these aligned with behavior and back them with executable checks (`tests/`, CLI integration tests, or cucumber harness).

## Executable harness

Scenarios in `extract_month.feature` are implemented as CLI/library integration tests:

```bash
cargo test --test features_extract_month
```

PDF-backed scenarios use `TAQWIM_PDF` / `SINGAPORE_PDF` if set, otherwise default local 2026 PDF paths for Brunei and Singapore. They skip cleanly when the PDF is missing (error scenarios always run).

## Conventions

- One behavior per scenario
- User language (Given / When / Then)
- Cover extract, formats, errors, default output paths

See root `AGENTS.md` §2.
