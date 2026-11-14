//! One-time recovery from verified originals. No legacy telemetry is converted.
use hawk_scope::core::{Control, Error, Library, Result, import};
use import::{ImportDestination, ImportOptions, ImportSelection};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn invalid(message: impl ToString) -> Error {
    Error::new("recovery_invalid", message)
}

fn id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}
fn literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}
fn normalize(path: PathBuf) -> PathBuf {
    let value = path.to_string_lossy();
    if let Some(unc) = value.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{unc}"))
    } else if let Some(local) = value.strip_prefix(r"\\?\") {
        PathBuf::from(local)
    } else {
        path
    }
}
fn attach(root: &Path) -> Result<duckdb::Connection> {
    let conn = duckdb::Connection::open_in_memory_with_flags(
        duckdb::Config::default().allow_unsigned_extensions()?,
    )?;
    let platform = if cfg!(windows) {
        "windows_amd64"
    } else if cfg!(target_os = "macos") {
        "osx_arm64"
    } else {
        "linux_amd64"
    };
    let runtime = std::env::var_os("HAWK_SCOPE_RUNTIME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("runtime")
                .join(platform)
        });
    conn.execute_batch("SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; SET threads=4; SET checkpoint_on_detach=DISABLED; PRAGMA disable_checkpoint_on_shutdown;")?;
    for name in ["sqlite_scanner", "ducklake"] {
        conn.execute_batch(&format!(
            "LOAD {}",
            literal(
                &runtime
                    .join(format!("{name}.duckdb_extension"))
                    .to_string_lossy()
                    .replace('\\', "/")
            )
        ))?;
    }
    conn.execute_batch(&format!(
        "ATTACH {} AS lake (DATA_PATH {}, AUTOMATIC_MIGRATION false, READ_ONLY); USE lake",
        literal(&format!(
            "ducklake:sqlite:{}",
            root.join("catalog.sqlite")
                .to_string_lossy()
                .replace('\\', "/")
        )),
        literal(&root.join("data").to_string_lossy().replace('\\', "/"))
    ))?;
    Ok(conn)
}
fn regular(path: &Path, directory: bool) -> Result<()> {
    let m = std::fs::symlink_metadata(path)
        .map_err(|error| invalid(format!("Cannot read {}: {error}", path.display())))?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return Err(invalid(format!("Linked recovery path: {}", path.display())));
        }
    }
    if m.file_type().is_symlink() || (if directory { !m.is_dir() } else { !m.is_file() }) {
        return Err(invalid(format!(
            "Invalid recovery path: {}",
            path.display()
        )));
    }
    Ok(())
}
fn safe_file(root: &Path, path: &str, folder: &str) -> Result<PathBuf> {
    safe_relative(path)?;
    let parts = path.split('/').collect::<Vec<_>>();
    if parts.len() != 2 || parts[0] != folder || path.contains('\\') {
        return Err(invalid(format!("Unsafe retained path: {path}")));
    }
    regular(root, true)?;
    regular(&root.join(folder), true)?;
    let result = root.join(path);
    regular(&result, false)?;
    Ok(result)
}
fn digest(path: &Path, copy: Option<&Path>, c: &Control) -> Result<(u64, String)> {
    digest_with_progress(path, copy, c, || Ok(()))
}
fn digest_with_progress(
    path: &Path,
    copy: Option<&Path>,
    c: &Control,
    mut progress: impl FnMut() -> Result<()>,
) -> Result<(u64, String)> {
    use sha2::{Digest, Sha256};
    use std::io::{Read, Write};
    regular(path, false)?;
    let mut input = std::fs::File::open(path)?;
    let mut output = copy
        .map(|p| {
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(p)
        })
        .transpose()?;
    let mut hash = Sha256::new();
    let mut length = 0;
    let mut buffer = [0u8; 65536];
    loop {
        c.check()?;
        let n = input.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        length += n as u64;
        if let Some(out) = &mut output {
            out.write_all(&buffer[..n])?;
        }
        progress()?;
    }
    if let Some(out) = output {
        out.sync_all()?;
    }
    Ok((length, format!("{:x}", hash.finalize())))
}

