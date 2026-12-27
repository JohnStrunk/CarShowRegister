use std::cmp::Reverse;
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use std::process::ExitCode;

/// Maximum permitted repository-relative pathname length in characters.
pub const DEFAULT_MAX_LENGTH: usize = 127;

/// Directory names skipped at any depth during traversal.
pub const EXCLUDED_DIRS: &[&str] = &[".git", "__pycache__"];

/// Directory names skipped only at the repository root (matching `/target/` in `.gitignore`).
pub const ROOT_EXCLUDED_DIRS: &[&str] = &["target"];

#[derive(Debug, PartialEq, Eq)]
enum ParsedArgs {
    Help,
    Run { root: String, max_length: usize },
}

fn parse_max_length(raw: &str) -> Result<usize, String> {
    let value = raw
        .parse::<usize>()
        .map_err(|_| format!("Error: --max-length must be an integer >= 1, got {raw}"))?;
    if value < 1 {
        return Err(format!(
            "Error: --max-length must be at least 1, got {value}"
        ));
    }
    Ok(value)
}

fn parse_positional(arg: &str, root: &mut Option<String>) -> Result<(), String> {
    if root.is_none() {
        *root = Some(arg.to_string());
        Ok(())
    } else {
        Err(format!("Error: unexpected argument: {arg}"))
    }
}

fn parse_args(args: &[String]) -> Result<ParsedArgs, String> {
    let mut max_length = DEFAULT_MAX_LENGTH;
    let mut root: Option<String> = None;
    let mut after_double_dash = false;
    let mut iter = args.iter();

    while let Some(arg) = iter.next() {
        if after_double_dash {
            parse_positional(arg, &mut root)?;
            continue;
        }
        match arg.as_str() {
            "--" => after_double_dash = true,
            "-h" | "--help" => return Ok(ParsedArgs::Help),
            "--max-length" => {
                let raw = iter
                    .next()
                    .ok_or_else(|| "Error: --max-length requires a value".to_string())?;
                max_length = parse_max_length(raw)?;
            }
            _ if arg.starts_with("--max-length=") => {
                max_length = parse_max_length(&arg["--max-length=".len()..])?;
            }
            _ if arg.starts_with('-') && arg != "-" => {
                return Err(format!("Error: unknown option: {arg}"));
            }
            _ => parse_positional(arg, &mut root)?,
        }
    }

    Ok(ParsedArgs::Run {
        root: root.unwrap_or_else(|| ".".to_string()),
        max_length,
    })
}

fn is_excluded_dir(name: &str, is_root_child: bool) -> bool {
    EXCLUDED_DIRS.contains(&name) || (is_root_child && ROOT_EXCLUDED_DIRS.contains(&name))
}

#[cfg(windows)]
fn is_reparse_point(entry: &fs::DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    entry
        .metadata()
        .is_ok_and(|meta| meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0)
}

#[cfg(not(windows))]
fn is_reparse_point(_entry: &fs::DirEntry) -> bool {
    false
}

fn normalize_relative_path(root: &Path, path: &Path) -> io::Result<String> {
    let rel = path.strip_prefix(root).map_err(io::Error::other)?;
    Ok(rel
        .components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/"))
}

fn record_file_path(
    root: &Path,
    path: &Path,
    max_length: usize,
    checked_count: &mut usize,
    violations: &mut Vec<(usize, String)>,
) -> io::Result<()> {
    let rel_path = normalize_relative_path(root, path)?;
    *checked_count += 1;
    let length = rel_path.chars().count();
    if length > max_length {
        violations.push((length, rel_path));
    }
    Ok(())
}

fn should_descend(entry: &fs::DirEntry, is_root_child: bool) -> bool {
    if is_reparse_point(entry) {
        return false;
    }
    let name = entry.file_name();
    match name.to_str() {
        Some(name_str) => !is_excluded_dir(name_str, is_root_child),
        None => true,
    }
}

fn walk_dir(
    root: &Path,
    current: &Path,
    max_length: usize,
    checked_count: &mut usize,
    violations: &mut Vec<(usize, String)>,
) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(current)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    let is_root_child = current == root;

    for entry in entries {
        let file_type = entry.file_type()?;
        let path = entry.path();
        if file_type.is_symlink() {
            // Check the symlink's own relative pathname without following or recursing into it.
            record_file_path(root, &path, max_length, checked_count, violations)?;
        } else if file_type.is_dir() {
            if should_descend(&entry, is_root_child) {
                walk_dir(root, &path, max_length, checked_count, violations)?;
            }
        } else if file_type.is_file() {
            record_file_path(root, &path, max_length, checked_count, violations)?;
        }
    }

    Ok(())
}

