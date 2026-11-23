use super::*;
use storage::is_link;

#[derive(Debug, Default, Serialize)]
pub struct MaintenanceReport {
    pub retained_snapshots: u64,
    pub retained_derived_files: u64,
    pub retained_derived_bytes: u64,
    pub expired_snapshots: u64,
    pub removed_staging_files: u64,
    pub removed_derived_files: u64,
    pub reclaimed_bytes: u64,
    pub diagnostics: Vec<String>,
}

impl Library {
    /// Removes known unpublished staging only. External readers do not hold our locks.
    /// Errors carry committed progress in details; retrying is safe.
    pub fn maintain(&self, c: &Control) -> Result<MaintenanceReport> {
        let conn = self.connect(false, c)?;
        let _life = self.exclusive_lifecycle(c)?;
        let _writer = self.writer(c)?;
        let _interrupt = InterruptGuard::start(&conn, c)?;
        let mut report = MaintenanceReport::default();
        let result = (|| -> Result<()> {
            report.diagnostics.push("Snapshots and derived files are retained for external readers. Storage can grow without a bound; application locks and elapsed time cannot prove reader safety.".into());
            report.retained_snapshots =
                conn.query_row("SELECT count(*) FROM ducklake_snapshots('lake')", [], |r| {
                    r.get(0)
                })?;
            let data = self.root.join("data");
            if data.exists() {
                let mut pending = vec![(data, 0usize)];
                let mut entries = 0usize;
                while let Some((directory, depth)) = pending.pop() {
                    c.check()?;
                    if is_link(&std::fs::symlink_metadata(&directory)?) {
                        report.diagnostics.push(format!(
                            "Preserved linked data directory {}",
                            directory.display()
                        ));
                        continue;
                    }
                    for entry in std::fs::read_dir(directory)? {
                        c.check()?;
                        entries += 1;
                        if entries > 1_000_000 || depth > 128 {
                            return Err(Error::new(
                                "storage_limit",
                                "Retained storage inventory exceeded its entry or depth limit",
                            ));
                        }
                        let entry = entry?;
                        let metadata = std::fs::symlink_metadata(entry.path())?;
                        if is_link(&metadata) {
                            report.diagnostics.push(format!(
                                "Preserved linked data entry {}",
                                entry.path().display()
                            ));
                        } else if metadata.is_dir() {
                            pending.push((entry.path(), depth + 1));
                        } else if metadata.is_file() {
                            report.retained_derived_files += 1;
                            report.retained_derived_bytes = report
                                .retained_derived_bytes
                                .checked_add(metadata.len())
                                .ok_or_else(|| {
                                    Error::new("storage_limit", "Retained storage size overflow")
                                })?;
                        }
                    }
                }
            }
            let staging = self.root.join("staging");
            if staging.exists() {
                if is_link(&std::fs::symlink_metadata(&staging)?) {
                    report.diagnostics.push(format!(
                        "Preserved linked staging directory {}",
                        staging.display()
                    ));
                    return Ok(());
                }
                for entry in std::fs::read_dir(&staging)? {
                    c.check()?;
                    let entry = entry?;
                    let path = entry.path();
                    if !known_staging(&entry.file_name().to_string_lossy()) {
                        report.diagnostics.push(format!(
                            "Preserved unknown staging entry {}",
                            path.display()
                        ));
                        continue;
                    }
                    match safe_file(&staging, &path, false) {
                        Ok(bytes) => {
                            c.check()?;
                            std::fs::remove_file(&path)?;
                            report.removed_staging_files += 1;
                            report.reclaimed_bytes += bytes.unwrap_or(0);
                        }
                        Err(error) => report.diagnostics.push(error.message),
                    }
                }
            }
            c.check()
        })();
        if let Err(mut error) = result {
            if let Err(control_error) = c.check() {
                error = control_error;
            }
            error.message.push_str("; maintenance may have made partial progress. Current data and originals are preserved; retry safely.");
            error.details = Some(serde_json::json!({"partial_progress": report}));
            return Err(error);
        }
        Ok(report)
    }
}

