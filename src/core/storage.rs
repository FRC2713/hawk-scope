use super::*;
use duckdb::{Connection, params};
use locking::Lock;
#[derive(Clone)]
pub struct Library {
    pub root: PathBuf,
}
impl Library {
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        std::fs::create_dir_all(root.as_ref())?;
        Ok(Self {
            root: normalize_path(std::fs::canonicalize(root)?),
        })
    }
    pub(crate) fn lifecycle(&self, c: &Control) -> Result<Lock> {
        Lock::acquire(&self.root, "lifecycle.lock", false, c)
    }
    pub(crate) fn writer(&self, c: &Control) -> Result<Lock> {
        Lock::acquire(&self.root, "writer.lock", true, c)
    }
    pub(crate) fn connect(&self, readonly: bool, c: &Control) -> Result<Connection> {
        c.check()?;
        let config = duckdb::Config::default().allow_unsigned_extensions()?;
        let conn = Connection::open_in_memory_with_flags(config)?;
        let watchdog = InterruptGuard::start(&conn, c)?;
        let result = (|| -> Result<()> {
            conn.execute_batch("SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; SET threads=4; SET memory_limit='2GB'; SET preserve_insertion_order=true; SET checkpoint_on_detach=DISABLED; PRAGMA disable_checkpoint_on_shutdown;")?;
            for name in ["sqlite_scanner", "ducklake"] {
                c.check()?;
                let p = runtime_dir()?.join(format!("{name}.duckdb_extension"));
                if !p.is_file() {
                    return Err(Error::new(
                        "runtime_missing",
                        format!(
                            "Missing packaged extension: {}. Run scripts/package-runtime.ps1",
                            p.display()
                        ),
                    ));
                }
                conn.execute_batch(&format!("LOAD {}", path_sql(&p)))?;
            }
            let catalog = self.root.join("catalog.sqlite");
            if readonly && !catalog.exists() {
                return Err(Error::new(
                    "missing_library",
                    "Create a robot to initialize this library",
                ));
            }
            c.check()?;
            conn.execute_batch(&format!(
                "ATTACH {} AS lake (DATA_PATH {}, AUTOMATIC_MIGRATION false{}); USE lake;",
                literal(&format!(
                    "ducklake:sqlite:{}",
                    catalog.to_string_lossy().replace('\\', "/")
                )),
                path_sql(&self.root.join("data")),
                if readonly { ", READ_ONLY" } else { "" }
            ))?;
            c.check()?;
            let sqlite_version: String = conn.query_row(
                "SELECT * FROM sqlite_query('__ducklake_metadata_lake', 'SELECT sqlite_version()')",
                [],
                |r| r.get(0),
            )?;
            if sqlite_version != "3.54.1" {
                return Err(Error::new(
                    "runtime_incompatible",
                    format!(
                        "Packaged SQLite must be 3.54.1 with the WAL-reset fix; found {sqlite_version}. Rebuild the packaged runtime."
                    ),
                ));
            }
            c.check()?;
            let wal: String = conn.query_row(
                "SELECT * FROM sqlite_query('__ducklake_metadata_lake', 'PRAGMA journal_mode')",
                [],
                |r| r.get(0),
            )?;
            if wal != "wal" {
                return Err(Error::new(
                    "runtime_incompatible",
                    format!("Catalog requires SQLite WAL mode; found {wal}"),
                ));
            }
            Ok(())
        })();
        drop(watchdog);
        c.check().and(result)?;
        Ok(conn)
    }
    pub fn initialize(&self, c: &Control) -> Result<()> {
        let _life = self.lifecycle(c)?;
        let _writer = self.writer(c)?;
        std::fs::create_dir_all(self.root.join("originals"))?;
        std::fs::create_dir_all(self.root.join("staging"))?;
        let sqlite = rusqlite::Connection::open(self.root.join("catalog.sqlite"))
            .map_err(|e| Error::new("sqlite", e))?;
        sqlite
            .pragma_update(None, "journal_mode", "wal")
            .map_err(|e| Error::new("sqlite", e))?;
        let mode: String = sqlite
            .pragma_query_value(None, "journal_mode", |r| r.get(0))
            .map_err(|e| Error::new("sqlite", e))?;
        if mode != "wal" {
            return Err(Error::new(
                "sqlite",
                "SQLite catalog did not enter WAL mode",
            ));
        }
        drop(sqlite);
        let conn = self.connect(false, c)?;
        conn.execute_batch("BEGIN; CREATE SCHEMA IF NOT EXISTS catalog; CREATE SCHEMA IF NOT EXISTS telemetry;
 CREATE TABLE IF NOT EXISTS catalog.library (id VARCHAR, schema_version INTEGER, modified_sequence BIGINT);
 CREATE TABLE IF NOT EXISTS catalog.robots (id VARCHAR, name VARCHAR, season INTEGER, team INTEGER, created_sequence BIGINT, revision BIGINT);
 CREATE TABLE IF NOT EXISTS catalog.sessions (id VARCHAR, robot_id VARCHAR, kind VARCHAR, event VARCHAR, match_number BIGINT, match_type BIGINT, name VARCHAR, modified_sequence BIGINT);
 CREATE TABLE IF NOT EXISTS catalog.recordings (id VARCHAR, session_id VARCHAR, clock VARCHAR, alignment VARCHAR);
 CREATE TABLE IF NOT EXISTS catalog.sources (id VARCHAR, robot_id VARCHAR, recording_id VARCHAR, sha256 VARCHAR, byte_length BIGINT, retained_path VARCHAR, original_path VARCHAR, decoder VARCHAR, format_version INTEGER, revision BIGINT, modified_sequence BIGINT, publication_token VARCHAR, observations BIGINT);
 CREATE TABLE IF NOT EXISTS catalog.fields (id VARCHAR, robot_id VARCHAR, source_id VARCHAR, entry_id BIGINT, lifecycle BIGINT, name VARCHAR, declared_type VARCHAR, column_name VARCHAR, metadata VARCHAR);
 CREATE TABLE IF NOT EXISTS catalog.source_provenance (source_id VARCHAR, robot_id VARCHAR, recording_id VARCHAR, format VARCHAR, run_directory VARCHAR, relative_path VARCHAR, bus VARCHAR, header_json VARCHAR, diagnostics_json VARCHAR);
 CREATE TABLE IF NOT EXISTS catalog.controls (source_id VARCHAR, record_sequence BIGINT, source_time_us BIGINT, payload BLOB);
 COMMIT;")?;
        let n: i64 = conn.query_row("SELECT count(*) FROM catalog.library", [], |r| r.get(0))?;
        if n == 0 {
            conn.execute("INSERT INTO catalog.library VALUES (?,1,0)", [id()])?;
        }
        Ok(())
    }
    pub fn create_robot(
        &self,
        name: &str,
        season: i32,
        team: Option<i32>,
        c: &Control,
    ) -> Result<String> {
        if name.trim().is_empty()
            || !(1900..=9999).contains(&season)
            || team.is_some_and(|x| x <= 0)
        {
            return Err(Error::new(
                "invalid_arguments",
                "Robot requires a name, season (1900–9999), and optional positive team",
            ));
        }
        self.initialize(c)?;
        let _life = self.lifecycle(c)?;
        let _writer = self.writer(c)?;
        c.check()?;
        let conn = self.connect(false, c)?;
        let robot = id();
        conn.execute_batch(
            "BEGIN; UPDATE catalog.library SET modified_sequence=modified_sequence+1;",
        )?;
        conn.execute(
            "INSERT INTO catalog.robots SELECT ?,?,?,?,modified_sequence,1 FROM catalog.library",
            params![robot, name.trim(), season, team],
        )?;
        conn.execute_batch(&format!("CREATE TABLE telemetry.robot_{robot} (source_id VARCHAR, source_sequence BIGINT, source_time_us BIGINT); COMMIT;"))?;
        Ok(robot)
    }
    pub fn runtime_info(&self, c: &Control) -> Result<serde_json::Value> {
        let _life = self.lifecycle(c)?;
        let conn = self.connect(true, c)?;
        let sqlite: String = conn.query_row(
            "SELECT * FROM sqlite_query('__ducklake_metadata_lake', 'SELECT sqlite_source_id()')",
            [],
            |r| r.get(0),
        )?;
        let duckdb: String = conn.query_row("SELECT version()", [], |r| r.get(0))?;
        let mut statement=conn.prepare("SELECT extension_name, extension_version FROM duckdb_extensions() WHERE loaded ORDER BY extension_name")?;
        let extensions = statement
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(
            serde_json::json!({"duckdb":duckdb,"sqlite_version":"3.54.1","sqlite_source_id":sqlite,"journal_mode":"wal","decoder":super::import::DECODER,"decoders":[super::import::DECODER,super::import::HOOT_DECODER],"extensions":extensions,"package":serde_json::from_slice::<serde_json::Value>(&std::fs::read(runtime_dir()?.join("manifest.json"))?).map_err(|e|Error::new("runtime_manifest",e))?}),
        )
    }
    pub fn discover(
        &self,
        kind: &str,
        robot: Option<&str>,
        c: &Control,
    ) -> Result<query::QueryResult> {
        if ![
            "robots",
            "sessions",
            "recordings",
            "sources",
            "fields",
            "source_provenance",
        ]
        .contains(&kind)
        {
            return Err(Error::new(
                "invalid_arguments",
                "Expected robots, sessions, recordings, sources, fields, or source_provenance",
            ));
        }
        if let Some(robot_id) = robot {
            let found = self.query(
                &format!(
                    "SELECT id FROM catalog.robots WHERE id={}",
                    literal(robot_id)
                ),
                query::Limits::default(),
                c,
            )?;
            if found.rows.is_empty() {
                return Err(Error::new(
                    "missing_entity",
                    "Robot does not exist; list catalog robots",
                ));
            }
        }
        let filter = if let Some(robot) = robot {
            if kind == "recordings" {
                return Err(Error::new(
                    "invalid_arguments",
                    "Recordings discovery has no robot filter",
                ));
            }
            format!(
                " WHERE {}={}",
                if kind == "robots" { "id" } else { "robot_id" },
                literal(robot)
            )
        } else {
            String::new()
        };
        let selection = if kind == "fields" {
            "SELECT f.*, c.data_type AS logical_type, 'memory.raw.robot_' || f.robot_id AS relation FROM catalog.fields f JOIN information_schema.columns c ON c.table_catalog='lake' AND c.table_schema='telemetry' AND c.table_name='robot_' || f.robot_id AND c.column_name=f.column_name".to_string()
        } else {
            format!("SELECT * FROM catalog.{kind}")
        };
        self.query(
            &format!(
                "{selection}{filter}{}",
                if kind == "robots" {
                    " ORDER BY created_sequence DESC"
                } else {
                    ""
                }
            ),
            query::Limits::default(),
            c,
        )
    }
}

fn normalize_path(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{unc}"))
    } else if let Some(local) = text.strip_prefix(r"\\?\") {
        PathBuf::from(local)
    } else {
        path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extended_paths_keep_absolute_unc_identity() {
        assert_eq!(
            normalize_path(PathBuf::from(r"\\?\UNC\server\share\catalog")),
            PathBuf::from(r"\\server\share\catalog")
        );
        assert_eq!(
            normalize_path(PathBuf::from(r"\\?\C:\catalog")),
            PathBuf::from(r"C:\catalog")
        );
        assert_eq!(
            normalize_path(PathBuf::from(r"\\server\share\catalog")),
            PathBuf::from(r"\\server\share\catalog")
        );
    }
}