/// Walks `root` (without following symlinks or Windows junctions) and returns
/// `(checked_count, violations)`.
///
/// Violations are sorted by descending character length, then lexicographically by
/// normalized `/`-separated relative pathname.
pub fn find_long_paths(
    root: &Path,
    max_length: usize,
) -> io::Result<(usize, Vec<(usize, String)>)> {
    let mut checked_count = 0usize;
    let mut violations = Vec::new();
    walk_dir(root, root, max_length, &mut checked_count, &mut violations)?;
    violations.sort_by(|a, b| Reverse(a.0).cmp(&Reverse(b.0)).then_with(|| a.1.cmp(&b.1)));
    Ok((checked_count, violations))
}

fn write_line(out: &mut impl Write, message: &str) -> bool {
    match writeln!(out, "{message}") {
        Ok(()) => true,
        Err(err) if err.kind() == ErrorKind::BrokenPipe => false,
        Err(_) => false,
    }
}

fn format_limit_exclusive(max_length: usize) -> u128 {
    u128::try_from(max_length).expect("usize fits in u128") + 1
}

fn usage_text() -> String {
    format!(
        "Usage: check-path-lengths [--max-length N] [ROOT]\n\n\
         Check that every repository-relative file pathname (excluding .git/ and \
         __pycache__/ at any depth, and target/ at the root) does not exceed the \
         maximum allowed length (default: {DEFAULT_MAX_LENGTH})."
    )
}