fn known_staging(name: &str) -> bool {
    let Some(stem) = name
        .strip_suffix(".wpilog")
        .or_else(|| name.strip_suffix(".hoot"))
    else {
        return false;
    };
    stem.len() == 32
        && stem
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

// Inspect every component without following links, including the managed root.
fn safe_file(root: &Path, path: &Path, allow_missing: bool) -> Result<Option<u64>> {
    let refuse = || {
        Error::new(
            "unsafe_cleanup_path",
            format!(
                "Preserved unsafe or unknown cleanup target {} (expected regular file within {})",
                path.display(),
                root.display()
            ),
        )
    };
    let relative = path.strip_prefix(root).map_err(|_| refuse())?;
    if relative.as_os_str().is_empty() {
        return Err(refuse());
    }
    let metadata = std::fs::symlink_metadata(root)?;
    if is_link(&metadata) || !metadata.is_dir() {
        return Err(refuse());
    }
    let mut current = root.to_path_buf();
    let mut components = relative.components().peekable();
    while let Some(component) = components.next() {
        if !matches!(component, std::path::Component::Normal(_)) {
            return Err(refuse());
        }
        current.push(component);
        let metadata = match std::fs::symlink_metadata(&current) {
            Ok(metadata) => metadata,
            Err(error)
                if allow_missing
                    && components.peek().is_none()
                    && error.kind() == std::io::ErrorKind::NotFound =>
            {
                return Ok(None);
            }
            Err(error) => return Err(error.into()),
        };
        if is_link(&metadata) {
            return Err(refuse());
        }
        if components.peek().is_none() {
            return if metadata.is_file() {
                Ok(Some(metadata.len()))
            } else {
                Err(refuse())
            };
        }
        if !metadata.is_dir() {
            return Err(refuse());
        }
    }
    Err(refuse())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cleanup_paths_reject_traversal_directories_and_links() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("data");
        std::fs::create_dir(&root).unwrap();
        let outside = dir.path().join("outside");
        std::fs::create_dir(&outside).unwrap();
        std::fs::write(outside.join("keep"), b"keep").unwrap();
        assert!(safe_file(&root, &outside.join("keep"), true).is_err());
        assert!(safe_file(&root, &root.join("../outside/keep"), true).is_err());
        assert!(safe_file(&root, &root, true).is_err());
        let linked = root.join("linked");
        #[cfg(windows)]
        assert!(
            std::process::Command::new("cmd.exe")
                .args(["/C", "mklink", "/J"])
                .arg(&linked)
                .arg(&outside)
                .output()
                .unwrap()
                .status
                .success()
        );
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, &linked).unwrap();
        assert!(safe_file(&root, &linked.join("keep"), true).is_err());
        assert_eq!(std::fs::read(outside.join("keep")).unwrap(), b"keep");
        // Remove only the junction itself, leaving its target intact.
        #[cfg(windows)]
        std::fs::remove_dir(linked).unwrap();
    }
    #[test]
    fn staging_names_are_exact() {
        assert!(known_staging("0123456789abcdef0123456789abcdef.wpilog"));
        assert!(known_staging("0123456789abcdef0123456789abcdef.hoot"));
        for name in [
            "a.wpilog",
            "0123456789ABCDEF0123456789abcdef.hoot",
            "0123456789abcdef0123456789abcdef.wpilog.tmp",
        ] {
            assert!(!known_staging(name));
        }
    }
}

#[cfg(test)]
#[path = "../../tests/common/fixture.rs"]
mod fixture;

#[cfg(test)]
mod runtime_tests {
    use super::*;
    #[test]
    fn engine_scheduled_obsolete_files_are_retained() {
        let dir = tempfile::tempdir().unwrap();
        let l = Library::open(dir.path()).unwrap();
        let c = Control::default();
        let robot = l.create_robot("Test", 2026, None, &c).unwrap();
        let input = dir.path().join("input.wpilog");
        fixture::fixture(&input, false);
        let source = l.import(&input, &robot, &c).unwrap();
        {
            let conn = l.connect(false, &c).unwrap();
            conn.execute_batch("CALL ducklake_flush_inlined_data('lake')")
                .unwrap();
        }
        l.regenerate(&source.source_id, &c).unwrap();
        let sql = format!("SELECT * FROM lake.raw.robot_{robot} ORDER BY _hs_source_sequence");
        let before = l.query(&sql, query::Limits::default(), &c).unwrap().rows;
        let report = l.maintain(&c).unwrap();
        assert_eq!(report.removed_derived_files, 0, "{report:?}");
        assert_eq!(report.expired_snapshots, 0);
        assert_eq!(report.reclaimed_bytes, 0);
        assert!(report.retained_derived_files > 0);
        assert!(report.retained_derived_bytes > 0);
        assert!(report.retained_snapshots > 1);
        assert_eq!(
            l.query(&sql, query::Limits::default(), &c).unwrap().rows,
            before
        );
        assert_eq!(l.maintain(&c).unwrap().removed_derived_files, 0);
    }
    #[test]
    fn unsupported_and_malformed_schema_refuse_before_mutation() {
        for alteration in [
            "UPDATE catalog.library SET schema_version=99",
            "UPDATE catalog.library SET schema_version=NULL",
            "DELETE FROM catalog.library",
        ] {
            let dir = tempfile::tempdir().unwrap();
            let l = Library::open(dir.path()).unwrap();
            let c = Control::default();
            let robot = l.create_robot("Test", 2026, None, &c).unwrap();
            {
                l.connect(false, &c)
                    .unwrap()
                    .execute_batch(alteration)
                    .unwrap();
            }
            let catalog = std::fs::read(dir.path().join("catalog.sqlite")).unwrap();
            // A read-only SQLite WAL attachment may create an empty operational sidecar.
            let wal = std::fs::read(dir.path().join("catalog.sqlite-wal")).unwrap_or_default();
            let input = dir.path().join("input.wpilog");
            fixture::fixture(&input, false);
            let outside = tempfile::tempdir().unwrap();
            let errors = [
                l.initialize(&c).unwrap_err(),
                l.create_robot("No", 2026, None, &c).unwrap_err(),
                l.import(&input, &robot, &c).unwrap_err(),
                l.query(
                    "SELECT * FROM catalog.library",
                    query::Limits::default(),
                    &c,
                )
                .unwrap_err(),
                l.backup(outside.path().join("backup"), &c).unwrap_err(),
                l.maintain(&c).unwrap_err(),
            ];
            for error in errors {
                assert_eq!(error.code, "unsupported_schema", "{error}");
                assert_eq!(
                    error.details.as_ref().unwrap()["supported"],
                    serde_json::json!([storage::SCHEMA_VERSION])
                );
            }
            assert_eq!(
                std::fs::read(dir.path().join("catalog.sqlite")).unwrap(),
                catalog
            );
            assert_eq!(
                std::fs::read(dir.path().join("catalog.sqlite-wal")).unwrap_or_default(),
                wal
            );
            assert_eq!(
                std::fs::read_dir(dir.path().join("staging"))
                    .unwrap()
                    .count(),
                0
            );
            assert!(!outside.path().join("backup").exists());
        }
    }
}
