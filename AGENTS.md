# Pretty engineering rules

Pretty is a native C# formatter, not a compiler. Preserve correctness before optimizing.

## Architecture

- `pretty-cli` owns arguments, discovery, scheduling, I/O and exit codes.
- `pretty-core` owns parsing, printing and output validation. It must not access
  the filesystem, environment, process or network. Keep public API small.
- Core internals: `parser` adapts Tree-sitter, `printer` emits text,
  `validation` independently compares tokens and syntax. `Formatter` coordinates.
- Keep the .NET Tool as a thin launcher; do not add formatting logic there.
- Use existing modules first. Add a crate or dependency only with a justified
  boundary and an explicit architecture-policy change.
- No regex-based parsing, global mutable state or generic framework layers.

## Quality

- Inherit workspace lints. No unsafe code, unwrap/expect/panic/todo/unimplemented
  or dbg in production. Test-only unwrap/expect exemptions must be local.
- Report errors via Result; never replace a file after failed parsing or validation.
- Preserve literals, comments, encoding and line endings unless a documented
  formatting rule explicitly permits a change. Unsupported cases must fail closed.
- Add a regression test for each fix; verify idempotence for every new rule.
- Do not claim semantic equivalence from Tree-sitter alone. Roslyn is planned as
  a test-only independent oracle.
- Measure performance with equal coverage; do not remove validation for speed.
- Do not weaken CI, use pull_request_target, or publish from PR workflows.

## Before opening or updating a PR

```sh
python scripts/test_architecture.py
python scripts/check_architecture.py
python scripts/test_release_metadata.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Report actual results and blockers. Keep unresolved acceptance criteria open.
