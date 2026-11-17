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

fn version(conn: &Connection) -> Result<i64> {
    Ok(
        conn.query_row("SELECT schema_version FROM catalog.library", [], |r| {
            r.get(0)
        })?,
    )
}

fn robots(conn: &Connection) -> Result<Vec<String>> {
    Ok(conn
        .prepare("SELECT id FROM catalog.robots ORDER BY id")?
        .query_map([], |r| r.get(0))?
        .collect::<std::result::Result<_, _>>()?)
}

pub(crate) fn validate(conn: &Connection, c: &Control) -> Result<()> {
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
    let invalid: i64 = conn.query_row("SELECT count(*) FROM catalog.raw_publications WHERE contract_version IS DISTINCT FROM 2 OR generator_version IS DISTINCT FROM 2", [], |r| r.get(0))?;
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
        if (contract, generator) != (2, 2) || ![10, 11].contains(&metadata) {
            return Err(Error::new(
                "publication_incompatible",
                "Unsupported SQL contract or generator version. Use a compatible application.",
            ));
        }
    }
    Ok(())
}

pub(crate) fn reconstruct(conn: &Connection, c: &Control) -> Result<()> {
    let source = version(conn)?;
    if source == 5 {
        conn.execute_batch(knowledge::SCHEMA)?;
    }
    if source < 7 {
        conn.execute_batch(history::SCHEMA)?;
    }
    if source < 8 {
        conn.execute_batch(names::SCHEMA)?;
        conn.execute_batch("UPDATE catalog.library SET schema_version=8")?;
        names::publish(conn, c)?;
    }
    if source < 10 {
        // No old publication record can authorize taking over an occupied discovery name.
        let occupied: i64 = conn.query_row("SELECT count(*) FROM information_schema.tables WHERE table_catalog='lake' AND table_schema='discovery' AND lower(table_name) IN ('contract','identities','columns','signal_fields','publications','sessions','sources')", [], |r| r.get(0))?;
        if occupied != 0 {
            return Err(Error::new(
                "publication_conflict",
                "An unowned discovery relation already exists. Move it before upgrading.",
            ));
        }
        publication::initialize_schema(conn)?;
    } else {
        check_public_versions(conn)?;
        conn.execute_batch("CREATE SCHEMA IF NOT EXISTS raw; CREATE SCHEMA IF NOT EXISTS analytical; CREATE SCHEMA IF NOT EXISTS observations; CREATE SCHEMA IF NOT EXISTS signals; CREATE SCHEMA IF NOT EXISTS discovery")?;
    }
    conn.execute_batch("UPDATE catalog.library SET schema_version=11")?;
    publication::rebuild_discovery(conn)?;
    for robot in robots(conn)? {
        publication::publish(conn, &robot, c)?;
    }
    validate(conn, c)
}

impl Library {
    pub fn upgrade_publication(&self, c: &Control) -> Result<RecoveryOutcome> {
        self.recover_publication_with_progress(false, c, |_| Ok(()))
    }
    pub fn repair_publication(&self, c: &Control) -> Result<RecoveryOutcome> {
        self.recover_publication_with_progress(true, c, |_| Ok(()))
    }
    /// Progress faults before commit roll back; after commit they trigger independent reconciliation.
    pub fn recover_publication_with_progress(
        &self,
        repair: bool,
        c: &Control,
        mut progress: impl FnMut(RecoveryPhase) -> Result<()>,
    ) -> Result<RecoveryOutcome> {
        let _life = self.lifecycle(c)?;
        let _writer = self.writer(c)?;
        let conn = self.connect(false, c)?;
        let source = version(&conn)?;
        if repair && source < 10 {
            return Err(Error::new(
                "publication_incompatible",
                "This library has no owned publication. Run hawk-scope --library PATH upgrade.",
            ));
        }
        if source >= 10 {
            check_public_versions(&conn)?;
        }
        let status = if repair { "repaired" } else { "upgraded" };
        let outcome = || RecoveryOutcome {
            status,
            metadata_version: 11,
            contract_version: 2,
            generator_version: 2,
        };
        if source == 11 && validate(&conn, c).is_ok() {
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
            if state != (11, sequence + 1) {
                return Err(Error::new(
                    "publication_failed",
                    "Publication did not commit. Retry the explicit upgrade or repair.",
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
                    "Could not verify publication after uncertain commit: {error}. Retry upgrade or repair."
                ),
            )),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn legacy(library: &Library, version: i64, c: &Control) {
        let conn = library.connect(false, c).unwrap();
        if version < 10 {
            let views = conn.prepare("SELECT schema_name,view_name FROM duckdb_views() WHERE database_name='lake' AND schema_name IN ('discovery','observations','signals','raw','analytical')").unwrap().query_map([], |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?))).unwrap().collect::<std::result::Result<Vec<_>,_>>().unwrap();
            for (schema, name) in views {
                conn.execute_batch(&format!(
                    "DROP VIEW {schema}.{}",
                    names::quote_identifier(&name)
                ))
                .unwrap();
            }
            conn.execute_batch("DROP TABLE catalog.raw_publications; DROP TABLE catalog.published_columns; DROP TABLE catalog.discovery_publication").unwrap();
        }
        if version < 8 {
            conn.execute_batch("DROP TABLE catalog.name_bindings; DROP TABLE catalog.name_aliases; DROP TABLE catalog.signal_name_reservations").unwrap();
        }
        if version < 7 {
            conn.execute_batch("DROP TABLE catalog.history; DROP TABLE catalog.history_operations")
                .unwrap();
        }
        if version == 5 {
            conn.execute_batch(
                "DROP TABLE catalog.knowledge; DROP TABLE catalog.knowledge_operations",
            )
            .unwrap();
        }
        conn.execute_batch(&format!(
            "UPDATE catalog.library SET schema_version={version}"
        ))
        .unwrap();
    }

