//! Explicit, additive publication recovery. Historical snapshots and files are retained.
use super::*;
use duckdb::Connection;

#[derive(Debug, Serialize)]
pub struct RecoveryOutcome {
    pub status: &'static str,
    pub metadata_version: i64,
    pub contract_version: i64,
    pub generator_version: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryPhase {
    BeforeCommit,
    AfterCommit,
}

fn robots(conn: &Connection) -> Result<Vec<String>> {
    Ok(conn
        .prepare("SELECT id FROM catalog.robots ORDER BY id")?
        .query_map([], |r| r.get(0))?
        .collect::<std::result::Result<_, _>>()?)
}

pub(crate) fn validate(conn: &Connection, c: &Control) -> Result<()> {
    storage::validate_raw_columns(conn)?;
    storage::validate_signal_registry(conn)?;
    publication::require(conn)?;
    for robot in robots(conn)? {
        publication::validate_robot(conn, &robot, c)?;
    }
    // Bind every recorded public dependency in this fresh connection.
    let relations = conn
        .prepare(
            "SELECT DISTINCT relation_name FROM catalog.published_columns ORDER BY relation_name",
        )?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    for relation in relations {
        c.check()?;
        conn.prepare(&format!("SELECT * FROM lake.{relation} LIMIT 0"))?
            .query([])?
            .next()?;
    }
    Ok(())
}

pub(crate) fn check_public_versions(conn: &Connection) -> Result<()> {
    let invalid: i64 = conn.query_row("SELECT count(*) FROM catalog.raw_publications WHERE contract_version IS DISTINCT FROM ? OR generator_version IS DISTINCT FROM ?", [publication::CONTRACT_VERSION, publication::GENERATOR_VERSION], |r| r.get(0))?;
    let owners: i64 = conn.query_row(
        "SELECT count(*) FROM catalog.discovery_publication",
        [],
        |r| r.get(0),
    )?;
    if invalid != 0 || owners != 1 {
        return Err(Error::new(
            "publication_incompatible",
            "Unsupported publication version or missing discovery ownership. Use a compatible application or restore a verified backup.",
        ));
    }
    // Missing or malformed discovery SQL is repairable; a readable newer contract is not.
    if let Ok((contract, generator, metadata)) = conn.query_row(
        "SELECT contract_version,generator_version,metadata_version FROM discovery.contract",
        [],
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
            ))
        },
    ) {
        if (contract, generator)
            != (
                publication::CONTRACT_VERSION,
                publication::GENERATOR_VERSION,
            )
            || metadata != storage::SCHEMA_VERSION
        {
            return Err(Error::new(
                "publication_incompatible",
                "Unsupported SQL contract or generator version. Use a compatible application.",
            ));
        }
    }
    Ok(())
}

pub(crate) fn reconstruct(conn: &Connection, c: &Control) -> Result<()> {
    check_public_versions(conn)?;
    conn.execute_batch("CREATE SCHEMA IF NOT EXISTS raw; CREATE SCHEMA IF NOT EXISTS epochs; CREATE SCHEMA IF NOT EXISTS observations; CREATE SCHEMA IF NOT EXISTS signals; CREATE SCHEMA IF NOT EXISTS discovery")?;
    publication::rebuild_discovery(conn)?;
    for robot in robots(conn)? {
        publication::rebuild_robot(conn, &robot, c)?;
    }
    validate(conn, c)
}

impl Library {
    pub fn repair_publication(&self, c: &Control) -> Result<RecoveryOutcome> {
        self.repair_publication_with_progress(c, |_| Ok(()))
    }
    /// Progress faults before commit roll back; after commit they trigger independent reconciliation.
    pub fn repair_publication_with_progress(
        &self,
        c: &Control,
        mut progress: impl FnMut(RecoveryPhase) -> Result<()>,
    ) -> Result<RecoveryOutcome> {
        let _life = self.lifecycle(c)?;
        let _writer = self.writer(c)?;
        let conn = self.connect(false, c)?;
        check_public_versions(&conn)?;
        let outcome = || RecoveryOutcome {
            status: "repaired",
            metadata_version: storage::SCHEMA_VERSION,
            contract_version: publication::CONTRACT_VERSION,
            generator_version: publication::GENERATOR_VERSION,
        };
        if validate(&conn, c).is_ok() {
            drop(conn);
            validate(&self.connect(true, c)?, c)?;
            return Ok(outcome());
        }
        let sequence: i64 =
            conn.query_row("SELECT modified_sequence FROM catalog.library", [], |r| {
                r.get(0)
            })?;
        conn.execute_batch("BEGIN")?;
        let interrupt = InterruptGuard::start(&conn, c)?;
        let prepared = (|| {
            reconstruct(&conn, c)?;
            conn.execute_batch("UPDATE catalog.library SET modified_sequence=modified_sequence+1")?;
            progress(RecoveryPhase::BeforeCommit)?;
            c.check()
        })();
        if let Err(error) = prepared {
            drop(interrupt);
            let _ = conn.execute_batch("ROLLBACK");
            return Err(error);
        }
        let commit = conn.execute_batch("COMMIT").map_err(Error::from);
        drop(interrupt);
        drop(conn);
        let commit = commit.and_then(|_| progress(RecoveryPhase::AfterCommit));
        self.reconcile_publication(sequence, commit)?;
        Ok(outcome())
    }

