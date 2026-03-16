use std::collections::HashMap;

use node_identity::NodeId;
use serde::{Deserialize, Serialize};

use crate::prune::PrunePolicy;

/// The causal relationship between two vector clocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CausalOrder {
    /// All entries in self are <= other, with at least one strictly less.
    Before,
    /// All entries in other are <= self, with at least one strictly less.
    After,
    /// Neither clock dominates the other.
    Concurrent,
    /// Both clocks have identical entries.
    Equal,
}

/// An immutable vector clock keyed by [`NodeId`].
///
/// All operations return new instances without modifying the original.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorClock {
    entries: HashMap<NodeId, u64>,
}

// Serialize as Vec<(NodeId, u64)> so it works with all serde formats
// (JSON requires string keys, but NodeId is opaque bytes).
impl Serialize for VectorClock {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let pairs: Vec<(&NodeId, &u64)> = self.entries.iter().collect();
        pairs.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for VectorClock {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let pairs: Vec<(NodeId, u64)> = Vec::deserialize(deserializer)?;
        Ok(Self {
            entries: pairs.into_iter().collect(),
        })
    }
}

impl VectorClock {
    /// Create a new empty vector clock with no entries.
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }

    /// Increment the counter for the given node, returning a new clock.
    pub fn increment(&self, node_id: &NodeId) -> Self {
        let mut entries = self.entries.clone();
        let counter = entries.entry(node_id.clone()).or_insert(0);
        *counter += 1;
        Self { entries }
    }

    /// Merge two clocks by taking the element-wise maximum counter for each node.
    pub fn merge(&self, other: &Self) -> Self {
        let mut entries = self.entries.clone();
        for (node_id, &counter) in &other.entries {
            let entry = entries.entry(node_id.clone()).or_insert(0);
            *entry = (*entry).max(counter);
        }
        Self { entries }
    }

    /// Merge two clocks and apply a prune policy to the result.
    pub fn merge_with_prune(&self, other: &Self, policy: &PrunePolicy) -> Self {
        let merged = self.merge(other);
        policy.apply(merged)
    }

    /// Compare two clocks to determine their causal relationship.
    pub fn causal_order(&self, other: &Self) -> CausalOrder {
        let all_keys: std::collections::HashSet<&NodeId> =
            self.entries.keys().chain(other.entries.keys()).collect();

        let mut self_le_other = true; // all self[k] <= other[k]
        let mut other_le_self = true; // all other[k] <= self[k]

        for key in all_keys {
            let self_val = self.entries.get(key).copied().unwrap_or(0);
            let other_val = other.entries.get(key).copied().unwrap_or(0);

            if self_val > other_val {
                self_le_other = false;
            }
            if other_val > self_val {
                other_le_self = false;
            }
        }

        match (self_le_other, other_le_self) {
            (true, true) => CausalOrder::Equal,
            (true, false) => CausalOrder::Before,
            (false, true) => CausalOrder::After,
            (false, false) => CausalOrder::Concurrent,
        }
    }

    /// Returns the number of entries in this clock.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns true if this clock has no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the counter value for a given node, or 0 if not present.
    pub fn get(&self, node_id: &NodeId) -> u64 {
        self.entries.get(node_id).copied().unwrap_or(0)
    }

    /// Iterate over all (NodeId, counter) entries.
    pub fn iter(&self) -> impl Iterator<Item = (&NodeId, &u64)> {
        self.entries.iter()
    }

    /// Returns the internal entries map (used by prune policies).
    pub(crate) fn into_entries(self) -> HashMap<NodeId, u64> {
        self.entries
    }

    /// Construct from entries (used by prune policies).
    pub(crate) fn from_entries(entries: HashMap<NodeId, u64>) -> Self {
        Self { entries }
    }
}

impl Default for VectorClock {
    fn default() -> Self {
        Self::new()
    }
}
