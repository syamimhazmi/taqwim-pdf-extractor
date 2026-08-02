# taqwim-pdf-extractor — Agent constraints

These rules are **mandatory** for every change in this repository. Agents must not ship code that fails any gate below. Prefer not shipping over shipping without proof.

## Non-negotiable quality bar

Every behavior change must be surrounded by extreme constraints:

| Constraint | Required |
|------------|----------|
| Unit tests | Yes — every pure function / module edge case |
| Gherkin / BDD scenarios | Yes — for user-visible extraction & export flows |
| QA procedures | Yes — documented checklist run before done |
| Quality metrics | Yes — coverage, mutation, clippy, fmt reported |
| Mutation testing | Yes — when logic changes; mutants must die |
| Test coverage | Yes — high line + branch; no untested public paths |
| SOLID | Yes — design reviews against SOLID |
| Clean code | Yes — readable, small, intentional names |

If a constraint cannot be satisfied yet, **stop**, state the gap, and either add the missing tests/tooling or do not merge the change.

---

## 1. Unit tests

- Prefer unit tests colocated with the module (`#[cfg(test)] mod tests`) for pure logic (`digits`, `hijri`, `order`, `parse`, `times`, export formatting).
- Integration tests live under `tests/` for CLI and file I/O.
- Cover: happy path, empty/malformed input, boundary months/days, encoding edge cases, error paths.
- Tests must assert **observable outcomes**, not implementation trivia.
- No production code change without corresponding test updates (add/fail-first when practical).

Commands:

```bash
cargo test
cargo test -- --nocapture   # when debugging failures
```

---

## 2. Gherkin / BDD tests

- Maintain behavior specs under `features/` (Gherkin `.feature` files).
- Scenarios describe **user-facing** behavior: extract month N from PDF, write xlsx/csv, row counts, column meaning, error messages for bad month/path.
- Step definitions (or a thin harness that maps scenarios to `cargo test` / CLI invocations) must stay green.
- New features or bugfixes: add or update a scenario **before** or **with** the code change.
- Scenario language: Given / When / Then; one behavior per scenario; avoid UI-implementation detail.

Minimum coverage themes:

- Extract a known month → expected row count and sample times
- Format selection (xlsx vs csv)
- Invalid month / missing PDF → clear failure, no corrupt output
- Default `out/` path behavior

If cucumber/gherkin tooling is not wired yet, agents **must** add or extend `features/*.feature` and executable checks that implement those scenarios (CLI-driven tests are acceptable) rather than skipping BDD.

---

## 3. QA procedures (definition of done)

Before marking work complete, run and report:

1. **Format** — `cargo fmt --check` (or format then re-check)
2. **Lint** — `cargo clippy --all-targets -- -D warnings`
3. **Unit + integration tests** — `cargo test`
4. **BDD / feature scenarios** — all Gherkin-backed checks green
5. **Coverage** — meet thresholds (see §6)
6. **Mutation** — when core parse/export logic changed (see §5)
7. **Manual smoke** (if PDF available) — one real `cargo run --release -- --pdf … --month N` and open output
8. **Diff review** — no dead code, no silent error swallow, no unexplained deps

Write a short **QA report** in the final response:

```text
QA:
- fmt: pass/fail
- clippy: pass/fail
- tests: N passed
- features: M scenarios
- coverage: X% lines / Y% branches (tool)
- mutation: score or skipped + reason
- smoke: done/skipped + reason
```

Incomplete QA = incomplete task.

---

## 4. Quality metrics

Track and improve (never silently regress):

| Metric | Target (default) |
|--------|------------------|
| Line coverage (src logic) | ≥ 90% |
| Branch / region coverage | ≥ 80% where measurable |
| Clippy | zero warnings with `-D warnings` |
| `cargo fmt` | clean |
| Mutation score (core modules) | ≥ 80% when run |
| Public API docs / module purpose | clear; non-obvious invariants documented |

Report metrics after substantive changes. If tooling is missing, install project-standard tools rather than inventing one-off scripts.

