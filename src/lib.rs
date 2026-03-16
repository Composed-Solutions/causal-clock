mod clock;
mod envelope;
pub mod prune;

pub use clock::{CausalOrder, VectorClock};
pub use envelope::CausalEnvelope;
pub use prune::{PruneFn, PrunePolicy};

// Re-export NodeId for convenience so consumers don't need to depend on node-identity directly.
pub use node_identity::NodeId;
