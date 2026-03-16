use node_identity::NodeId;
use serde::{Deserialize, Serialize};

use crate::clock::{CausalOrder, VectorClock};

/// A causal envelope wrapping an event payload with causality metadata.
///
/// The payload is opaque bytes — the envelope does not inspect or modify it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CausalEnvelope {
    clock: VectorClock,
    source: NodeId,
    event_type: String,
    payload: Vec<u8>,
}

impl CausalEnvelope {
    /// Create a new causal envelope by incrementing the sender's clock.
    ///
    /// Returns the envelope and the updated sender clock.
    pub fn send(
        sender_clock: &VectorClock,
        sender_id: &NodeId,
        event_type: impl Into<String>,
        payload: Vec<u8>,
    ) -> (Self, VectorClock) {
        let new_clock = sender_clock.increment(sender_id);
        let envelope = Self {
            clock: new_clock.clone(),
            source: sender_id.clone(),
            event_type: event_type.into(),
            payload,
        };
        (envelope, new_clock)
    }

    /// Receive this envelope: merge its clock with the receiver's clock,
    /// then increment for the receiver's node.
    ///
    /// Returns the updated receiver clock.
    pub fn receive(&self, receiver_clock: &VectorClock, receiver_id: &NodeId) -> VectorClock {
        let merged = receiver_clock.merge(&self.clock);
        merged.increment(receiver_id)
    }

    /// Compare the causal ordering of two envelopes.
    pub fn causal_order(&self, other: &Self) -> CausalOrder {
        self.clock.causal_order(&other.clock)
    }

    /// The vector clock at the time this envelope was created.
    pub fn clock(&self) -> &VectorClock {
        &self.clock
    }

    /// The `NodeId` of the sender.
    pub fn source(&self) -> &NodeId {
        &self.source
    }

    /// The event type identifier.
    pub fn event_type(&self) -> &str {
        &self.event_type
    }

    /// The opaque payload bytes.
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }
}
