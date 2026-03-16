use std::collections::HashSet;

use causal_clock::{CausalOrder, PrunePolicy, VectorClock};
use node_identity::{NodeDescriptor, NodeIdProvider, SelfSignedProvider};

fn provider() -> SelfSignedProvider {
    SelfSignedProvider::new()
}

#[test]
fn new_clock_is_empty() {
    let clock = VectorClock::new();
    assert!(clock.is_empty());
    assert_eq!(clock.len(), 0);
}

#[test]
fn first_increment() {
    let p = provider();
    let node = p.issue(&NodeDescriptor::new("a", "1")).unwrap();

    let clock = VectorClock::new().increment(&node);
    assert_eq!(clock.get(&node), 1);
    assert_eq!(clock.len(), 1);
}

#[test]
fn subsequent_increment() {
    let p = provider();
    let node = p.issue(&NodeDescriptor::new("a", "1")).unwrap();
    let other = p.issue(&NodeDescriptor::new("b", "1")).unwrap();

    let clock = VectorClock::new()
        .increment(&node)
        .increment(&node)
        .increment(&node)
        .increment(&other);

    let incremented = clock.increment(&node);
    assert_eq!(incremented.get(&node), 4);
    assert_eq!(incremented.get(&other), 1, "other entries unchanged");
}

#[test]
fn increment_immutability() {
    let p = provider();
    let node = p.issue(&NodeDescriptor::new("a", "1")).unwrap();

    let clock_a = VectorClock::new().increment(&node);
    let _clock_b = clock_a.increment(&node);
    assert_eq!(clock_a.get(&node), 1, "original must not be mutated");
}

#[test]
fn merge_disjoint() {
    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();
    let y = p.issue(&NodeDescriptor::new("y", "1")).unwrap();

    let a = VectorClock::new().increment(&x).increment(&x);
    let b = VectorClock::new().increment(&y).increment(&y).increment(&y);

    let merged = a.merge(&b);
    assert_eq!(merged.get(&x), 2);
    assert_eq!(merged.get(&y), 3);
}

#[test]
fn merge_overlapping() {
    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();
    let y = p.issue(&NodeDescriptor::new("y", "1")).unwrap();

    let a = VectorClock::new().increment(&x).increment(&x).increment(&y);
    let b = VectorClock::new().increment(&x).increment(&y).increment(&y).increment(&y);

    let merged = a.merge(&b);
    assert_eq!(merged.get(&x), 2);
    assert_eq!(merged.get(&y), 3);
}

#[test]
fn merge_with_empty() {
    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();

    let clock = VectorClock::new().increment(&x).increment(&x);
    let empty = VectorClock::new();

    assert_eq!(clock.merge(&empty), clock);
    assert_eq!(empty.merge(&clock), clock);
}

#[test]
fn compare_before() {
    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();
    let y = p.issue(&NodeDescriptor::new("y", "1")).unwrap();

    let a = VectorClock::new().increment(&x).increment(&y);
    let b = a.increment(&x);

    assert_eq!(a.causal_order(&b), CausalOrder::Before);
}

#[test]
fn compare_after() {
    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();
    let y = p.issue(&NodeDescriptor::new("y", "1")).unwrap();

    let a = VectorClock::new().increment(&x).increment(&x).increment(&y);
    let b = VectorClock::new().increment(&x).increment(&y);

    assert_eq!(a.causal_order(&b), CausalOrder::After);
}

#[test]
fn compare_concurrent() {
    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();
    let y = p.issue(&NodeDescriptor::new("y", "1")).unwrap();

    let a = VectorClock::new().increment(&x).increment(&x).increment(&y);
    let b = VectorClock::new().increment(&x).increment(&y).increment(&y);

    assert_eq!(a.causal_order(&b), CausalOrder::Concurrent);
}

#[test]
fn compare_equal() {
    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();

    let a = VectorClock::new().increment(&x).increment(&x);
    let b = VectorClock::new().increment(&x).increment(&x);

    assert_eq!(a.causal_order(&b), CausalOrder::Equal);
}