/// Executes the CLI with explicit argument and output streams for testing.
pub fn run(args: &[String], stdout: &mut impl Write, stderr: &mut impl Write) -> ExitCode {
    let parsed = match parse_args(args) {
        Ok(parsed) => parsed,
        Err(message) => {
            let _ = write_line(stderr, &message);
            return ExitCode::from(2);
        }
    };

    let (root_arg, max_length) = match parsed {
        ParsedArgs::Help => {
            return if write_line(stdout, &usage_text()) {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            };
        }
        ParsedArgs::Run { root, max_length } => (root, max_length),
    };

    let root_path = Path::new(&root_arg);
    if !root_path.is_dir() {
        let _ = write_line(
            stderr,
            &format!("Error: root directory does not exist: {root_arg}"),
        );
        return ExitCode::from(2);
    }

    let (checked_count, violations) = match find_long_paths(root_path, max_length) {
        Ok(result) => result,
        Err(err) => {
            let _ = write_line(stderr, &format!("Error scanning {root_arg}: {err}"));
            return ExitCode::from(2);
        }
    };

    let limit_expr = format!("< {}", format_limit_exclusive(max_length));
    if !violations.is_empty() {
        for (length, rel_path) in &violations {
            let _ = write_line(
                stderr,
                &format!(
                    "Path too long (actual: {length}, max: {max_length}, limit: {limit_expr}): {rel_path}"
                ),
            );
        }
        let _ = write_line(
            stderr,
            &format!(
                "Found {} pathname(s) exceeding {max_length} characters (limit: {limit_expr}).",
                violations.len()
            ),
        );
        return ExitCode::from(1);
    }

    let ok_msg = format!(
        "OK: {checked_count} file(s) checked; all pathnames are <= {max_length} characters ({limit_expr})."
    );
    if write_line(stdout, &ok_msg) {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(label: &str) -> Self {
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "check_path_lengths_{label}_{}_{}",
                std::process::id(),
                id
            ));
            fs::create_dir(&dir).expect("create unique temp dir");
            Self { path: dir }
        }

        fn create_file(&self, rel: &str) {
            let full = self.path.join(rel);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("create parent dirs");
            }
            fs::write(full, "fixture\n").expect("write fixture file");
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn build_rel_path(length: usize) -> String {
        let prefix = "dir/";
        let suffix = ".txt";
        let remaining = length
            .checked_sub(prefix.len() + suffix.len())
            .filter(|n| *n > 0)
            .expect("requested length too short for fixture path");
        format!("{prefix}{}{suffix}", "a".repeat(remaining))
    }

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn boundary_127_passes_and_reports_count() {
        let tmp = TempDir::new("boundary_127");
        tmp.create_file(&build_rel_path(127));
        let mut out = Vec::new();
        let mut err = Vec::new();

        let code = run(&args(&[tmp.path.to_str().unwrap()]), &mut out, &mut err);
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(
            err.is_empty(),
            "expected empty stderr, got: {}",
            String::from_utf8_lossy(&err)
        );
        let stdout = String::from_utf8(out).unwrap();
        assert!(
            stdout.contains("OK: 1 file(s) checked; all pathnames are <= 127 characters (< 128)."),
            "unexpected stdout: {stdout}"
        );
    }

    #[test]
    fn lengths_128_and_150_fail_with_exact_diagnostics() {
        for length in [128usize, 150usize] {
            let tmp = TempDir::new(&format!("too_long_{length}"));
            let offending = build_rel_path(length);
            tmp.create_file(&offending);
            let mut out = Vec::new();
            let mut err = Vec::new();

            let code = run(&args(&[tmp.path.to_str().unwrap()]), &mut out, &mut err);
            assert_eq!(code, ExitCode::from(1));
            assert!(out.is_empty());
            let stderr = String::from_utf8(err).unwrap();
            let expected_line =
                format!("Path too long (actual: {length}, max: 127, limit: < 128): {offending}");
            assert!(
                stderr.contains(&expected_line),
                "expected stderr to contain '{expected_line}', got:\n{stderr}"
            );
            assert!(
                stderr.contains("Found 1 pathname(s) exceeding 127 characters (limit: < 128)."),
                "unexpected summary in stderr:\n{stderr}"
            );
        }
    }

    #[test]
    fn multiple_violations_are_sorted_longest_first_then_lexicographically() {
        let tmp = TempDir::new("sorted");
        let len_130_b = format!("dir/{}.txt", "b".repeat(122));
        let len_130_a = format!("dir/{}.txt", "a".repeat(122));
        let len_140 = format!("dir/{}.txt", "c".repeat(132));
        tmp.create_file(&len_130_b);
        tmp.create_file(&len_140);
        tmp.create_file(&len_130_a);

        let (checked, violations) = find_long_paths(&tmp.path, DEFAULT_MAX_LENGTH).unwrap();
        assert_eq!(checked, 3);
        assert_eq!(
            violations,
            vec![(140, len_140), (130, len_130_a), (130, len_130_b)]
        );
    }

    #[test]
    fn root_target_and_any_depth_excluded_dirs_are_skipped() {
        let tmp = TempDir::new("excluded");
        tmp.create_file("ok.txt");
        for excluded in EXCLUDED_DIRS {
            tmp.create_file(&format!("{excluded}/objects/{}.txt", "b".repeat(140)));
            tmp.create_file(&format!("sub/{excluded}/{}.txt", "c".repeat(140)));
        }
        tmp.create_file(&format!("target/debug/{}.txt", "d".repeat(140)));
        let nested_target_file = format!("crates/foo/target/{}.txt", "e".repeat(140));
        tmp.create_file(&nested_target_file);

        let (checked, violations) = find_long_paths(&tmp.path, DEFAULT_MAX_LENGTH).unwrap();
        assert_eq!(checked, 2);
        assert_eq!(
            violations,
            vec![(nested_target_file.chars().count(), nested_target_file)]
        );
    }

    #[test]
    fn relative_paths_use_forward_slashes() {
        let tmp = TempDir::new("slashes");
        tmp.create_file("a/b/c.txt");
        let (_, violations) = find_long_paths(&tmp.path, 5).unwrap();
        assert_eq!(violations, vec![(9, "a/b/c.txt".to_string())]);
    }

    #[test]
    fn invalid_cli_arguments_return_exit_code_2() {
        let tmp = TempDir::new("invalid_cli");
        let root = tmp.path.to_str().unwrap();

        let cases = [
            args(&["--max-length", "0", root]),
            args(&["--max-length=0", root]),
            args(&["--max-length", "-5", root]),
            args(&["--max-length", "abc", root]),
            args(&["--max-length"]),
            args(&["--unknown", root]),
            args(&[root, "extra"]),
            args(&[tmp.path.join("does-not-exist").to_str().unwrap()]),
        ];

        for case in cases {
            let mut out = Vec::new();
            let mut err = Vec::new();
            let code = run(&case, &mut out, &mut err);
            assert_eq!(code, ExitCode::from(2), "expected exit 2 for args {case:?}");
            assert!(!err.is_empty(), "expected stderr message for args {case:?}");
        }
    }

    #[test]
    fn help_flag_succeeds() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run(&args(&["--help"]), &mut out, &mut err);
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(err.is_empty());
        assert!(
            String::from_utf8(out)
                .unwrap()
                .contains("Usage: check-path-lengths")
        );
    }

    #[test]
    fn max_length_equals_syntax_and_unicode_char_count() {
        let tmp = TempDir::new("unicode");
        tmp.create_file("ééé.txt"); // 7 chars, 10 UTF-8 bytes
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run(
            &args(&["--max-length=7", tmp.path.to_str().unwrap()]),
            &mut out,
            &mut err,
        );
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(err.is_empty());
    }

    #[test]
    fn max_length_usize_max_does_not_overflow() {
        let tmp = TempDir::new("usize_max");
        tmp.create_file("a.txt");
        let max_str = usize::MAX.to_string();
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run(
            &args(&["--max-length", &max_str, tmp.path.to_str().unwrap()]),
            &mut out,
            &mut err,
        );
        assert_eq!(code, ExitCode::SUCCESS);
        let expected_limit = format!("< {}", format_limit_exclusive(usize::MAX));
        let stdout = String::from_utf8(out).unwrap();
        assert!(
            stdout.contains(&expected_limit),
            "unexpected stdout: {stdout}"
        );
    }

    #[test]
    fn double_dash_and_empty_dir_and_limit_one() {
        let tmp = TempDir::new("empty_and_one");
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run(
            &args(&["--max-length=1", "--", tmp.path.to_str().unwrap()]),
            &mut out,
            &mut err,
        );
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(
            String::from_utf8(out)
                .unwrap()
                .contains("OK: 0 file(s) checked; all pathnames are <= 1 characters (< 2).")
        );
    }

    #[test]
    fn failing_stdout_writer_returns_exit_code_2() {
        struct FailingWriter;
        impl Write for FailingWriter {
            fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
                Err(io::Error::other("disk full"))
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let tmp = TempDir::new("write_fail");
        let mut out = FailingWriter;
        let mut err = Vec::new();
        let code = run(&args(&[tmp.path.to_str().unwrap()]), &mut out, &mut err);
        assert_eq!(code, ExitCode::from(2));
    }

    #[test]
    fn symlink_is_checked_without_recursing_when_supported() {
        let tmp = TempDir::new("symlink");
        let outside = TempDir::new("symlink_outside");
        outside.create_file(&format!("{}.txt", "z".repeat(140)));

        let link_path = tmp.path.join("link_dir");
        #[cfg(unix)]
        let created = std::os::unix::fs::symlink(&outside.path, &link_path).is_ok();
        #[cfg(windows)]
        let created = std::os::windows::fs::symlink_dir(&outside.path, &link_path).is_ok();
        #[cfg(not(any(unix, windows)))]
        let created = false;

        if !created {
            // Skip gracefully on environments without symlink creation privileges.
            return;
        }

        let (checked, violations) = find_long_paths(&tmp.path, DEFAULT_MAX_LENGTH).unwrap();
        assert_eq!(checked, 1, "expected only the symlink entry itself");
        assert!(
            violations.is_empty(),
            "must not recurse into symlink target"
        );
    }
}
