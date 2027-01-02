# Pretty

A fast, opinionated .NET code formatter written in Rust.

**Early MVP.** Currently formats C# block indentation only. Not published yet.

## Use

Once published (requires .NET 10):

```sh
dotnet tool install -g dotnet-pretty
dotnet pretty
dotnet pretty --check
```

Native CLI (requires Rust only to build):

```sh
cargo build --release --locked
./target/release/pretty src/
./target/release/pretty --check src/
```

### Experimental LINQ preview

`dotnet pretty --preview-linq Example.cs` prints a single file to stdout without writing.
It wraps single-line return chains over 120 characters before each member call.
At least two calls and a Where, Select, SelectMany, OrderBy or GroupBy name are required.
Matching uses syntax only. Nested calls stay intact. Comments, tab-indented returns,
query comprehension syntax and already multiline statements are outside this preview.
Review before applying manually. Added lines can change caller information in C#.

| Exit code | Meaning |
| --- | --- |
| 0 | Success / already formatted |
| 1 | Changes required in check mode |
| 2 | Invalid syntax, unsupported input or I/O error |

By default Pretty writes changed files. Use `--check` for CI. Explicit paths
override ignore rules; directory walks respect ignore files and skip hidden
paths and build directories. Only UTF-8 C# files are supported.

## How it works

```mermaid
flowchart LR
    CLI["dotnet pretty"] --> Native["Rust CLI"]
    Native --> CST["Tree-sitter C#"]
    CST --> Printer["Indentation printer"]
    Printer --> Verify["Reparse & compare tokens"]
    Verify --> Write["Atomic file replacement"]
```

The printer preserves inline spacing, line endings, BOM, comments and string
contents. It rejects syntax errors and preprocessor directives; unsupported
files are never rewritten. Each file is processed independently, so a failed
file does not roll back changes to other files. The final write uses a temporary
file in the same directory; the concurrent-edit check is best effort, not a lock.
This is not a complete C# formatter, nor a compiler/semantic equivalence proof.
No line wrapping, spacing rules, configuration, cache or XML support yet.

## Development

See [engineering rules](AGENTS.md).

```sh
python scripts/test_architecture.py
python scripts/check_architecture.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

CI enforces direct dependency boundaries and inherited workspace lints.
Track the remaining architecture and formatter work in [issues](https://github.com/CSharp-RU/pretty/issues).

CI builds on Windows, Linux and macOS (x64 and ARM64), assembles a NuGet
package and tests the installed command on each platform. Publishing is manual and
blocked until every check succeeds.

To test a host-only package locally (example: Linux x64):

```sh
cargo build --release --locked
python scripts/stage-native.py linux-x64
dotnet pack dotnet/Pretty.Tool -c Release -o artifacts/packages
python scripts/smoke-package.py artifacts/packages
```

Such a local package contains only the staged binary. The CI package must
include all six binaries.

## Publishing

One-time setup: [NuGet Trusted Publishing](https://learn.microsoft.com/nuget/nuget-org/trusted-publishing).

- Repository owner: `CSharp-RU`, repository: `pretty`.
- Workflow file: `release.yml`, environment: `nuget`.
- Scope: new package and new versions, restricted to `dotnet-pretty`.
- Create the GitHub environment `nuget`, restrict deployment to `main` and
  add the environment secret `NUGET_USER` (NuGet profile name, not email).

Set the same version in Cargo.toml and Pretty.Tool.csproj. Run
**Publish to NuGet** from Actions on `main`. It runs the complete CI matrix
and pushes the exact tested package using a short-lived OIDC credential.
No release is published from a pull request.

## Benchmarks

```sh
dotnet tool install csharpier --version 1.4.3 --tool-path artifacts/tools
python benchmarks/compare.py --pretty target/release/pretty --csharpier artifacts/tools/csharpier
```

On Windows use the `.exe` paths. The benchmark uses fresh identical generated
files for each run, disables CSharpier's cache, records versions and alternates
execution order. It measures native CLI wall time including process startup.
Pretty currently performs less formatting work, so these numbers are
**not** evidence of equivalent-work speedup. A real-world corpus and Roslyn
differential validation are planned.

## License

MIT