fn reconstruct(path: &Path, destination: &Path, expected: (u64, &str), c: &Control) -> Result<()> {
    reconstruct_with_progress(path, destination, expected, c, || Ok(()))
}
fn reconstruct_with_progress(
    path: &Path,
    destination: &Path,
    expected: (u64, &str),
    c: &Control,
    progress: impl FnMut() -> Result<()>,
) -> Result<()> {
    if destination.exists() {
        let (length, hash) = digest(destination, None, c)?;
        if (length, hash.as_str()) != expected {
            return Err(invalid(format!(
                "Reconstructed input differs from original: {}",
                destination.display()
            )));
        }
        return Ok(());
    }
    // No partial copy receives the final reconstructed filename. The private
    // temporary directory removes incomplete copies on errors and cancellation.
    let temporary = tempfile::Builder::new().prefix(".recovery-").tempdir_in(
        destination
            .parent()
            .ok_or_else(|| invalid("Missing reconstruction directory"))?,
    )?;
    let staged = temporary.path().join("input");
    let (length, hash) = digest_with_progress(path, Some(&staged), c, progress)?;
    if (length, hash.as_str()) != expected {
        return Err(invalid(format!(
            "Original changed during reconstruction: {}",
            path.display()
        )));
    }
    c.check()?;
    // Same-filesystem, no-clobber publication; the temporary link is removed
    // with its directory after the verified destination becomes visible.
    std::fs::hard_link(&staged, destination)?;
    Ok(())
}

#[cfg(test)]
mod reconstruction_tests {
    use super::*;
    #[test]
    fn interrupted_copy_removes_partial_input_and_resumes() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("original");
        let target = dir.path().join("reconstructed");
        std::fs::write(&input, vec![42; 131072]).unwrap();
        let (length, hash) = digest(&input, None, &Control::default()).unwrap();
        let cancelled = Control::default();
        let mut copied = false;
        let error = reconstruct_with_progress(&input, &target, (length, &hash), &cancelled, || {
            copied = true;
            cancelled.cancel();
            Ok(())
        })
        .unwrap_err();
        assert!(copied);
        assert_eq!(error.code, "cancelled");
        assert!(!target.exists());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        reconstruct(&input, &target, (length, &hash), &Control::default()).unwrap();
        reconstruct(&input, &target, (length, &hash), &Control::default()).unwrap();
        assert_eq!(
            std::fs::read(input).unwrap(),
            std::fs::read(target).unwrap()
        );
    }
}

#[derive(Debug, Serialize)]
pub struct RecoveryOutcome {
    pub sources: usize,
    pub observations: i64,
    pub replacement: PathBuf,
}

struct Source {
    robot: String,
    hash: String,
    length: i64,
    retained: String,
    observations: i64,
    format: String,
    run: Option<String>,
    relative: Option<String>,
    recording: String,
    original: String,
}

fn hoot_relative(source: &Source) -> Result<&str> {
    let recorded = source
        .relative
        .as_deref()
        .ok_or_else(|| invalid("Missing Hoot relative path"))?;
    let relative = if source.run.is_some() {
        recorded
    } else {
        recorded
            .rsplit(['/', '\\'])
            .next()
            .filter(|name| !name.is_empty())
            .ok_or_else(|| invalid("Missing loose Hoot filename"))?
    };
    safe_relative(relative)?;
    if !relative.to_ascii_lowercase().ends_with(".hoot") {
        return Err(invalid("Invalid Hoot filename"));
    }
    Ok(relative)
}

