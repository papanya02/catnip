use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use zeroize::Zeroizing;

/// Decrypted in-memory vault contents. Never persist this structure without
/// passing it through the authenticated encryption module.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct VaultData {
    pub entries: BTreeMap<String, Entry>,
}

/// A named secret. Its value is zeroized when the entry is dropped.
/// Intentionally does not implement Debug: formatting a vault must not print secrets.
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Entry {
    pub value: Zeroizing<String>,
}

impl VaultData {
    pub fn insert(&mut self, name: String, value: String) -> Option<Entry> {
        self.entries.insert(name, Entry { value: Zeroizing::new(value) })
    }

    pub fn get(&self, name: &str) -> Option<&Entry> {
        self.entries.get(name)
    }

    pub fn remove(&mut self, name: &str) -> Option<Entry> {
        self.entries.remove(name)
    }
}
