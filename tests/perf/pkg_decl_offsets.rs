//! §26.3: two packages in two files whose declarations sit at the same
//! offsets are still two packages, and the table entries of one package
//! subroutine are one declaration however a pass copies their bodies.
//! Declarations were told apart by name and span, and a span holds no file:
//! inlined in a module that imports `pb::g`, `pa::f` called `pb::g` for its
//! bare `g`, since `pb::g` sat where `pa::g` does, and a purity verdict kept
//! by name and span made `pa::k` and the impure `pb::k` share one. Telling
//! them apart by their bodies instead failed where the coverage pass gives
//! every entry a body of its own: under branch, condition or expression
//! coverage `pa::f` took its bare `g` for the module's, in one file or in
//! three, and so did a run restored from a checkpoint, and so did a run of
//! the design from the design cache or from a compiled artifact, which give
//! every entry a body of its own as well. The `T|` lines are Verilator
//! 5.046's.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

const FILES: [&str; 3] = [
    "pkg_decl_offsets_a.sv",
    "pkg_decl_offsets_b.sv",
    "pkg_decl_offsets_top.sv",
];

const EXPECTED: &[&str] = &[
    "T|0 sub=0000000 sub2=0000 sub3=0",
    "T|1 sub=1010101 sub2=1110 sub3=1",
    "T|2 sub=0101010 sub2=0000 sub3=0",
    "T|3 sub=0000000 sub2=0000 sub3=1",
    "T|4 sub=0000000 sub2=0000 sub3=0",
    "T|5 sub=0000000 sub2=0000 sub3=1",
    "T|n=4218",
];

/// An empty scratch directory for one test.
fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "xezim_pkg_decl_offsets_{tag}_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The three files under tests/perf.
fn three_files() -> Vec<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/perf");
    FILES.iter().map(|f| dir.join(f)).collect()
}

/// The three files as one file in `dir`.
fn one_file(dir: &Path) -> Vec<PathBuf> {
    let text: String = three_files()
        .iter()
        .map(|f| std::fs::read_to_string(f).unwrap())
        .collect();
    let f = dir.join("pkg_decl_offsets_one.sv");
    std::fs::write(&f, text).unwrap();
    vec![f]
}

/// Run `files` with `args` in `dir`, with inline-failure reports: the `T|`
/// lines, the `fn <name> reason=<why>` of each `[INLINE-FAIL]` line, and
/// what the run wrote to stderr.
fn run(dir: &Path, files: &[PathBuf], args: &[&str]) -> (Vec<String>, Vec<String>, String) {
    run_cached(dir, files, args, None)
}

/// `run`, with the design cache in `cache`.
fn run_cached(
    dir: &Path,
    files: &[PathBuf],
    args: &[&str],
    cache: Option<&Path>,
) -> (Vec<String>, Vec<String>, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_xezim"));
    match cache {
        Some(c) => cmd.arg("--cache-dir").arg(c),
        None => cmd.arg("--no-cache"),
    };
    let out = cmd
        .current_dir(dir)
        .env("XEZIM_COV_DB", dir.join("cov.json"))
        .env("XEZIM_PROBE_INLINE", "1")
        .args(["-s", "top"])
        .args(args)
        .args(files)
        .output()
        .expect("run xezim");
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    let text = format!("{}{stderr}", String::from_utf8_lossy(&out.stdout));
    assert!(out.status.success(), "simulation failed:\n{text}");
    let t = text
        .lines()
        .filter(|l| l.starts_with("T|"))
        .map(str::to_string)
        .collect();
    let mut fails: Vec<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix("[INLINE-FAIL] "))
        .map(str::to_string)
        .collect();
    fails.sort();
    fails.dedup();
    (t, fails, stderr)
}

