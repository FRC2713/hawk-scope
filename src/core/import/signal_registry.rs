use super::*;
use std::collections::HashSet;

pub(super) struct ResolvedColumns {
    pub names: Vec<String>,
    /// New typed columns with their readable name candidates, preferred first.
    pub added: Vec<(String, Vec<String>)>,
}

/// Length-delimited components preserve the exact decoder namespace, including punctuation.
pub(crate) fn identity(robot: &str, format: &str, bus: &str, device: &str, path: &str) -> String {
    let mut hash = Sha256::new();
    for part in [robot, format, bus, device, path] {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part.as_bytes());
    }
    format!("{:x}", hash.finalize())[..32].to_owned()
}

pub(super) fn resolve(
    conn: &duckdb::Connection,
    robot: &str,
    fields: &[Field],
    hoot: PreparedHoot<'_, '_>,
    control: &Control,
) -> Result<ResolvedColumns> {
    let format = if hoot.is_some() { "hoot" } else { "wpilog" };
    let mut keys = Vec::with_capacity(fields.len());
    for field in fields {
        let signal = hoot.and_then(|(_, report)| report.schema.get(field.entry));
        let bus = signal.map_or("", |s| s.bus.as_str());
        let device = signal.and_then(|s| s.device.as_deref()).unwrap_or("");
        keys.push((
            identity(robot, format, bus, device, &field.name),
            bus,
            device,
        ));
    }

    let mut known = HashSet::new();
    let mut typed = HashMap::new();
    let requested: HashSet<_> = keys.iter().map(|(key, _, _)| key).collect();
    let requested: Vec<_> = requested.into_iter().collect();
    for batch in requested.chunks(512) {
        control.check()?;
        let ids = batch
            .iter()
            .map(|key| literal(key))
            .collect::<Vec<_>>()
            .join(",");
        let mut query = conn.prepare(&format!("SELECT s.signal_id,c.sql_type,c.field_id,o.ordinal,f.column_name FROM catalog.recorded_signals s LEFT JOIN catalog.signal_columns c USING(signal_id) LEFT JOIN catalog.raw_columns o ON o.field_id=c.field_id AND o.robot_id=s.robot_id LEFT JOIN catalog.fields f ON f.id=c.field_id AND f.robot_id=s.robot_id WHERE s.robot_id=? AND s.signal_id IN ({ids})"))?;
        let mut rows = query.query([robot])?;
        while let Some(row) = rows.next()? {
            let key: String = row.get(0)?;
            known.insert(key.clone());
            let sql_type: Option<String> = row.get(1)?;
            let field: Option<String> = row.get(2)?;
            let ordinal: Option<i64> = row.get(3)?;
            let column: Option<String> = row.get(4)?;
            // A recorded signal always owns at least one typed column.
            let (Some(sql_type), Some(field)) = (sql_type, field) else {
                return Err(Error::new(
                    "invalid_catalog",
                    "Invalid recorded signal column",
                ));
            };
            if ordinal.is_none_or(|v| v < 0)
                || column.as_deref() != Some(&format!("f_{field}"))
                || typed.insert((key, sql_type), field).is_some()
            {
                return Err(Error::new(
                    "invalid_catalog",
                    "Invalid recorded signal column",
                ));
            }
        }
    }
    let names: Option<Vec<_>> = fields
        .iter()
        .zip(&keys)
        .map(|(field, (key, _, _))| {
            typed
                .get(&(key.clone(), field.sql_type.to_owned()))
                .map(|id| format!("f_{id}"))
        })
        .collect();
    if let Some(names) = names {
        return Ok(ResolvedColumns {
            names,
            added: Vec::new(),
        });
    }
    let mut ordinal: i64 = conn.query_row(
        "SELECT coalesce(max(ordinal),-1)+1 FROM catalog.raw_columns WHERE robot_id=?",
        [robot],
        |r| r.get(0),
    )?;
    let mut signals = conn.appender_to_catalog_and_db("recorded_signals", "lake", "catalog")?;
    let mut columns = conn.appender_to_catalog_and_db("signal_columns", "lake", "catalog")?;
    let mut ordering = conn.appender_to_catalog_and_db("raw_columns", "lake", "catalog")?;
    let mut names = Vec::with_capacity(fields.len());
    let mut added = Vec::new();
    for (field, (key, bus, device)) in fields.iter().zip(keys) {
        control.check()?;
        let first = known.insert(key.clone());
        if first {
            signals.append_row(params![robot, key, format, bus, device, field.name])?;
        }
        let entry = typed.entry((key.clone(), field.sql_type.to_owned()));
        let column = match entry {
            std::collections::hash_map::Entry::Occupied(existing) => existing.into_mut(),
            std::collections::hash_map::Entry::Vacant(vacant) => {
                columns.append_row(params![key, field.id, field.sql_type])?;
                ordering.append_row(params![field.id, robot, ordinal])?;
                ordinal += 1;
                let suffix =
                    (!first).then(|| field.sql_type.to_ascii_lowercase().replace("[]", "_list"));
                let candidates = name_candidates(bus, device, &field.name, suffix.as_deref());
                added.push((field.id.clone(), candidates));
                vacant.insert(field.id.clone())
            }
        };
        names.push(format!("f_{column}"));
    }
    signals.flush()?;
    columns.flush()?;
    ordering.flush()?;
    Ok(ResolvedColumns { names, added })
}

/// Readable names for a new typed column, preferred first. Devices on one bus
/// can decode to the same path, so the device-qualified name precedes the
/// numbered fallback. Later typed columns of a signal carry their SQL type.
fn name_candidates(bus: &str, device: &str, path: &str, sql_type: Option<&str>) -> Vec<String> {
    let mut candidates = match (bus, device) {
        ("", _) => vec![path.to_owned()],
        (bus, "") => vec![format!("{bus}_{path}")],
        (bus, device) => vec![format!("{bus}_{path}"), format!("{bus}_{device}_{path}")],
    };
    if let Some(sql_type) = sql_type {
        for name in &mut candidates {
            name.push('_');
            name.push_str(sql_type);
        }
    }
    candidates
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_bus_devices_fall_back_to_a_device_qualified_name() {
        assert_eq!(
            name_candidates("", "", "/Drive/Speed", None),
            ["/Drive/Speed"]
        );
        assert_eq!(name_candidates("rio", "", "voltage", None), ["rio_voltage"]);
        assert_eq!(
            name_candidates("rio", "TalonFX-3", "velocity", Some("bigint")),
            ["rio_velocity_bigint", "rio_TalonFX-3_velocity_bigint"]
        );
    }

    #[test]
    fn hoot_identifies_the_bus_and_device_even_with_the_same_decoded_name() {
        let key = |robot, bus, device| identity(robot, "hoot", bus, device, "device_3_velocity");
        assert_eq!(
            key("robot", "rio", "TalonFX-3"),
            key("robot", "rio", "TalonFX-3")
        );
        assert_ne!(
            key("robot", "rio", "TalonFX-3"),
            key("robot", "canivore", "TalonFX-3")
        );
        assert_ne!(
            key("robot", "rio", "TalonFX-3"),
            key("robot", "rio", "CANcoder-3")
        );
        assert_ne!(
            key("robot", "rio", "TalonFX-3"),
            key("other", "rio", "TalonFX-3")
        );
    }
}