#[test]
fn serde_round_trip() {
    let p = provider();
    let a = p.issue(&NodeDescriptor::new("a", "1")).unwrap();
    let b = p.issue(&NodeDescriptor::new("b", "1")).unwrap();

    let clock = VectorClock::new()
        .increment(&a)
        .increment(&a)
        .increment(&b);

    let json = serde_json::to_string(&clock).unwrap();
    let deserialized: VectorClock = serde_json::from_str(&json).unwrap();
    assert_eq!(clock.causal_order(&deserialized), CausalOrder::Equal);
    assert_eq!(clock, deserialized);
}

#[test]
fn deserialize_invalid() {
    let result = serde_json::from_str::<VectorClock>("not json at all");
    assert!(result.is_err());
}

// --- Pruning tests ---

#[test]
fn prune_max_entries() {
    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();
    let y = p.issue(&NodeDescriptor::new("y", "1")).unwrap();
    let z = p.issue(&NodeDescriptor::new("z", "1")).unwrap();
    let w = p.issue(&NodeDescriptor::new("w", "1")).unwrap();

    // x:5, y:3, z:1
    let mut a = VectorClock::new();
    for _ in 0..5 { a = a.increment(&x); }
    for _ in 0..3 { a = a.increment(&y); }
    a = a.increment(&z);

    // w:2
    let mut b = VectorClock::new();
    for _ in 0..2 { b = b.increment(&w); }

    let merged = a.merge_with_prune(&b, &PrunePolicy::MaxEntries(3));
    assert_eq!(merged.len(), 3);
    assert_eq!(merged.get(&x), 5);
    assert_eq!(merged.get(&y), 3);
    assert_eq!(merged.get(&w), 2);
    assert_eq!(merged.get(&z), 0); // pruned
}

#[test]
fn prune_retain_nodes() {
    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();
    let y = p.issue(&NodeDescriptor::new("y", "1")).unwrap();
    let z = p.issue(&NodeDescriptor::new("z", "1")).unwrap();

    let mut a = VectorClock::new();
    for _ in 0..5 { a = a.increment(&x); }
    for _ in 0..3 { a = a.increment(&y); }

    let b = VectorClock::new().increment(&z);

    let keep: HashSet<_> = [x.clone(), z.clone()].into_iter().collect();
    let merged = a.merge_with_prune(&b, &PrunePolicy::RetainNodes(keep));
    assert_eq!(merged.get(&x), 5);
    assert_eq!(merged.get(&z), 1);
    assert_eq!(merged.get(&y), 0); // pruned
}

#[test]
fn prune_min_counter() {
    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();
    let y = p.issue(&NodeDescriptor::new("y", "1")).unwrap();
    let z = p.issue(&NodeDescriptor::new("z", "1")).unwrap();

    let mut a = VectorClock::new();
    for _ in 0..5 { a = a.increment(&x); }
    a = a.increment(&y);

    let mut b = VectorClock::new();
    for _ in 0..3 { b = b.increment(&z); }

    let merged = a.merge_with_prune(&b, &PrunePolicy::MinCounter(2));
    assert_eq!(merged.get(&x), 5);
    assert_eq!(merged.get(&z), 3);
    assert_eq!(merged.get(&y), 0); // counter 1 < threshold 2
}

#[test]
fn prune_custom() {
    use causal_clock::PruneFn;

    struct KeepAll;
    impl PruneFn for KeepAll {
        fn retain(&self, _node_id: &causal_clock::NodeId, _counter: u64) -> bool {
            true
        }
    }

    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();
    let y = p.issue(&NodeDescriptor::new("y", "1")).unwrap();

    let a = VectorClock::new().increment(&x);
    let b = VectorClock::new().increment(&y);

    let merged = a.merge_with_prune(&b, &PrunePolicy::Custom(Box::new(KeepAll)));
    assert_eq!(merged.len(), 2);
}

#[test]
fn merge_without_prune_retains_all() {
    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();
    let y = p.issue(&NodeDescriptor::new("y", "1")).unwrap();

    let a = VectorClock::new().increment(&x);
    let b = VectorClock::new().increment(&y);

    let merged = a.merge(&b);
    assert_eq!(merged.len(), 2);
    assert_eq!(merged.get(&x), 1);
    assert_eq!(merged.get(&y), 1);
}
