use super::{Result, corpus::Kind};
use duckdb::{
    arrow::{
        array::*,
        datatypes::{DataType, Field},
    },
    types::Value,
};
use std::sync::Arc;
pub fn array(kind: Kind, values: &[Option<&Value>]) -> Result<ArrayRef> {
    macro_rules! primitive {
        ($array:ident,$variant:ident) => {
            Arc::new($array::from(
                values
                    .iter()
                    .map(|v| match v {
                        Some(Value::$variant(v)) => Some(*v),
                        None => None,
                        _ => panic!("unexpected typed value"),
                    })
                    .collect::<Vec<_>>(),
            )) as ArrayRef
        };
    }
    macro_rules! list {
        ($builder:ident,$variant:ident) => {{
            let mut b = ListBuilder::new($builder::new());
            for value in values {
                match value {
                    Some(Value::List(items)) => {
                        for v in items {
                            if let Value::$variant(v) = v {
                                b.values().append_value(*v);
                            } else {
                                return Err("list element type mismatch".into());
                            }
                        }
                        b.append(true);
                    }
                    None => b.append(false),
                    _ => return Err("list type mismatch".into()),
                }
            }
            Arc::new(b.finish()) as ArrayRef
        }};
    }
    Ok(match kind {
        Kind::Bool => primitive!(BooleanArray, Boolean),
        Kind::I64 => primitive!(Int64Array, BigInt),
        Kind::F32 => primitive!(Float32Array, Float),
        Kind::F64 => primitive!(Float64Array, Double),
        Kind::Str => Arc::new(StringArray::from(
            values
                .iter()
                .map(|v| match v {
                    Some(Value::Text(s)) => Some(s.as_str()),
                    None => None,
                    _ => panic!("string type"),
                })
                .collect::<Vec<_>>(),
        )),
        Kind::Blob => Arc::new(BinaryArray::from(
            values
                .iter()
                .map(|v| match v {
                    Some(Value::Blob(s)) => Some(s.as_slice()),
                    None => None,
                    _ => panic!("blob type"),
                })
                .collect::<Vec<_>>(),
        )),
        Kind::BoolList => list!(BooleanBuilder, Boolean),
        Kind::I64List => list!(Int64Builder, BigInt),
        Kind::F32List => list!(Float32Builder, Float),
        Kind::F64List => list!(Float64Builder, Double),
        Kind::StrList => {
            let mut b = ListBuilder::new(StringBuilder::new());
            for value in values {
                match value {
                    Some(Value::List(items)) => {
                        for v in items {
                            if let Value::Text(v) = v {
                                b.values().append_value(v);
                            } else {
                                return Err("string list element".into());
                            }
                        }
                        b.append(true);
                    }
                    None => b.append(false),
                    _ => return Err("string list type".into()),
                }
            }
            Arc::new(b.finish())
        }
    })
}
pub fn data_type(kind: Kind) -> DataType {
    match kind {
        Kind::Bool => DataType::Boolean,
        Kind::I64 => DataType::Int64,
        Kind::F32 => DataType::Float32,
        Kind::F64 => DataType::Float64,
        Kind::Str => DataType::Utf8,
        Kind::Blob => DataType::Binary,
        k => DataType::List(Arc::new(Field::new(
            "item",
            data_type(match k {
                Kind::BoolList => Kind::Bool,
                Kind::I64List => Kind::I64,
                Kind::F32List => Kind::F32,
                Kind::F64List => Kind::F64,
                Kind::StrList => Kind::Str,
                _ => unreachable!(),
            }),
            true,
        ))),
    }
}
