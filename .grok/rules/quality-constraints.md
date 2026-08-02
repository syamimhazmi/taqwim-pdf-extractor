# Extreme quality constraints (project)

Agents working in **taqwim-pdf-extractor** must treat the following as hard gates, not suggestions. Full detail lives in the root `AGENTS.md`.

## Always

1. **Unit tests** for pure logic; integration tests for CLI/files.
2. **Gherkin** scenarios under `features/` for user-visible flows; keep them executable.
3. **QA checklist** before done: fmt, clippy `-D warnings`, tests, features, coverage, mutation when core logic changes, smoke if PDF available.
4. **Quality metrics** reported in the final answer (pass/fail + numbers).
5. **Mutation testing** when parse/export/time/hijri/digits/order logic changes; kill meaningful survivors.
6. **Coverage** ≥ ~90% lines on logic; do not regress.
7. **SOLID** — thin main, pure core, single-responsibility modules.
8. **Clean code** — small functions, clear names, `Result` on user paths, no unjustified deps.

## Definition of done

No green checklist → task is **not** done. Prefer stopping with a gap report over shipping unproven code.
