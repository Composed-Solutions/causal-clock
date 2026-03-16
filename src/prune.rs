use std::collections::HashSet;

use node_identity::NodeId;

use crate::clock::VectorClock;

/// A function that decides whether a clock entry should be retained.
///
/// Implement this trait to create custom prune policies.
pub trait PruneFn {
    /// Returns `true` if the entry should be kept, `false` to drop it.
    fn retain(&self, node_id: &NodeId, counter: u64) -> bool;
}

/// Policy for pruning vector clock entries after a merge.
pub enum PrunePolicy {
    /// Keep only the `n` entries with the highest counters.
    MaxEntries(usize),
    /// Keep only entries whose `NodeId` is in the given set.
    RetainNodes(HashSet<NodeId>),
    /// Drop entries with counters below the threshold.
    MinCounter(u64),
    /// Apply a custom prune function.
    Custom(Box<dyn PruneFn>),
}

impl PrunePolicy {
    pub(crate) fn apply(&self, clock: VectorClock) -> VectorClock {
        let entries = clock.into_entries();
        let filtered = match self {
            PrunePolicy::MaxEntries(n) => {
                let mut sorted: Vec<_> = entries.into_iter().collect();
                sorted.sort_by(|a, b| b.1.cmp(&a.1));
                sorted.truncate(*n);
                sorted.into_iter().collect()
            }
            PrunePolicy::RetainNodes(keep) => entries
                .into_iter()
                .filter(|(id, _)| keep.contains(id))
                .collect(),
            PrunePolicy::MinCounter(threshold) => entries
                .into_iter()
                .filter(|(_, counter)| *counter >= *threshold)
                .collect(),
            PrunePolicy::Custom(f) => entries
                .into_iter()
                .filter(|(id, counter)| f.retain(id, *counter))
                .collect(),
        };
        VectorClock::from_entries(filtered)
    }
}
