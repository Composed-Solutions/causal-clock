# causal-clock

Vector clock and causal envelope for the Composed Solutions platform. Provides causally-ordered event tracking across distributed capabilities.

Uses [`NodeId`](https://github.com/Composed-Solutions/node-identity) from the `node-identity` crate for strongly-typed node identifiers.

## Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
causal-clock = "0.1"
```

### Vector clock basics

```rust
use causal_clock::{CausalOrder, VectorClock};
use node_identity::{NodeDescriptor, NodeIdProvider, SelfSignedProvider};

let provider = SelfSignedProvider::new();
let node_a = provider.issue(&NodeDescriptor::new("accounting", "1")).unwrap();
let node_b = provider.issue(&NodeDescriptor::new("crm", "1")).unwrap();

let clock = VectorClock::new()
    .increment(&node_a)
    .increment(&node_a);

let other = VectorClock::new()
    .increment(&node_b);

// Merge takes element-wise max
let merged = clock.merge(&other);

// Compare causal ordering
assert_eq!(clock.causal_order(&merged), CausalOrder::Before);
```

### Causal envelopes

Wrap events with causality metadata for cross-capability communication:

```rust
use causal_clock::{CausalEnvelope, VectorClock};

// Sender creates an envelope (increments its clock automatically)
let (envelope, updated_clock) = CausalEnvelope::send(
    &sender_clock,
    &sender_id,
    "invoice.created",
    b"payload bytes".to_vec(),
);

// Receiver merges the envelope's clock with its own
let updated_receiver_clock = envelope.receive(&receiver_clock, &receiver_id);
```

### Merge-time pruning

Control clock growth with prune policies:

```rust
use causal_clock::PrunePolicy;

// Keep only the 10 highest-counter entries
let pruned = clock_a.merge_with_prune(&clock_b, &PrunePolicy::MaxEntries(10));

// Keep only specific nodes
let pruned = clock_a.merge_with_prune(&clock_b, &PrunePolicy::RetainNodes(keep_set));

// Drop entries below a counter threshold
let pruned = clock_a.merge_with_prune(&clock_b, &PrunePolicy::MinCounter(5));
```

## Serialization

All types implement serde `Serialize`/`Deserialize`. No wire format is prescribed — choose whatever fits your transport.

## License

MIT