    #[test]
    fn supported_sources_rollback_retry_idempotence_and_archive4() {
        for source in [5, 6, 7, 8, 10] {
            let root = tempfile::tempdir().unwrap();
            let library = Library::open(root.path().join("library")).unwrap();
            let c = Control::default();
            let robot = library.create_robot("Robot", 2026, None, &c).unwrap();
            legacy(&library, source, &c);
            if source <= 8 {
                let archive = root.path().join("archive");
                library.backup(&archive, &c).unwrap();
                let path = archive.join("manifest.json");
                let mut manifest: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
                manifest["format_version"] = 4.into();
                manifest.as_object_mut().unwrap().remove("public_versions");
                std::fs::write(path, serde_json::to_vec(&manifest).unwrap()).unwrap();
                let restored = root.path().join("restored");
                Library::restore(&archive, &restored, &c).unwrap();
                validate(
                    &Library::open(restored).unwrap().connect(true, &c).unwrap(),
                    &c,
                )
                .unwrap();
            }
            let error = library
                .recover_publication_with_progress(false, &c, |phase| {
                    if phase == RecoveryPhase::BeforeCommit {
                        Err(Error::new("injected", "precommit fault"))
                    } else {
                        Ok(())
                    }
                })
                .unwrap_err();
            assert_eq!(error.code, "injected");
            assert_eq!(
                version(&library.connect(true, &c).unwrap()).unwrap(),
                source
            );
            library
                .recover_publication_with_progress(false, &c, |phase| {
                    if phase == RecoveryPhase::AfterCommit {
                        Err(Error::new("injected", "lost acknowledgement"))
                    } else {
                        Ok(())
                    }
                })
                .unwrap();
            let conn = library.connect(true, &c).unwrap();
            let before: (String, i64) = conn
                .query_row(
                    "SELECT id,modified_sequence FROM catalog.library",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .unwrap();
            assert_eq!(version(&conn).unwrap(), 11);
            assert!(
                ![5, 6, 7, 8, 10].contains(&version(&conn).unwrap()),
                "old writer schema gate rejects target"
            );
            assert_eq!(
                conn.query_row("SELECT id FROM catalog.robots", [], |r| r
                    .get::<_, String>(0))
                    .unwrap(),
                robot
            );
            drop(conn);
            library.upgrade_publication(&c).unwrap();
            assert_eq!(
                library
                    .connect(true, &c)
                    .unwrap()
                    .query_row(
                        "SELECT id,modified_sequence FROM catalog.library",
                        [],
                        |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
                    )
                    .unwrap(),
                before
            );
        }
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
                .recover_publication_with_progress(true, &c, |phase| {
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
        legacy(&library, 8, &c);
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
        assert_eq!(version(&fresh).unwrap(), 8);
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
        library.upgrade_publication(&c).unwrap();
        validate(&library.connect(true, &c).unwrap(), &c).unwrap();
    }

    #[test]
    fn legacy_upgrade_preserves_unowned_discovery_collision() {
        let root = tempfile::tempdir().unwrap();
        let library = Library::open(root.path()).unwrap();
        let c = Control::default();
        library.create_robot("Robot", 2026, None, &c).unwrap();
        legacy(&library, 8, &c);
        let conn = library.connect(false, &c).unwrap();
        conn.execute_batch("CREATE VIEW discovery.contract AS SELECT 42 AS preserved")
            .unwrap();
        assert_eq!(
            library.upgrade_publication(&c).unwrap_err().code,
            "publication_conflict"
        );
        assert_eq!(version(&conn).unwrap(), 8);
        assert_eq!(
            conn.query_row("SELECT preserved FROM discovery.contract", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            42
        );
    }

    #[test]
    fn repair_owned_damage_conflicts_and_unsupported_versions() {
        let root = tempfile::tempdir().unwrap();
        let library = Library::open(root.path()).unwrap();
        let c = Control::default();
        let robot = library.create_robot("Robot", 2026, None, &c).unwrap();
        let conn = library.connect(false, &c).unwrap();
        conn.execute_batch(&format!("DROP VIEW analytical.robot_{robot}; DROP VIEW discovery.sources; CREATE SCHEMA personal; CREATE VIEW personal.keep AS SELECT 42 AS value")).unwrap();
        library.repair_publication(&c).unwrap();
        library.repair_publication(&c).unwrap();
        assert_eq!(
            conn.query_row("SELECT value FROM personal.keep", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            42
        );
        conn.execute_batch("DELETE FROM catalog.published_columns WHERE relation_name='observations.\"robot\"'; CREATE OR REPLACE VIEW observations.robot AS SELECT 42 AS preserved").unwrap();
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
        for (damage, expected, restore) in [
            (
                "UPDATE catalog.library SET schema_version=9",
                "unsupported_schema",
                "UPDATE catalog.library SET schema_version=11",
            ),
            (
                "UPDATE catalog.storage_layout SET version=99",
                "unsupported_layout",
                "UPDATE catalog.storage_layout SET version=1",
            ),
            (
                "UPDATE catalog.raw_publications SET generator_version=99",
                "publication_incompatible",
                "UPDATE catalog.raw_publications SET generator_version=2",
            ),
        ] {
            conn.execute_batch(damage).unwrap();
            assert_eq!(library.upgrade_publication(&c).unwrap_err().code, expected);
            conn.execute_batch(restore).unwrap();
        }
    }
}
