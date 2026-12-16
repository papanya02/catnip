use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use zeroize::Zeroizing;

/// Decrypted in-memory vault contents. This structure is never written to disk
/// directly; it is serialized and encrypted by the crypto module.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct VaultData {
    pub entries: BTreeMap<String, Entry>,
}

/// A named secret. The value is zeroized when its owning entry is dropped.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Entry {
    pub value: Zeroizing<String>,
}

impl VaultData {
    pub fn insert(&mut self, name: String, value: String) -> Option<Entry> {
        self.entries.insert(
            name,
            Entry {
                value: Zeroizing::new(value),
            },
        )
    }

    pub fn get(&self, name: &str) -> Option<&Entry> {
        self.entries.get(name)
    }

    pub fn remove(&mut self, name: &str) -> Option<Entry> {
        self.entries.remove(name)
    }
}