/// Reads only old metadata, including when an old conversion was interrupted.
/// Rerunning against the same replacement uses normal source deduplication.
pub fn rebuild(old: &Path, replacement: &Path, c: &Control) -> Result<RecoveryOutcome> {
    let old = normalize(std::fs::canonicalize(old)?);
    regular(&old, true)?;
    let conn = attach(&old)?;
    conn.execute_batch("BEGIN")?;
    let robots = conn
        .prepare("SELECT id,name,season,team FROM catalog.robots ORDER BY id")?
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i32>(2)?,
                r.get::<_, Option<i32>>(3)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let sources = conn.prepare("SELECT s.robot_id,s.sha256,s.byte_length,s.retained_path,s.observations,coalesce(p.format,'wpilog'),p.run_directory,p.relative_path,s.recording_id,s.original_path FROM catalog.sources s LEFT JOIN catalog.source_provenance p ON p.source_id=s.id ORDER BY s.robot_id,s.id")?
        .query_map([], |r| Ok(Source { robot:r.get(0)?,hash:r.get(1)?,length:r.get(2)?,retained:r.get(3)?,observations:r.get(4)?,format:r.get(5)?,run:r.get(6)?,relative:r.get(7)?,recording:r.get(8)?,original:r.get(9)? }))?
        .collect::<std::result::Result<Vec<_>,_>>()?;
    let count: i64 = conn.query_row("SELECT count(*) FROM catalog.sources", [], |r| r.get(0))?;
    let invalid_provenance:i64=conn.query_row("SELECT count(*) FROM catalog.source_provenance p WHERE NOT EXISTS (SELECT 1 FROM catalog.sources s WHERE s.id=p.source_id AND s.robot_id=p.robot_id AND s.recording_id=p.recording_id)",[],|r|r.get(0))?;
    if invalid_provenance != 0 {
        return Err(invalid(
            "Provenance has conflicting source, robot or recording bindings",
        ));
    }
    if count as usize != sources.len() {
        return Err(invalid("Conflicting source provenance"));
    }
    let mut identities = BTreeSet::new();
    let mut run_recordings = BTreeMap::new();
    let mut paths = BTreeSet::new();
    for source in &sources {
        if source.retained.to_ascii_lowercase().ends_with(".hoot") && source.format != "hoot" {
            return Err(invalid(format!(
                "Missing Hoot provenance for {}",
                source.retained
            )));
        }
        if !robots.iter().any(|r| r.0 == source.robot)
            || !identities.insert((&source.robot, &source.hash, source.length))
        {
            return Err(invalid("Missing robot or duplicate source identity"));
        }
        let path = safe_file(&old, &source.retained, "originals")?;
        let (length, hash) = digest(&path, None, c)?;
        if source.length < 0 || length != source.length as u64 || hash != source.hash {
            return Err(invalid(format!(
                "Original log hash or length does not match: {}",
                path.display()
            )));
        }
        if source.format == "hoot" {
            let relative = hoot_relative(source)?;
            if let Some(run) = &source.run {
                if run.is_empty() {
                    return Err(invalid("Empty Hoot run"));
                }
                let key = (&source.robot, run);
                if run_recordings
                    .insert(key, &source.recording)
                    .is_some_and(|r| r != &source.recording)
                {
                    return Err(invalid("Conflicting Hoot run recording"));
                }
                if !paths.insert((&source.robot, run, relative.to_ascii_lowercase())) {
                    return Err(invalid("Conflicting Hoot run path"));
                }
            }
        } else if source.format != "wpilog" {
            return Err(invalid("Unknown source format"));
        }
    }
    drop(conn);
    let destination = if replacement.exists() {
        normalize(std::fs::canonicalize(replacement)?)
    } else {
        let parent = replacement
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        normalize(std::fs::canonicalize(parent)?).join(
            replacement
                .file_name()
                .ok_or_else(|| invalid("Replacement requires a directory name"))?,
        )
    };
    if destination == old || destination.starts_with(&old) || old.starts_with(&destination) {
        return Err(invalid("Replacement must be separate from the old library"));
    }
    let dest = Library::open(&destination)?;
    dest.initialize(c)?;
    let mut robot_map = BTreeMap::new();
    for (old_id, name, season, team) in robots {
        let existing = dest.discover("robots", None, c)?;
        let matches = existing
            .rows
            .iter()
            .filter(|r| r[1] == name && r[2] == season && r[3] == serde_json::json!(team))
            .collect::<Vec<_>>();
        let robot = match matches.as_slice() {
            [] => dest.create_robot(&name, season, team, c)?,
            [row] => row[0]
                .as_str()
                .ok_or_else(|| invalid("Invalid robot ID"))?
                .to_owned(),
            _ => return Err(invalid("Ambiguous replacement robot")),
        };
        if robot_map.values().any(|id| id == &robot) {
            return Err(invalid("Old robots have ambiguous names, team and season"));
        }
        robot_map.insert(old_id, robot);
    }
    let inputs = dest.root.with_file_name(format!(
        "{}-inputs",
        dest.root.file_name().unwrap().to_string_lossy()
    ));
    std::fs::create_dir_all(&inputs)?;
    regular(&inputs, true)?;
    let mut runs: BTreeMap<(String, String, bool), Vec<PathBuf>> = BTreeMap::new();
    for source in &sources {
        c.check()?;
        let retained = safe_file(&old, &source.retained, "originals")?;
        let robot = &robot_map[&source.robot];
        if source.format == "wpilog" {
            let directory = inputs.join(&source.hash);
            std::fs::create_dir_all(&directory)?;
            regular(&directory, true)?;
            let name = source
                .original
                .rsplit(['/', '\\'])
                .next()
                .filter(|n| !n.is_empty())
                .ok_or_else(|| invalid("Missing original log filename"))?;
            safe_relative(name)?;
            let input = directory.join(name);
            reconstruct(&retained, &input, (source.length as u64, &source.hash), c)?;
            dest.import_with_options(
                &input,
                robot,
                ImportOptions {
                    allow_additional_robot: true,
                },
                c,
            )?;
        } else {
            let group = source.run.clone().unwrap_or_else(|| source.hash.clone());
            // Stable across retries, without persisting a recovery checkpoint.
            use sha2::{Digest, Sha256};
            let key = format!(
                "{:x}",
                Sha256::digest(format!("{}\0{group}", source.robot).as_bytes())
            );
            let run = inputs.join(key);
            let relative = hoot_relative(source)?;
            let path = run.join(relative.replace('\\', "/"));
            let mut parent = inputs.clone();
            for part in path
                .parent()
                .unwrap()
                .strip_prefix(&inputs)
                .unwrap()
                .components()
            {
                parent.push(part);
                std::fs::create_dir_all(&parent)?;
                regular(&parent, true)?;
            }
            reconstruct(&retained, &path, (source.length as u64, &source.hash), c)?;
            runs.entry((
                robot.clone(),
                run.to_string_lossy().into_owned(),
                source.run.is_some(),
            ))
            .or_default()
            .push(path);
        }
    }
    for ((robot, run, grouped), files) in runs {
        let outcome = dest.import_selection_with_progress(
            &files,
            &robot,
            ImportOptions {
                allow_additional_robot: true,
            },
            &ImportSelection {
                destination: ImportDestination::CreateSession {
                    label: "Recovered run".into(),
                },
                run_directory: grouped.then(|| run.into()),
            },
            c,
            |_, _| Ok(()),
        )?;
        if !outcome.complete {
            return Err(invalid(format!(
                "Hoot recovery failed: {}",
                serde_json::to_string(&outcome).map_err(invalid)?
            )));
        }
    }
    let conn = attach(&dest.root)?;
    let actual: i64 = conn.query_row("SELECT count(*) FROM catalog.sources", [], |r| r.get(0))?;
    if actual != count {
        return Err(invalid("Replacement source coverage differs"));
    }
    let mut observations = 0;
    for source in &sources {
        let robot = &robot_map[&source.robot];
        let (source_id,stored):(String,i64)=conn.query_row("SELECT id,observations FROM catalog.sources WHERE robot_id=? AND sha256=? AND byte_length=?",duckdb::params![robot,source.hash,source.length],|r|Ok((r.get(0)?,r.get(1)?)))?;
        let rows: i64 = conn.query_row(
            &format!(
                "SELECT count(*) FROM telemetry.robot_{} WHERE source_id=?",
                robot
            ),
            [source_id],
            |r| r.get(0),
        )?;
        if stored != source.observations || rows != stored {
            return Err(invalid("Recovered per-source observation count differs"));
        }
        observations += stored;
    }

    Ok(RecoveryOutcome {
        sources: sources.len(),
        observations,
        replacement: dest.root,
    })
}

