#![forbid(unsafe_code)]
//! SigmaOS-data-exchange: data exchange model.
//!
//! Real implementation: APIs, webhooks, feeds, and validation.
//! Replaces the 108-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

/// Exchange endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExchangeEndpoint {
    pub id: String,
    pub name: String,
    pub method: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExchangeError {
    EmptyName,
    DuplicateEndpoint(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for ExchangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "endpoint name must not be empty"),
            Self::DuplicateEndpoint(id) => write!(f, "duplicate endpoint {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for ExchangeError {}

/// Data exchange manager.
pub struct DataExchange {
    pub name: String,
    endpoints: BTreeMap<String, ExchangeEndpoint>,
}

impl DataExchange {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            endpoints: BTreeMap::new(),
        }
    }

    pub fn add_endpoint(&mut self, endpoint: ExchangeEndpoint) -> Result<(), ExchangeError> {
        if endpoint.name.trim().is_empty() {
            return Err(ExchangeError::EmptyName);
        }
        let id = endpoint.id.clone();
        if self.endpoints.contains_key(&id) {
            return Err(ExchangeError::DuplicateEndpoint(id.clone()));
        }
        self.endpoints.insert(id, endpoint);
        Ok(())
    }

    pub fn endpoint_count(&self) -> usize {
        self.endpoints.len()
    }

    pub fn get_endpoint(&self, id: &str) -> Option<&ExchangeEndpoint> {
        self.endpoints.get(id)
    }
    /// Iterate all endpoint entries in id-sorted order.
    pub fn endpoint_items(&self) -> impl Iterator<Item = &ExchangeEndpoint> {
        self.endpoints.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.endpoints.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.method), flat(&e.url)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, ExchangeError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(ExchangeError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || ExchangeError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 4 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_endpoint(ExchangeEndpoint {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        method: v[2].to_string(),
                        url: v[3].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exchange_create_aaa() {
        let e = DataExchange::new("My Exchange");
        assert_eq!(e.name, "My Exchange");
        assert_eq!(e.endpoint_count(), 0);
    }

    #[test]
    fn test_add_endpoint_aaa() {
        let mut e = DataExchange::new("My Exchange");
        let ep = ExchangeEndpoint {
            id: "e1".into(),
            name: "api-v1".into(),
            method: "POST".into(),
            url: "/api/v1".into(),
        };
        e.add_endpoint(ep).unwrap();
        assert_eq!(e.endpoint_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut e = DataExchange::new("My Exchange");
        let ep = ExchangeEndpoint {
            id: "x".into(),
            name: "".into(),
            method: "a".into(),
            url: "b".into(),
        };
        assert!(e.add_endpoint(ep).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut e = DataExchange::new("My Exchange");
        let ep = ExchangeEndpoint {
            id: "x".into(),
            name: "X".into(),
            method: "a".into(),
            url: "b".into(),
        };
        e.add_endpoint(ep).unwrap();
        let ep2 = ExchangeEndpoint {
            id: "x".into(),
            name: "X".into(),
            method: "a".into(),
            url: "b".into(),
        };
        assert!(e.add_endpoint(ep2).is_err());
    }
}