#[test]
fn packages_at_equal_offsets_in_two_files() {
    let d = scratch("plain");
    let (t, fails, _) = run(&d, &three_files(), &[]);
    assert_eq!(t, EXPECTED);
    assert!(
        fails.iter().all(|f| f.starts_with("fn pb::k ")),
        "{fails:?}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn packages_at_equal_offsets_under_coverage() {
    for kind in ["branch", "cond", "expr"] {
        let d = scratch(kind);
        let arg = format!("--code-coverage={kind}");
        for files in [three_files(), one_file(&d)] {
            let (t, _, _) = run(&d, &files, &[&arg]);
            assert_eq!(t, EXPECTED, "{kind} {files:?}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// A restored run compiles the design again before it takes the
/// checkpoint's state, which holds the function table that compiling `c0`
/// kept, with a body of its own in every entry, and compiles `c3` only once
/// it has been called often, after the restore.
#[test]
fn packages_at_equal_offsets_after_a_restore() {
    let d = scratch("restore");
    let ck = d.join("pdo.ckpt");
    let save = format!("300ns,{}", ck.display());
    for cov in [&[][..], &["--code-coverage=branch"][..]] {
        let _ = std::fs::remove_file(&ck);
        let save_args = [cov, &["--save-at", save.as_str()][..]].concat();
        let (saved, _, err) = run(&d, &three_files(), &save_args);
        assert!(err.contains("saved"), "{err}");
        assert_eq!(saved, EXPECTED, "{cov:?}");
        let restore_args = [cov, &["--restore", ck.to_str().unwrap()][..]].concat();
        let (restored, _, err) = run(&d, &three_files(), &restore_args);
        assert!(err.contains("restored"), "{err}");
        assert_eq!(restored, EXPECTED, "{cov:?}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// The files in the design cache `cache` named `*.<ext>`.
fn cache_files(cache: &Path, ext: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(cache)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == ext))
        .collect();
    v.sort();
    v
}

/// The bytes that end an artifact followed by its declaration record.
const TRAILER: &[u8] = b"XZDECLT1";

/// Take the declaration record, its length and the marker off the end of
/// the artifact `path`, and return them.
fn take_record(path: &Path) -> Vec<u8> {
    let mut bytes = std::fs::read(path).unwrap();
    assert!(bytes.ends_with(TRAILER), "{path:?} has no record");
    let end = bytes.len() - 16;
    let n = u64::from_le_bytes(bytes[end..end + 8].try_into().unwrap()) as usize;
    let record = bytes.split_off(end - n);
    std::fs::write(path, bytes).unwrap();
    record
}

/// `record` with its length and the marker, as it follows an artifact.
fn framed(record: &[u8]) -> Vec<u8> {
    [record, &(record.len() as u64).to_le_bytes(), TRAILER].concat()
}

/// Append `bytes` to the file `path`.
fn append(path: &Path, bytes: &[u8]) {
    let mut f = std::fs::OpenOptions::new().append(true).open(path).unwrap();
    f.write_all(bytes).unwrap();
}

/// Compile `files` to an artifact in `dir`.
fn compile(dir: &Path, files: &[PathBuf]) -> PathBuf {
    let art = dir.join("pkg_decl_offsets.xezbc");
    let out = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .current_dir(dir)
        .args(["--compile", "--no-cache", "-s", "top", "-o"])
        .arg(&art)
        .args(files)
        .output()
        .expect("run xezim --compile");
    assert!(
        out.status.success(),
        "compile failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    art
}

/// What a run says when an artifact holds no record for its design.
const NO_RECORD: &str = "holds no usable record of its subroutine declarations";

/// A run from the design cache reads which declaration each entry holds
/// from the record the cold run wrote after the design, with the compiled
/// comb programs cached as well or not, and inlines what the cold run does.
#[test]
fn packages_at_equal_offsets_from_the_design_cache() {
    for cov in [&[][..], &["--code-coverage=branch"][..]] {
        let d = scratch("cache");
        let cache = d.join("cache");
        for files in [three_files(), one_file(&d)] {
            let _ = std::fs::remove_dir_all(&cache);
            for run in ["cold", "warm", "warm without comb programs"] {
                if run.ends_with("programs") {
                    for f in cache_files(&cache, "xezcomb") {
                        std::fs::remove_file(f).unwrap();
                    }
                }
                let (t, fails, _) = run_cached(&d, &files, cov, Some(&cache));
                assert_eq!(t, EXPECTED, "{run} {cov:?} {files:?}");
                assert!(
                    fails.iter().all(|f| f.starts_with("fn pb::k ")),
                    "{run} {cov:?} {fails:?}"
                );
            }
            let designs = cache_files(&cache, "xezbc");
            assert_eq!(designs.len(), 1, "{files:?}");
            assert!(std::fs::read(&designs[0]).unwrap().ends_with(TRAILER));
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// Without its record, with one that cannot be read, or with another
/// design's, a design from the cache leaves a call on the interpreter
/// where it cannot tell two entries at one span to be one declaration or
/// two, as the bare `f` and `pa::f`.
#[test]
fn packages_at_equal_offsets_from_the_design_cache_without_a_record() {
    let d = scratch("norecord");
    let cache = d.join("cache");
    let other = d.join("other");
    let (t, _, _) = run_cached(&d, &one_file(&d), &[], Some(&other));
    assert_eq!(t, EXPECTED);
    let others = take_record(&cache_files(&other, "xezbc")[0]);
    for cov in [&[][..], &["--code-coverage=branch"][..]] {
        for record in [
            None,
            Some(framed(b"XZDECL01 unreadable")),
            Some(others.clone()),
        ] {
            let _ = std::fs::remove_dir_all(&cache);
            let (t, _, _) = run_cached(&d, &three_files(), cov, Some(&cache));
            assert_eq!(t, EXPECTED, "cold {cov:?}");
            for f in cache_files(&cache, "xezcomb") {
                std::fs::remove_file(f).unwrap();
            }
            let design = &cache_files(&cache, "xezbc")[0];
            take_record(design);
            if let Some(bytes) = &record {
                append(design, bytes);
            }
            let (t, fails, _) = run_cached(&d, &three_files(), cov, Some(&cache));
            assert_eq!(
                t,
                EXPECTED,
                "warm {cov:?} {:?}",
                record.as_ref().map(Vec::len)
            );
            assert!(
                fails.iter().any(|f| f.starts_with("fn f ")),
                "{cov:?} {fails:?}"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// A run of a compiled artifact reads which declaration each entry holds
/// from the record `--compile` wrote after the design, and inlines what a
/// run of the files does.
#[test]
fn packages_at_equal_offsets_from_a_compiled_artifact() {
    let d = scratch("artifact");
    let art = compile(&d, &three_files());
    for cov in [&[][..], &["--code-coverage=branch"][..]] {
        let (_, from_files, _) = run(&d, &three_files(), cov);
        let (t, fails, err) = run(&d, &[art.clone()], cov);
        assert_eq!(t, EXPECTED, "{cov:?}");
        assert_eq!(fails, from_files, "{cov:?}");
        assert!(!err.contains(NO_RECORD), "{err}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Without its record, with one that cannot be read, or with another
/// design's, a run of a compiled artifact says so once and leaves the calls
/// it cannot tell apart on the interpreter.
#[test]
fn packages_at_equal_offsets_from_a_compiled_artifact_without_a_record() {
    let d = scratch("artifact_norecord");
    let one = d.join("one");
    std::fs::create_dir_all(&one).unwrap();
    let others = take_record(&compile(&one, &one_file(&d)));
    for record in [
        None,
        Some(framed(b"XZDECL01 unreadable")),
        Some(others.clone()),
    ] {
        let art = compile(&d, &three_files());
        take_record(&art);
        if let Some(bytes) = &record {
            append(&art, bytes);
        }
        let (t, fails, err) = run(&d, &[art], &[]);
        assert_eq!(t, EXPECTED, "{:?}", record.as_ref().map(Vec::len));
        assert!(fails.iter().any(|f| f.starts_with("fn f ")), "{fails:?}");
        assert_eq!(err.matches(NO_RECORD).count(), 1, "{err}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// What `--compile` says when it cannot add the record to its artifact.
#[cfg(unix)]
const NOT_ADDED: &str = "has no record of its subroutine declarations";

/// An artifact the umask leaves read-only cannot be opened again to add
/// the record: `--compile` warns, keeps the artifact and succeeds, and a
/// run of it says it has no record. (One who may write any file adds it.)
#[cfg(unix)]
#[test]
fn packages_at_equal_offsets_compiled_under_a_read_only_umask() {
    let d = scratch("umask");
    let art = d.join("pkg_decl_offsets.xezbc");
    let out = Command::new("sh")
        .current_dir(&d)
        .arg("-c")
        .arg("umask 0222; exec \"$0\" --compile --no-cache -s top -o \"$@\"")
        .arg(env!("CARGO_BIN_EXE_xezim"))
        .arg(&art)
        .args(three_files())
        .output()
        .expect("run xezim --compile");
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(out.status.success(), "{err}");
    let missing = usize::from(!std::fs::read(&art).unwrap().ends_with(TRAILER));
    assert_eq!(err.matches(NOT_ADDED).count(), missing, "{err}");
    let (t, _, err) = run(&d, &[art.clone()], &[]);
    assert_eq!(t, EXPECTED);
    assert_eq!(err.matches(NO_RECORD).count(), missing, "{err}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Wait for `child` until `limit`, and kill it after.
#[cfg(unix)]
fn wait_for(child: &mut std::process::Child, limit: std::time::Duration) -> Option<bool> {
    let start = std::time::Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return Some(status.success());
        }
        if start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// An artifact written to a named pipe reaches its reader with the record:
/// the end of the design is not the end of what it reads.
#[cfg(unix)]
#[test]
fn packages_at_equal_offsets_compiled_to_a_pipe() {
    let d = scratch("pipe");
    let limit = std::time::Duration::from_secs(120);
    for k in 0..6 {
        let pipe = d.join(format!("p{k}"));
        let got = d.join(format!("got{k}.xezbc"));
        let made = Command::new("mkfifo").arg(&pipe).status().expect("mkfifo");
        assert!(made.success());
        let mut reader = Command::new("cat")
            .arg(&pipe)
            .stdout(std::fs::File::create(&got).unwrap())
            .spawn()
            .expect("cat");
        let mut writer = Command::new(env!("CARGO_BIN_EXE_xezim"))
            .current_dir(&d)
            .args(["--compile", "--no-cache", "-s", "top", "-o"])
            .arg(&pipe)
            .args(three_files())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("run xezim --compile");
        let wrote = wait_for(&mut writer, limit);
        let read = wait_for(&mut reader, limit);
        assert_eq!((wrote, read), (Some(true), Some(true)), "run {k}");
        assert!(std::fs::read(&got).unwrap().ends_with(TRAILER), "run {k}");
    }
    let (t, fails, err) = run(&d, &[d.join("got0.xezbc")], &[]);
    assert_eq!(t, EXPECTED);
    assert!(
        fails.iter().all(|f| f.starts_with("fn pb::k ")),
        "{fails:?}"
    );
    assert!(!err.contains(NO_RECORD), "{err}");
    let _ = std::fs::remove_dir_all(&d);
}