fn safe_relative(path: &str) -> Result<()> {
    if path.is_empty()
        || path
            .split(['/', '\\'])
            .any(|p| p.is_empty() || p == "." || p == ".." || p.contains(':'))
        || Path::new(path).is_absolute()
    {
        return Err(invalid("Unsafe Hoot relative path"));
    }
    Ok(())
}

/// Call only after rebuild verification and after closing application handles.
pub fn cutover(old: &Path, replacement: &Path) -> Result<PathBuf> {
    let old = normalize(std::fs::canonicalize(old)?);
    let replacement = normalize(std::fs::canonicalize(replacement)?);
    if old.parent() != replacement.parent() || old == replacement {
        return Err(invalid("Cutover directories must be distinct siblings"));
    }
    let archive = old.with_file_name(format!(
        "{}-archive-{}",
        old.file_name().unwrap().to_string_lossy(),
        id()
    ));
    relocate(&replacement, &replacement, &old)?;
    if let Err(error) = std::fs::rename(&old, &archive) {
        relocate(&replacement, &old, &replacement)?;
        return Err(error.into());
    }
    if let Err(error) = relocate(&archive, &old, &archive) {
        std::fs::rename(&archive, &old)?;
        relocate(&replacement, &old, &replacement)?;
        return Err(error);
    }
    if let Err(error) = std::fs::rename(&replacement, &old) {
        relocate(&archive, &archive, &old)?;
        if let Err(rollback) = std::fs::rename(&archive, &old) {
            return Err(invalid(format!(
                "Cutover failed: {error}; rollback failed: {rollback}; original preserved at {}",
                archive.display()
            )));
        }
        relocate(&replacement, &old, &replacement)?;
        return Err(error.into());
    }
    Ok(archive)
}

