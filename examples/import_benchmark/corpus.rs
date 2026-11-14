use super::Result;
use sha2::{Digest, Sha256};
pub fn field_id(index: usize) -> String {
    id("field", index)
}
pub fn source_id(index: usize) -> String {
    id("source", index)
}
fn id(kind: &str, index: usize) -> String {
    let digest = Sha256::digest(format!("hawk-benchmark-{kind}-{index}"));
    digest[..16].iter().map(|b| format!("{b:02x}")).collect()
}
use duckdb::types::Value;
use std::{collections::HashMap, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Bool,
    I64,
    F32,
    F64,
    Str,
    Blob,
    BoolList,
    I64List,
    F32List,
    F64List,
    StrList,
}
impl Kind {
    pub const ALL: [Self; 11] = [
        Self::Bool,
        Self::I64,
        Self::F32,
        Self::F64,
        Self::Str,
        Self::Blob,
        Self::BoolList,
        Self::I64List,
        Self::F32List,
        Self::F64List,
        Self::StrList,
    ];
    pub fn from_declared(s: &str) -> Self {
        match s {
            "boolean" => Self::Bool,
            "int64" => Self::I64,
            "float" => Self::F32,
            "double" => Self::F64,
            "string" | "json" => Self::Str,
            "boolean[]" => Self::BoolList,
            "int64[]" => Self::I64List,
            "float[]" => Self::F32List,
            "double[]" => Self::F64List,
            "string[]" => Self::StrList,
            _ => Self::Blob,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::I64 => "i64",
            Self::F32 => "f32",
            Self::F64 => "f64",
            Self::Str => "str",
            Self::Blob => "blob",
            Self::BoolList => "bool_list",
            Self::I64List => "i64_list",
            Self::F32List => "f32_list",
            Self::F64List => "f64_list",
            Self::StrList => "str_list",
        }
    }
    pub fn sql(self) -> &'static str {
        match self {
            Self::Bool => "BOOLEAN",
            Self::I64 => "BIGINT",
            Self::F32 => "FLOAT",
            Self::F64 => "DOUBLE",
            Self::Str => "VARCHAR",
            Self::Blob => "BLOB",
            Self::BoolList => "BOOLEAN[]",
            Self::I64List => "BIGINT[]",
            Self::F32List => "FLOAT[]",
            Self::F64List => "DOUBLE[]",
            Self::StrList => "VARCHAR[]",
        }
    }
}
pub struct Observation {
    pub field: usize,
    pub sequence: i64,
    pub time: i64,
    pub value: Value,
}
pub struct Corpus {
    pub fields: Vec<Kind>,
    pub observations: Vec<Observation>,
    pub bytes: usize,
}
pub fn decode(path: &Path) -> Result<Corpus> {
    let bytes = std::fs::read(path)?;
    let mut result = Corpus {
        fields: Vec::new(),
        observations: Vec::new(),
        bytes: bytes.len(),
    };
    if path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("hoot"))
    {
        let reader = hoot_reader::HootReader::with_options(
            &bytes,
            hoot_reader::DecodeOptions {
                tail_policy: hoot_reader::TailPolicy::Lenient,
                ..Default::default()
            },
        )?;
        let schema = reader.infer_schema()?;
        let mut ids = HashMap::new();
        for signal in schema.schema.signals() {
            ids.insert(signal.raw_id, result.fields.len());
            result
                .fields
                .push(Kind::from_declared(&signal.original_type));
        }
        for (sequence, update) in reader.updates(&schema.schema).enumerate() {
            let update = update?;
            use hoot_reader::SignalValue as H;
            let value = match update.value {
                H::Raw(v) => Value::Blob(v),
                H::Boolean(v) => Value::Boolean(v),
                H::Int64(v) => Value::BigInt(v),
                H::Float32(v) => Value::Float(v),
                H::Float64(v) => Value::Double(v),
                H::String(v) => Value::Text(v),
                H::BooleanArray(v) => Value::List(v.into_iter().map(Value::Boolean).collect()),
                H::Int64Array(v) => Value::List(v.into_iter().map(Value::BigInt).collect()),
                H::Float32Array(v) => Value::List(v.into_iter().map(Value::Float).collect()),
                H::Float64Array(v) => Value::List(v.into_iter().map(Value::Double).collect()),
                H::StringArray(v) => Value::List(v.into_iter().map(Value::Text).collect()),
            };
            result.observations.push(Observation {
                field: ids[&update.raw_id],
                sequence: sequence as i64,
                time: update.timestamp_us,
                value,
            });
        }
    } else {
        let reader = wpilog_polars::datalog::DataLogReader::new(&bytes);
        let mut active = HashMap::new();
        let mut declared = Vec::new();
        for record in reader.records()? {
            let record = record?;
            if record.is_start() {
                let start = record.get_start_data()?;
                active.insert(start.entry, result.fields.len());
                result.fields.push(Kind::from_declared(&start.type_name));
                declared.push(start.type_name);
            } else if record.is_finish() {
                active.remove(&record.get_finish_entry()?);
            } else if !record.is_control() {
                let field = *active.get(&record.entry).ok_or("inactive entry")?;
                result.observations.push(Observation {
                    field,
                    sequence: result.observations.len() as i64,
                    time: record.timestamp.try_into()?,
                    value: hawk_scope::core::import::decode_value(&record, &declared[field])?,
                });
            }
        }
    }
    if result.observations.is_empty() {
        return Err("empty observation corpus".into());
    }
    Ok(result)
}
pub fn exact(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Float(a), Value::Float(b)) => a.to_bits() == b.to_bits(),
        (Value::Double(a), Value::Double(b)) => a.to_bits() == b.to_bits(),
        (Value::List(a), Value::List(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| exact(a, b))
        }
        _ => a == b,
    }
}
pub fn value_bytes(v: &Value) -> usize {
    match v {
        Value::Text(v) => v.len() + 8,
        Value::Blob(v) => v.len() + 8,
        Value::List(v) => 8 + v.iter().map(value_bytes).sum::<usize>(),
        _ => 16,
    }
}
