//! A JSON tree that keeps every number's text, for reading the mod's generated data as the game's codecs read it
//! (`Float.parseFloat` of the number's text, no rounding through `f64`).
//!
//! Parsed with `serde_json`'s `raw_value` feature (each value's exact text), which Horizon enables as well, so the
//! core changes no `serde_json` behaviour in the game build (`arbitrary_precision` would have, for every crate).

use serde_json::value::RawValue;
use std::collections::BTreeMap;

/// A JSON value; numbers as their source text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    /// The number's text exactly as written.
    Number(String),
    String(String),
    Array(Vec<Json>),
    /// Members in key order (the data never repeats a key).
    Object(BTreeMap<String, Json>),
}

impl Json {
    /// Parses a JSON document.
    pub fn parse(text: &str) -> Result<Json, String> {
        let raw: &RawValue = serde_json::from_str(text).map_err(|e| e.to_string())?;
        Self::of_raw(raw)
    }

    fn of_raw(raw: &RawValue) -> Result<Json, String> {
        let text = raw.get().trim();
        Ok(match text.as_bytes().first() {
            Some(b'{') => {
                let members: BTreeMap<String, &RawValue> = serde_json::from_str(text).map_err(|e| e.to_string())?;
                let mut out = BTreeMap::new();
                for (k, v) in members {
                    out.insert(k, Self::of_raw(v)?);
                }
                Json::Object(out)
            }
            Some(b'[') => {
                let items: Vec<&RawValue> = serde_json::from_str(text).map_err(|e| e.to_string())?;
                Json::Array(items.into_iter().map(Self::of_raw).collect::<Result<_, _>>()?)
            }
            Some(b'"') => Json::String(serde_json::from_str(text).map_err(|e| e.to_string())?),
            Some(b't') | Some(b'f') => Json::Bool(serde_json::from_str(text).map_err(|e| e.to_string())?),
            Some(b'n') => Json::Null,
            Some(_) => Json::Number(text.to_owned()),
            None => return Err("empty JSON value".into()),
        })
    }

    /// The member `key` of an object.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(m) => m.get(key),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, Json>> {
        match self {
            Json::Object(m) => Some(m),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Array(a) => Some(a),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// The number's text.
    pub fn number_text(&self) -> Option<&str> {
        match self {
            Json::Number(t) => Some(t),
            _ => None,
        }
    }

    /// An integer number (no fraction or exponent).
    pub fn as_i64(&self) -> Option<i64> {
        self.number_text().and_then(|t| t.parse().ok())
    }

    /// `Float.parseFloat` of the number's text.
    pub fn as_f32(&self) -> Option<f32> {
        self.number_text().and_then(|t| t.parse().ok())
    }

    /// `Double.parseDouble` of the number's text.
    pub fn as_f64(&self) -> Option<f64> {
        self.number_text().and_then(|t| t.parse().ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_keep_their_text() {
        let j = Json::parse(r#" {"a": [1, 0.1, -2.5e-3, 0.30000001192092896], "b": {"c": "x\"y", "d": true, "e": null}} "#)
            .unwrap();
        let a = j.get("a").unwrap().as_array().unwrap();
        assert_eq!(a.iter().map(|v| v.number_text().unwrap()).collect::<Vec<_>>(), ["1", "0.1", "-2.5e-3", "0.30000001192092896"]);
        assert_eq!(a[0].as_i64(), Some(1));
        assert_eq!(a[1].as_i64(), None);
        assert_eq!(a[3].as_f32(), Some(0.3f32));
        assert_eq!(j.get("b").and_then(|b| b.get("c")).and_then(Json::as_str), Some("x\"y"));
        assert_eq!(j.get("b").and_then(|b| b.get("d")).and_then(Json::as_bool), Some(true));
        assert_eq!(j.get("b").and_then(|b| b.get("e")), Some(&Json::Null));
        assert!(Json::parse("{").is_err());
    }
}
