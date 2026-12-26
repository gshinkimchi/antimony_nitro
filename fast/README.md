# The Rust fast path

This crate translates Antimony text to SBML and SBML to Antimony text. libAntimony uses it behind its normal C functions, so callers change nothing.

## Two rules

1. **The crate only accepts a model if it is sure to write the same bytes as the C++ code.** For anything else it stops with `bail!()`, and the C++ code handles the model as if the crate did not exist. The C++ code also words every error message.
2. **C++ `Module` objects are made only when something needs them.** After a fast load, functions such as `getSBMLString` and `getMainModuleName` are answered from here. The first call to anything else builds the `Module`s from the text that was loaded (`FastPath::BuildModules` in `src/fastpath.cpp`).

A panic in the crate counts as `bail!()`.

## Files

| Step | Antimony to SBML | SBML to Antimony |
|---|---|---|
| Read | `lex.rs`, `parse.rs`, `formula.rs`, `fbc.rs` | `xml.rs`, `sbml.rs`, `names.rs` (what ids mean and become), `annotation.rs`, `mathml.rs`, `markdown.rs` |
| Complete and check | `finish.rs`, `units.rs`, `notes.rs` | `check_sbml` in `sbml.rs`, `replay.rs` |
| Write | `write.rs` | `antimony.rs` |

Both directions share `model.rs` (the model in memory), `num.rs` (numbers) and `split.rs` (several cores). `lib.rs` has the C functions, `main.rs` the command-line tool.

## Several cores

Texts of more than about 100 KB are worked on by up to 6 threads, and those of more than 2 MB by up to 10. The threads end before each function returns. The result does not depend on their number. Smaller models use one core.

Statements of Antimony depend on those before them, so one thread reads them in order. The other threads prepare what does not depend on the order: the tokens, the HTML of notes, and a summary of each simple statement such as `x = 1;` or `x identity "..."`. The parser uses such a summary only where a statement begins, and reads the tokens everywhere else. `cores_change_nothing` in `split.rs` tests that this gives the same as one core.

## What it does not accept

Among others: more than one model in a file, submodels, layouts, `distrib` and conversion factors, and most SBML packages other than `fbc`. These still get the improvements that were made to the C++ code.

## Checking it

```bash
cargo build --release
./target/release/antimony-fast --check LIST              # Antimony to SBML
./target/release/antimony-fast --from-sbml --check LIST  # SBML to Antimony
```

`LIST` has one line per model: the file, a tab, and the file with the expected output, or `-` for a model that must not be accepted. The tool prints where and how often models were declined. `N wrong` at the end must be 0.

`SPLIT=40` in the environment makes even tiny models go through the code for several cores.

The scripts in `benchmark/` make such lists from random edits of real models, with the output of the original Antimony as the reference. See `benchmark/README.md`.
