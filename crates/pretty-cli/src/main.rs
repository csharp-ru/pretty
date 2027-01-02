use clap::Parser;
use ignore::WalkBuilder;
use pretty_core::Formatter;
use rayon::prelude::*;
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

#[derive(Parser)]
#[command(name = "pretty", version, about = "A conservative native C# formatter")]
struct Args {
    /// Check formatting without modifying files.
    #[arg(long, conflicts_with = "write")]
    check: bool,
    /// Write changes (the default).
    #[arg(long)]
    write: bool,
    /// Preview long return queries on stdout. Never write files.
    #[arg(long, conflicts_with_all = ["write", "check"])]
    preview_linq: bool,
    /// C# files or directories.
    #[arg(default_value = ".")]
    paths: Vec<PathBuf>,
}

fn is_csharp(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "cs")
}

fn discover(paths: &[PathBuf]) -> Result<BTreeSet<PathBuf>, String> {
    let mut files = BTreeSet::new();
    for path in paths {
        let meta = fs::symlink_metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if meta.is_symlink() {
            return Err(format!(
                "{}: symbolic links are not supported",
                path.display()
            ));
        }
        if meta.is_file() && is_csharp(path) {
            files.insert(path.canonicalize().map_err(|e| e.to_string())?);
        } else if meta.is_dir() {
            let mut builder = WalkBuilder::new(path);
            builder
                .require_git(false)
                .follow_links(false)
                .filter_entry(|entry| {
                    entry.depth() == 0
                        || !matches!(
                            entry.file_name().to_str(),
                            Some(".git" | "bin" | "obj" | "target")
                        )
                });
            for item in builder.build() {
                let entry = item.map_err(|e| e.to_string())?;
                if entry.file_type().is_some_and(|kind| kind.is_file()) && is_csharp(entry.path()) {
                    files.insert(entry.path().canonicalize().map_err(|e| e.to_string())?);
                }
            }
        } else {
            return Err(format!(
                "{}: expected a .cs file or directory",
                path.display()
            ));
        }
    }
    Ok(files)
}

fn replace(path: &Path, before: &str, after: &str) -> io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() || metadata.permissions().readonly() {
        return Err(io::Error::other("not a writable regular file"));
    }
    let mut temp = tempfile::NamedTempFile::new_in(
        path.parent()
            .ok_or_else(|| io::Error::other("missing parent directory"))?,
    )?;
    temp.write_all(after.as_bytes())?;
    temp.as_file().set_permissions(metadata.permissions())?;
    temp.as_file().sync_all()?;
    if fs::read(path)? != before.as_bytes() {
        return Err(io::Error::other("file changed during formatting"));
    }
    temp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

fn process(path: &Path, check: bool, formatter: &mut Formatter) -> Result<bool, String> {
    let source = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let output = formatter.format(&source).map_err(|e| e.to_string())?;
    if output == source {
        return Ok(false);
    }
    if !check {
        replace(path, &source, &output).map_err(|e| e.to_string())?;
    }
    Ok(true)
}

fn preview(files: &[PathBuf]) -> Result<(), String> {
    let [file] = files else {
        return Err("--preview-linq requires one C# file".to_owned());
    };
    let input = fs::read_to_string(file).map_err(|e| e.to_string())?;
    let output = Formatter::new()
        .and_then(|mut f| f.preview_linq(&input))
        .map_err(|e| e.to_string())?;
    io::stdout()
        .write_all(output.as_bytes())
        .map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let args = Args::parse();
    let files = match discover(&args.paths) {
        Ok(files) => files.into_iter().collect::<Vec<_>>(),
        Err(error) => {
            eprintln!("pretty: {error}");
            return ExitCode::from(2);
        }
    };
    if args.preview_linq {
        return match preview(&files) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("pretty: {error}");
                ExitCode::from(2)
            }
        };
    }
    let results: Vec<_> = files
        .par_iter()
        .map_init(Formatter::new, |formatter, path| match formatter {
            Ok(formatter) => process(path, args.check, formatter),
            Err(error) => Err(error.to_string()),
        })
        .collect();

    let mut changed = 0;
    let mut errors = 0;
    for (file, result) in files.iter().zip(results) {
        match result {
            Ok(true) => {
                changed += 1;
                println!("{}", file.display());
            }
            Ok(false) => {}
            Err(error) => {
                errors += 1;
                eprintln!("{}: {error}", file.display());
            }
        }
    }
    eprintln!("{} files, {changed} changed, {errors} errors", files.len());
    ExitCode::from(if errors > 0 {
        2
    } else if args.check && changed > 0 {
        1
    } else {
        0
    })
}
