//! A single, bounded typed observation stream for imports and regeneration.
//!
//! Queue admission includes owned Value capacities and the concurrently built Arrow
//! arrays. Builders are allocated once at their final sizes; finished array buffer
//! capacities are checked before native conversion. Decoded values are released
//! before conversion. DuckDB's appender/engine and decoder input are separate.
use super::{Control, Error, Field, Result};
use duckdb::{
    arrow::{
        array::*,
        datatypes::{Field as ArrowField, Schema},
        record_batch::RecordBatch,
    },
    types::Value,
};
use std::sync::Arc;

const WRITER_BUDGET: usize = 64 * 1024 * 1024;
const MAX_ROWS: usize = 8192;
// Arrow buffer alignment, array/schema objects, and all builder bookkeeping.
const FIXED_RESERVE: usize = 32 * 1024;
const ROW_RESERVE: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Boolean,
    Bigint,
    Float,
    Double,
    Varchar,
    Blob,
    BooleanList,
    BigintList,
    FloatList,
    DoubleList,
    VarcharList,
}
impl Kind {
    const ALL: [Self; 11] = [
        Self::Boolean,
        Self::Bigint,
        Self::Float,
        Self::Double,
        Self::Varchar,
        Self::Blob,
        Self::BooleanList,
        Self::BigintList,
        Self::FloatList,
        Self::DoubleList,
        Self::VarcharList,
    ];
    fn from_sql(sql: &str) -> Result<Self> {
        Ok(match sql {
            "BOOLEAN" => Self::Boolean,
            "BIGINT" => Self::Bigint,
            "FLOAT" => Self::Float,
            "DOUBLE" => Self::Double,
            "VARCHAR" => Self::Varchar,
            "BLOB" => Self::Blob,
            "BOOLEAN[]" => Self::BooleanList,
            "BIGINT[]" => Self::BigintList,
            "FLOAT[]" => Self::FloatList,
            "DOUBLE[]" => Self::DoubleList,
            "VARCHAR[]" => Self::VarcharList,
            _ => return Err(Error::new("unsupported_type", sql)),
        })
    }
    fn name(self) -> &'static str {
        match self {
            Self::Boolean => "value_boolean",
            Self::Bigint => "value_bigint",
            Self::Float => "value_float",
            Self::Double => "value_double",
            Self::Varchar => "value_varchar",
            Self::Blob => "value_blob",
            Self::BooleanList => "value_boolean_list",
            Self::BigintList => "value_bigint_list",
            Self::FloatList => "value_float_list",
            Self::DoubleList => "value_double_list",
            Self::VarcharList => "value_varchar_list",
        }
    }
}
struct Observation {
    kind: Kind,
    field: usize,
    sequence: i64,
    time: i64,
    value: Value,
}
fn owned_bytes(value: &Value) -> usize {
    match value {
        Value::Text(v) => v.capacity(),
        Value::Blob(v) => v.capacity(),
        Value::List(v) => v
            .capacity()
            .saturating_mul(std::mem::size_of::<Value>())
            .saturating_add(v.iter().map(owned_bytes).sum::<usize>()),
        _ => 0,
    }
}
fn charge(value: &Value) -> usize {
    // One owned Value allocation and one exact-sized Arrow payload. Value-list
    // slots are larger than Arrow children/offsets/validity even for empty strings.
    ROW_RESERVE.saturating_add(owned_bytes(value).saturating_mul(2))
}
#[derive(Default, Debug)]
pub(crate) struct Metrics {
    pub batches: u64,
    pub peak_reserved_bytes: usize,
    pub peak_arrow_bytes: usize,
    pub oversized_observations: u64,
}
pub(super) struct Writer<'conn, 'fields> {
    appender: duckdb::Appender<'conn>,
    source: &'fields str,
    fields: &'fields [Field],
    rows: Vec<Observation>,
    reserved: usize,
    base_reserve: usize,
    budget: usize,
    max_rows: usize,
    pub metrics: Metrics,
}
impl<'conn, 'fields> Writer<'conn, 'fields> {
    pub fn new(
        conn: &'conn duckdb::Connection,
        table: &str,
        source: &'fields str,
        fields: &'fields [Field],
    ) -> Result<Self> {
        Self::with_limits(conn, table, source, fields, WRITER_BUDGET, MAX_ROWS)
    }
    fn with_limits(
        conn: &'conn duckdb::Connection,
        table: &str,
        source: &'fields str,
        fields: &'fields [Field],
        budget: usize,
        max_rows: usize,
    ) -> Result<Self> {
        if source.len() > 32 || fields.iter().any(|field| field.id.len() > 32) {
            return Err(Error::new(
                "invalid_catalog",
                "Observation identities exceed their fixed storage width",
            ));
        }
        for field in fields {
            Kind::from_sql(field.sql_type)?;
        }
        let base_reserve = FIXED_RESERVE + max_rows * std::mem::size_of::<Observation>();
        if budget <= base_reserve || max_rows == 0 {
            return Err(Error::new(
                "writer_budget",
                "Writer budget must hold batch metadata",
            ));
        }
        let mut columns = vec!["source_id", "field_id", "source_sequence", "source_time_us"];
        columns.extend(Kind::ALL.map(Kind::name));
        Ok(Self {
            appender: conn.appender_with_columns_to_catalog_and_db(
                table,
                "lake",
                "telemetry",
                &columns,
            )?,
            source,
            fields,
            rows: Vec::with_capacity(max_rows),
            reserved: base_reserve,
            base_reserve,
            budget,
            max_rows,
            metrics: Metrics::default(),
        })
    }
    /// Returns observations handed to the appender during this operation.
    pub fn push(
        &mut self,
        field: usize,
        sequence: i64,
        time: i64,
        value: Value,
        c: &Control,
    ) -> Result<u64> {
        c.check()?;
        let cost = charge(&value);
        let mut written = 0;
        // Leave half the available reservation for the next decoded value while
        // flushing the previous batch. That pending value is already writer-owned.
        let batch_limit = self.base_reserve + (self.budget - self.base_reserve) / 2;
        if !self.rows.is_empty()
            && (self.rows.len() == self.max_rows
                || self.reserved.saturating_add(cost) > batch_limit)
        {
            written += self.flush_with_pending(c, owned_bytes(&value))?;
        }
        let kind = Kind::from_sql(self.fields[field].sql_type)?;
        self.reserved = self.reserved.saturating_add(cost);
        self.metrics.peak_reserved_bytes = self.metrics.peak_reserved_bytes.max(self.reserved);
        self.rows.push(Observation {
            kind,
            field,
            sequence,
            time,
            value,
        });
        if self.reserved > self.budget {
            self.metrics.oversized_observations += 1;
        }
        if self.reserved > batch_limit {
            written += self.flush(c)?;
        }
        Ok(written)
    }
    pub fn flush(&mut self, c: &Control) -> Result<u64> {
        self.flush_with_pending(c, 0)
    }
    fn flush_with_pending(&mut self, c: &Control, pending_bytes: usize) -> Result<u64> {
        self.metrics.peak_reserved_bytes = self
            .metrics
            .peak_reserved_bytes
            .max(self.reserved.saturating_add(pending_bytes));
        if self.rows.is_empty() {
            return Ok(0);
        }
        c.check()?;
        let count = self.rows.len();
        let batch = make_batch(self.source, self.fields, &self.rows)?;
        let arrow_bytes = batch
            .columns()
            .iter()
            .map(|a| a.get_array_memory_size())
            .sum::<usize>();
        let queued_bytes = self.rows.capacity() * std::mem::size_of::<Observation>()
            + self
                .rows
                .iter()
                .map(|r| owned_bytes(&r.value))
                .sum::<usize>();
        // Runtime verification catches future changes in Arrow allocation behavior.
        let oversized =
            self.reserved > self.budget || pending_bytes > (self.budget - self.base_reserve) / 2;
        if !oversized
            && arrow_bytes
                .saturating_add(queued_bytes)
                .saturating_add(pending_bytes)
                .saturating_add(FIXED_RESERVE)
                > self.budget
        {
            return Err(Error::new(
                "writer_budget",
                "Arrow allocation exceeded the reserved writer budget",
            ));
        }
        self.metrics.peak_arrow_bytes = self.metrics.peak_arrow_bytes.max(arrow_bytes);
        self.rows.clear(); // release decoded allocations before native conversion
        self.reserved = self.base_reserve;
        c.check()?;
        self.appender.append_record_batch(batch)?;
        self.metrics.batches += 1;
        c.check()?;
        Ok(count as u64)
    }
    pub fn finish(&mut self, c: &Control) -> Result<u64> {
        let count = self.flush(c)?;
        c.check()?;
        self.appender.flush()?; // errors during Drop cannot report publication failure
        Ok(count)
    }
}
fn make_batch(source: &str, fields: &[Field], rows: &[Observation]) -> Result<RecordBatch> {
    let n = rows.len();
    let mut sources = StringBuilder::with_capacity(n, n * source.len());
    let mut ids =
        StringBuilder::with_capacity(n, rows.iter().map(|r| fields[r.field].id.len()).sum());
    let mut sequences = Int64Builder::with_capacity(n);
    let mut times = Int64Builder::with_capacity(n);
    for r in rows {
        sources.append_value(source);
        ids.append_value(&fields[r.field].id);
        sequences.append_value(r.sequence);
        times.append_value(r.time);
    }
    let mut columns: Vec<ArrayRef> = vec![
        Arc::new(sources.finish()),
        Arc::new(ids.finish()),
        Arc::new(sequences.finish()),
        Arc::new(times.finish()),
    ];
    for kind in Kind::ALL {
        columns.push(payload_array(kind, rows)?);
    }
    let names = ["source_id", "field_id", "source_sequence", "source_time_us"];
    let schema = Schema::new(
        columns
            .iter()
            .enumerate()
            .map(|(i, a)| {
                ArrowField::new(
                    if i < 4 {
                        names[i]
                    } else {
                        Kind::ALL[i - 4].name()
                    },
                    a.data_type().clone(),
                    i >= 4,
                )
            })
            .collect::<Vec<_>>(),
    );
    RecordBatch::try_new(Arc::new(schema), columns).map_err(|e| Error::new("arrow", e))
}
fn payload_array(kind: Kind, rows: &[Observation]) -> Result<ArrayRef> {
    let n = rows.len();
    let values = || rows.iter().map(|r| (r.kind == kind).then_some(&r.value));
    let mismatch = || {
        Error::new(
            "typed_value",
            format!("Decoded value does not match {}", kind.name()),
        )
    };
    let items = values()
        .map(|v| match v {
            Some(Value::List(v)) => v.len(),
            _ => 0,
        })
        .sum::<usize>();
    let bytes = values()
        .map(|v| match v {
            Some(Value::Text(v)) => v.len(),
            Some(Value::Blob(v)) => v.len(),
            Some(Value::List(v)) => v
                .iter()
                .map(|v| match v {
                    Value::Text(v) => v.len(),
                    _ => 0,
                })
                .sum(),
            _ => 0,
        })
        .sum::<usize>();
    macro_rules! primitive {
        ($builder:ident,$variant:ident) => {{
            let mut b = $builder::with_capacity(n);
            for v in values() {
                match v {
                    Some(Value::$variant(v)) => b.append_value(*v),
                    None => b.append_null(),
                    _ => return Err(mismatch()),
                }
            }
            Arc::new(b.finish()) as ArrayRef
        }};
    }
    macro_rules! list { ($builder:expr,$variant:ident,$deref:tt) => {{
        let mut b = ListBuilder::with_capacity($builder,n);
        for v in values() { match v {
            Some(Value::List(v))=>{for x in v { if let Value::$variant(x)=x {b.values().append_value($deref x);} else {return Err(mismatch());}} b.append(true);},
            None=>b.append(false),_=>return Err(mismatch())
        }}
        Arc::new(b.finish()) as ArrayRef
    }}; }
    Ok(match kind {
        Kind::Boolean => primitive!(BooleanBuilder, Boolean),
        Kind::Bigint => primitive!(Int64Builder, BigInt),
        Kind::Float => primitive!(Float32Builder, Float),
        Kind::Double => primitive!(Float64Builder, Double),
        Kind::Varchar => {
            let mut b = StringBuilder::with_capacity(n, bytes);
            for v in values() {
                match v {
                    Some(Value::Text(v)) => b.append_value(v),
                    None => b.append_null(),
                    _ => return Err(mismatch()),
                }
            }
            Arc::new(b.finish())
        }
        Kind::Blob => {
            let mut b = BinaryBuilder::with_capacity(n, bytes);
            for v in values() {
                match v {
                    Some(Value::Blob(v)) => b.append_value(v),
                    None => b.append_null(),
                    _ => return Err(mismatch()),
                }
            }
            Arc::new(b.finish())
        }
        Kind::BooleanList => list!(BooleanBuilder::with_capacity(items),Boolean, *),
        Kind::BigintList => list!(Int64Builder::with_capacity(items),BigInt, *),
        Kind::FloatList => list!(Float32Builder::with_capacity(items),Float, *),
        Kind::DoubleList => list!(Float64Builder::with_capacity(items),Double, *),
        Kind::VarcharList => list!(StringBuilder::with_capacity(items,bytes),Text, &),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn field(sql_type: &'static str) -> Field {
        Field {
            id: "11111111111111111111111111111111".into(),
            entry: 1,
            lifecycle: 0,
            name: "test".into(),
            declared: "string".into(),
            metadata: String::new(),
            sql_type,
        }
    }
    fn connection() -> duckdb::Connection {
        let conn = duckdb::Connection::open_in_memory().unwrap();
        conn.execute_batch("ATTACH ':memory:' AS lake; CREATE SCHEMA lake.telemetry;")
            .unwrap();
        let columns = Kind::ALL
            .iter()
            .zip([
                "BOOLEAN",
                "BIGINT",
                "FLOAT",
                "DOUBLE",
                "VARCHAR",
                "BLOB",
                "BOOLEAN[]",
                "BIGINT[]",
                "FLOAT[]",
                "DOUBLE[]",
                "VARCHAR[]",
            ])
            .map(|(k, t)| format!("{} {t}", k.name()))
            .collect::<Vec<_>>()
            .join(",");
        conn.execute_batch(&format!("CREATE TABLE lake.telemetry.test(source_id VARCHAR,field_id VARCHAR,source_sequence BIGINT,source_time_us BIGINT,{columns})")).unwrap();
        conn
    }
    #[test]
    fn byte_admission_flushes_and_records_single_oversize() {
        let conn = connection();
        let fields = [field("VARCHAR")];
        let c = Control::default();
        let budget = FIXED_RESERVE + 16384;
        let mut writer = Writer::with_limits(&conn, "test", "source", &fields, budget, 8).unwrap();
        let mut written = 0;
        for seq in 0..12 {
            written += writer
                .push(0, seq, seq, Value::Text("x".repeat(2500)), &c)
                .unwrap();
        }
        // Includes the next decoded string while the preceding Arrow batch is built.
        assert!(writer.metrics.peak_reserved_bytes <= budget);
        written += writer
            .push(0, 12, 12, Value::Text("z".repeat(32768)), &c)
            .unwrap();
        written += writer.finish(&c).unwrap();
        assert_eq!(written, 13);
        assert_eq!(writer.metrics.oversized_observations, 1);
        assert!(writer.metrics.batches > 3);
        drop(writer);
        let (count, bytes): (i64, i64) = conn
            .query_row(
                "SELECT count(*),sum(length(value_varchar)) FROM lake.telemetry.test",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((count, bytes), (13, 12 * 2500 + 32768));
    }
    #[test]
    fn accounting_uses_capacity_and_cancellation_does_not_append() {
        let mut value = String::with_capacity(8192);
        value.push('x');
        assert!(charge(&Value::Text(value)) >= 16384);
        let conn = connection();
        let fields = [field("BIGINT")];
        let c = Control::default();
        let mut writer =
            Writer::with_limits(&conn, "test", "source", &fields, WRITER_BUDGET, 2).unwrap();
        writer
            .push(0, 0, 0, Value::BigInt(9_007_199_254_740_993), &c)
            .unwrap();
        c.cancel();
        assert_eq!(writer.finish(&c).unwrap_err().code, "cancelled");
        drop(writer);
        let count: i64 = conn
            .query_row("SELECT count(*) FROM lake.telemetry.test", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }
    #[test]
    fn native_conversion_retains_float_bits_and_owned_lists() {
        let conn = connection();
        let fields = [
            field("FLOAT"),
            field("DOUBLE"),
            field("FLOAT[]"),
            field("DOUBLE[]"),
        ];
        let c = Control::default();
        let nan32 = f32::from_bits(0x7fc00123);
        let nan64 = f64::from_bits(0x7ff8000000000123);
        let values = [
            Value::Float(nan32),
            Value::Double(nan64),
            Value::List(vec![Value::Float(-0.0), Value::Float(nan32)]),
            Value::List(vec![Value::Double(-0.0), Value::Double(nan64)]),
        ];
        let mut writer = Writer::new(&conn, "test", "source", &fields).unwrap();
        for (index, value) in values.into_iter().enumerate() {
            writer.push(index, index as i64, 5, value, &c).unwrap();
        }
        writer.finish(&c).unwrap();
        drop(writer);
        let actual32: f32 = conn
            .query_row(
                "SELECT value_float FROM lake.telemetry.test WHERE source_sequence=0",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let actual64: f64 = conn
            .query_row(
                "SELECT value_double FROM lake.telemetry.test WHERE source_sequence=1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(actual32.to_bits(), nan32.to_bits());
        assert_eq!(actual64.to_bits(), nan64.to_bits());
        let floats: Value = conn
            .query_row(
                "SELECT value_float_list FROM lake.telemetry.test WHERE source_sequence=2",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let doubles: Value = conn
            .query_row(
                "SELECT value_double_list FROM lake.telemetry.test WHERE source_sequence=3",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let Value::List(floats) = floats else {
            panic!("Expected float list")
        };
        let Value::List(doubles) = doubles else {
            panic!("Expected double list")
        };
        assert!(matches!(floats[0],Value::Float(v) if v.to_bits()==(-0.0f32).to_bits()));
        assert!(matches!(floats[1],Value::Float(v) if v.to_bits()==nan32.to_bits()));
        assert!(matches!(doubles[0],Value::Double(v) if v.to_bits()==(-0.0f64).to_bits()));
        assert!(matches!(doubles[1],Value::Double(v) if v.to_bits()==nan64.to_bits()));
    }

    #[test]
    fn arrow_owned_arrays_keep_exact_values_after_decoded_rows_drop() {
        let cases = vec![
            ("BIGINT", Kind::Bigint, Value::BigInt(9_007_199_254_740_993)),
            ("FLOAT", Kind::Float, Value::Float(-0.0)),
            ("DOUBLE", Kind::Double, Value::Double(f64::INFINITY)),
            ("BLOB", Kind::Blob, Value::Blob(vec![0, 255, 8])),
            (
                "VARCHAR[]",
                Kind::VarcharList,
                Value::List(vec![
                    Value::Text("hello".into()),
                    Value::Text(String::new()),
                ]),
            ),
            ("BIGINT[]", Kind::BigintList, Value::List(vec![])),
        ];
        let fields = cases
            .iter()
            .map(|(sql, _, _)| field(sql))
            .collect::<Vec<_>>();
        let rows = cases
            .into_iter()
            .enumerate()
            .map(|(field, (_, kind, value))| Observation {
                kind,
                field,
                sequence: field as i64,
                time: 5,
                value,
            })
            .collect::<Vec<_>>();
        let batch = make_batch("source", &fields, &rows).unwrap();
        drop(rows);
        assert_eq!(batch.num_columns(), 15);
        assert_eq!(
            batch
                .column(5)
                .as_any()
                .downcast_ref::<Int64Array>()
                .unwrap()
                .value(0),
            9_007_199_254_740_993
        );
        assert_eq!(
            batch
                .column(6)
                .as_any()
                .downcast_ref::<Float32Array>()
                .unwrap()
                .value(1)
                .to_bits(),
            (-0.0f32).to_bits()
        );
        assert!(
            batch
                .column(7)
                .as_any()
                .downcast_ref::<Float64Array>()
                .unwrap()
                .value(2)
                .is_infinite()
        );
        assert_eq!(
            batch
                .column(9)
                .as_any()
                .downcast_ref::<BinaryArray>()
                .unwrap()
                .value(3),
            &[0, 255, 8]
        );
        let list = batch
            .column(14)
            .as_any()
            .downcast_ref::<ListArray>()
            .unwrap()
            .value(4);
        assert_eq!(
            list.as_any()
                .downcast_ref::<StringArray>()
                .unwrap()
                .value(0),
            "hello"
        );
        assert_eq!(
            batch
                .column(11)
                .as_any()
                .downcast_ref::<ListArray>()
                .unwrap()
                .value(5)
                .len(),
            0
        );
        for row in 0..batch.num_rows() {
            assert_eq!(
                batch.columns()[4..]
                    .iter()
                    .filter(|a| a.is_valid(row))
                    .count(),
                1
            );
        }
    }
}