// Relocate only engine paths under the previous data root; telemetry and originals stay unchanged.
fn relocate(catalog: &Path, from: &Path, to: &Path) -> Result<()> {
    let sqlite = rusqlite::Connection::open(catalog.join("catalog.sqlite")).map_err(invalid)?;
    let old = format!(
        "{}/",
        from.join("data").to_string_lossy().replace('\\', "/")
    );
    let new = format!("{}/", to.join("data").to_string_lossy().replace('\\', "/"));
    sqlite.execute_batch("BEGIN IMMEDIATE").map_err(invalid)?;
    for table in [
        "ducklake_schema",
        "ducklake_table",
        "ducklake_data_file",
        "ducklake_delete_file",
    ] {
        let paths=sqlite.prepare(&format!("SELECT rowid,path FROM {table} WHERE path_is_relative IS NULL OR path_is_relative<>1")).map_err(invalid)?
            .query_map([],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?))).map_err(invalid)?
            .collect::<std::result::Result<Vec<_>,_>>().map_err(invalid)?;
        for (row, path) in paths {
            let suffix = path
                .strip_prefix(&old)
                .ok_or_else(|| invalid("Rebuilt data path escapes replacement"))?;
            sqlite
                .execute(
                    &format!("UPDATE {table} SET path=? WHERE rowid=?"),
                    rusqlite::params![format!("{new}{suffix}"), row],
                )
                .map_err(invalid)?;
        }
    }
    let changed = sqlite
        .execute(
            "UPDATE ducklake_metadata SET value=? WHERE key='data_path'",
            [new],
        )
        .map_err(invalid)?;
    if changed != 1 {
        return Err(invalid("Missing replacement data path"));
    }
    sqlite
        .execute_batch("COMMIT; PRAGMA wal_checkpoint(TRUNCATE)")
        .map_err(invalid)?;
    Ok(())
}