    fn reconcile_publication(&self, sequence: i64, commit: Result<()>) -> Result<()> {
        // Always reopen and validate the full generated and stored graph, even when COMMIT succeeded.
        let independent = Control::default();
        let reconciled = (|| {
            let fresh = self.connect(true, &independent)?;
            fresh.execute_batch("BEGIN")?;
            let state: (i64, i64) = fresh.query_row(
                "SELECT schema_version,modified_sequence FROM catalog.library",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            if state != (storage::SCHEMA_VERSION, sequence + 1) {
                return Err(Error::new(
                    "publication_failed",
                    "Publication did not commit. Retry the explicit repair.",
                ));
            }
            validate(&fresh, &independent)
        })();
        match reconciled {
            Ok(()) => Ok(()),
            Err(error) if commit.is_ok() => Err(error),
            Err(error) => Err(Error::new(
                "indeterminate",
                format!(
                    "Could not verify publication after uncertain commit: {error}. Retry repair."
                ),
            )),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repair_rolls_back_and_reconciles_uncertain_commit() {
        let root = tempfile::tempdir().unwrap();
        let library = Library::open(root.path()).unwrap();
        let c = Control::default();
        library.create_robot("Robot", 2026, None, &c).unwrap();
        let conn = library.connect(false, &c).unwrap();
        conn.execute_batch("DROP VIEW discovery.sources").unwrap();
        let before: i64 = conn
            .query_row("SELECT modified_sequence FROM catalog.library", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(
            library
                .repair_publication_with_progress(&c, |phase| {
                    if phase == RecoveryPhase::BeforeCommit {
                        Err(Error::new("injected", "precommit"))
                    } else {
                        Ok(())
                    }
                })
                .unwrap_err()
                .code,
            "injected"
        );
        assert_eq!(
            conn.query_row("SELECT modified_sequence FROM catalog.library", [], |r| r
                .get::<_, i64>(
                0
            ))
            .unwrap(),
            before
        );
        assert!(validate(&conn, &c).is_err());
        library
            .repair_publication_with_progress(&c, |phase| {
                if phase == RecoveryPhase::AfterCommit {
                    Err(Error::new("injected", "lost acknowledgement"))
                } else {
                    Ok(())
                }
            })
            .unwrap();
        validate(&conn, &c).unwrap();
        library.repair_publication(&c).unwrap();
        assert_eq!(
            conn.query_row("SELECT modified_sequence FROM catalog.library", [], |r| r
                .get::<_, i64>(
                0
            ))
            .unwrap(),
            before + 1
        );
    }

    #[test]
    fn fresh_validation_failure_refuses_success_and_retries() {
        let root = tempfile::tempdir().unwrap();
        let library = Library::open(root.path()).unwrap();
        let c = Control::default();
        library.create_robot("Robot", 2026, None, &c).unwrap();
        for uncertain in [false, true] {
            library
                .connect(false, &c)
                .unwrap()
                .execute_batch("DROP VIEW discovery.sources")
                .unwrap();
            let mut after_commit = 0;
            let error = library
                .repair_publication_with_progress(&c, |phase| {
                    if phase == RecoveryPhase::AfterCommit {
                        after_commit += 1;
                        // The publisher connection is closed; damage the committed
                        // graph so independent fresh validation must refuse success.
                        library
                            .connect(false, &c)?
                            .execute_batch("DROP VIEW discovery.sources")?;
                        if uncertain {
                            return Err(Error::new("injected", "lost acknowledgement"));
                        }
                    }
                    Ok(())
                })
                .unwrap_err();
            assert_eq!(after_commit, 1);
            assert_eq!(
                error.code,
                if uncertain {
                    "indeterminate"
                } else {
                    "publication_incompatible"
                }
            );
            assert!(validate(&library.connect(true, &c).unwrap(), &c).is_err());
            library.repair_publication(&c).unwrap();
            validate(&library.connect(true, &c).unwrap(), &c).unwrap();
        }
    }

    #[test]
    fn failed_native_commit_without_publication_refuses_success_and_retries() {
        let root = tempfile::tempdir().unwrap();
        let library = Library::open(root.path()).unwrap();
        let c = Control::default();
        let robot = library.create_robot("Robot", 2026, None, &c).unwrap();
        library
            .connect(false, &c)
            .unwrap()
            .execute_batch("DROP VIEW discovery.sources")
            .unwrap();
        let conn = library.connect(false, &c).unwrap();
        let sequence: i64 = conn
            .query_row("SELECT modified_sequence FROM catalog.library", [], |r| {
                r.get(0)
            })
            .unwrap();
        conn.execute_batch("BEGIN").unwrap();
        reconstruct(&conn, &c).unwrap();
        conn.execute_batch(
            "UPDATE catalog.library SET modified_sequence=modified_sequence+1; ROLLBACK",
        )
        .unwrap();
        // Exercise a real native COMMIT error with no committed publication,
        // not an injected successful-commit acknowledgement error.
        let failed_commit = conn.execute_batch("COMMIT").map_err(Error::from);
        assert!(failed_commit.is_err());
        drop(conn);
        assert_eq!(
            library
                .reconcile_publication(sequence, failed_commit)
                .unwrap_err()
                .code,
            "indeterminate"
        );
        let fresh = library.connect(true, &c).unwrap();
        assert!(validate(&fresh, &c).is_err());
        assert_eq!(
            fresh
                .query_row("SELECT modified_sequence FROM catalog.library", [], |r| r
                    .get::<_, i64>(
                    0
                ))
                .unwrap(),
            sequence
        );
        assert_eq!(
            fresh
                .query_row("SELECT id FROM catalog.robots", [], |r| r
                    .get::<_, String>(0))
                .unwrap(),
            robot
        );
        drop(fresh);
        library.repair_publication(&c).unwrap();
        validate(&library.connect(true, &c).unwrap(), &c).unwrap();
    }

    #[test]
    fn repair_rejects_old_metadata_without_mutation() {
        for version in [1, 2, 3, 4, 5, 6, 7, 8, 10] {
            let root = tempfile::tempdir().unwrap();
            let library = Library::open(root.path()).unwrap();
            let c = Control::default();
            library.create_robot("Robot", 2026, None, &c).unwrap();
            let conn = library.connect(false, &c).unwrap();
            conn.execute_batch(&format!(
                "UPDATE catalog.library SET schema_version={version}"
            ))
            .unwrap();
            assert_eq!(
                library.repair_publication(&c).unwrap_err().code,
                "unsupported_schema"
            );
            assert_eq!(
                conn.query_row("SELECT schema_version FROM catalog.library", [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                version
            );
        }
    }

    #[test]
    fn repair_owned_damage_conflicts_and_unsupported_versions() {
        let root = tempfile::tempdir().unwrap();
        let library = Library::open(root.path()).unwrap();
        let c = Control::default();
        let robot = library.create_robot("Robot", 2026, None, &c).unwrap();
        let conn = library.connect(false, &c).unwrap();
        let _ = &robot;
        conn.execute_batch("DROP VIEW epochs.\"Robot\"; DROP VIEW discovery.sources; CREATE SCHEMA personal; CREATE VIEW personal.keep AS SELECT 42 AS value").unwrap();
        library.repair_publication(&c).unwrap();
        library.repair_publication(&c).unwrap();
        assert_eq!(
            conn.query_row("SELECT value FROM personal.keep", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            42
        );
        conn.execute_batch("DELETE FROM catalog.published_columns WHERE relation_name='observations.\"Robot\"'; CREATE OR REPLACE VIEW observations.robot AS SELECT 42 AS preserved").unwrap();
        assert_eq!(
            library.repair_publication(&c).unwrap_err().code,
            "publication_conflict"
        );
        assert_eq!(
            conn.query_row("SELECT preserved FROM observations.robot", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            42
        );
        let restore_schema = format!(
            "UPDATE catalog.library SET schema_version={}",
            storage::SCHEMA_VERSION
        );
        let restore_generator = format!(
            "UPDATE catalog.raw_publications SET generator_version={}",
            publication::GENERATOR_VERSION
        );
        for (damage, expected, restore) in [
            (
                "UPDATE catalog.library SET schema_version=9",
                "unsupported_schema",
                restore_schema.as_str(),
            ),
            (
                "UPDATE catalog.storage_layout SET version=99",
                "unsupported_layout",
                "UPDATE catalog.storage_layout SET version=1",
            ),
            (
                "UPDATE catalog.raw_publications SET generator_version=99",
                "publication_incompatible",
                restore_generator.as_str(),
            ),
        ] {
            conn.execute_batch(damage).unwrap();
            assert_eq!(library.repair_publication(&c).unwrap_err().code, expected);
            conn.execute_batch(restore).unwrap();
        }
    }
}