Suggested Rust tooling:

- Coverage: `cargo llvm-cov` (or `cargo tarpaulin`)
- Mutation: `cargo mutants` (or equivalent)
- Lint/format: `clippy`, `rustfmt`

---

## 5. Mutation testing

- Required when changing **parse, times, hijri, digits, order, export** logic.
- Run mutation testing on the touched crate/modules; surviving mutants that matter must be killed with new tests.
- Do not “fix” mutation failures by weakening tests or excluding code without justification.
- If mutation run is too slow for a tiny pure refactor with full unit coverage already proven, state that and still prefer a focused `cargo mutants --revs` / path-limited run when available.

```bash
# Example — adjust to project setup
cargo mutants -- --test-threads=2
```

---

## 6. Test coverage

- New code ships with tests that exercise it; uncovered lines need a reason (e.g. thin `main` wiring only).
- Prefer testing pure functions over mocking the world; keep I/O at the edges.
- Use fixtures under `tests/fixtures/` for sample text/PDF snippets when full PDF is unavailable.
- Never lower coverage thresholds to land a PR; raise tests instead.

```bash
cargo llvm-cov --fail-under-lines 90
```

(If the exact flag differs by tool version, use the equivalent fail-under option.)

---

## 7. SOLID principles

Design and review every non-trivial change against:

| Principle | Expectation in this crate |
|-----------|---------------------------|
| **S**ingle responsibility | One module ≈ one reason to change (parse ≠ export ≠ CLI) |
| **O**pen/closed | Extend formats/columns via clear types/traits, not copy-paste branches everywhere |
| **L**iskov | Trait impls honor the trait contract; no surprise panics for valid inputs |
| **I**nterface segregation | Small focused functions/traits; avoid god “context” bags |
| **D**ependency inversion | Core logic depends on data/traits, not on CLI or concrete file paths |

- Keep `main` thin: parse args → call library-style functions → handle errors.
- Prefer pure functions returning `Result` over side effects deep in modules.
- Reject designs that couple PDF text parsing to Excel crates unnecessarily.

---

## 8. Clean code

- Names reveal intent (`parse_prayer_row`, not `do_stuff`).
- Functions small; one level of abstraction per function.
- No commented-out code; no TODOs without issue/context.
- Errors: use `Result` + meaningful messages; no `unwrap()` on fallible user input paths.
- Comments explain **why**, not what the code already says.
- Avoid premature abstraction; also avoid “one big function” dumping grounds.
- Dependencies: justify each new crate; prefer std + existing deps.
- Match existing module style in `src/` unless improving consistency project-wide.

---

## Change workflow (agents)

1. **Understand** — read relevant `src/*`, tests, features; do not guess PDF layout.
2. **Specify** — add/adjust Gherkin scenario and/or unit tests for the intended behavior.
3. **Implement** — smallest change that makes tests pass; SOLID + clean code.
4. **Prove** — fmt, clippy, tests, coverage, mutation as required.
5. **QA report** — paste the checklist results.
6. **Stop if red** — do not claim done while any required gate fails.

### Forbidden without explicit user override

- Shipping untested parsing/export changes
- Disabling clippy/tests/coverage to “get green”
- Large refactors without tests protecting behavior
- Adding network/cloud dependencies for this local CLI without discussion

---

## Project context (short)

- Rust CLI: extract one month of prayer times from multi-country PDFs → xlsx (default) or csv.
- Countries: **Brunei** (Taqwim) and **Singapore** (timetable; Imsak/Dhuha derived; Hijri from shared Taqwim 2026 map).
- Modules under `src/`: `digits`, `export`, `extract`, `hijri`, `order`, `parse`, `singapore`, `times`, `validate`, `main`.
- Prefer long-term architecture and the simplest design that fully meets requirements (see also global architecture rules).

## Commands cheat sheet

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
cargo llvm-cov
cargo mutants
cargo run --release -- --pdf <path> --month <1-12> [--country auto|brunei|singapore] [--format csv|xlsx] [--out <path>]
```
