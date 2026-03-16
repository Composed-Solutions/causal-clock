use causal_clock::{CausalEnvelope, CausalOrder, VectorClock};
use node_identity::{NodeDescriptor, NodeIdProvider, SelfSignedProvider};

fn provider() -> SelfSignedProvider {
    SelfSignedProvider::new()
}

#[test]
fn envelope_fields() {
    let p = provider();
    let node = p.issue(&NodeDescriptor::new("accounting", "1")).unwrap();

    let clock = VectorClock::new();
    let payload = b"test payload".to_vec();
    let (envelope, _) = CausalEnvelope::send(&clock, &node, "invoice.created", payload.clone());

    assert_eq!(envelope.source(), &node);
    assert_eq!(envelope.event_type(), "invoice.created");
    assert_eq!(envelope.payload(), payload.as_slice());
}

#[test]
fn payload_is_opaque() {
    let p = provider();
    let node = p.issue(&NodeDescriptor::new("test", "1")).unwrap();

    let payload = vec![0x00, 0xFF, 0xDE, 0xAD];
    let (envelope, _) = CausalEnvelope::send(&VectorClock::new(), &node, "evt", payload.clone());
    assert_eq!(envelope.payload(), payload.as_slice());
}

#[test]
fn send_increments_clock() {
    let p = provider();
    let node = p.issue(&NodeDescriptor::new("accounting", "1")).unwrap();

    let mut clock = VectorClock::new();
    for _ in 0..3 {
        clock = clock.increment(&node);
    }
    assert_eq!(clock.get(&node), 3);

    let (envelope, new_clock) = CausalEnvelope::send(&clock, &node, "invoice.created", vec![]);
    assert_eq!(envelope.clock().get(&node), 4);
    assert_eq!(new_clock.get(&node), 4);
}

#[test]
fn receive_merges_and_increments() {
    let p = provider();
    let accounting = p.issue(&NodeDescriptor::new("accounting", "1")).unwrap();
    let crm = p.issue(&NodeDescriptor::new("crm", "1")).unwrap();

    // Accounting at counter 4
    let mut acct_clock = VectorClock::new();
    for _ in 0..4 {
        acct_clock = acct_clock.increment(&accounting);
    }
    let (envelope, _) = CausalEnvelope::send(
        &VectorClock::new().increment(&accounting).increment(&accounting).increment(&accounting),
        &accounting,
        "invoice.created",
        vec![],
    );

    // CRM at counter 2
    let crm_clock = VectorClock::new().increment(&crm).increment(&crm);

    let updated = envelope.receive(&crm_clock, &crm);
    assert_eq!(updated.get(&accounting), envelope.clock().get(&accounting));
    assert_eq!(updated.get(&crm), 3); // merged + incremented
}

#[test]
fn causal_order_before() {
    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();
    let y = p.issue(&NodeDescriptor::new("y", "1")).unwrap();

    let clock_a = VectorClock::new().increment(&x);
    let clock_b = clock_a.increment(&y);

    let (env_a, _) = CausalEnvelope::send(&VectorClock::new(), &x, "a", vec![]);
    let (env_b, _) = CausalEnvelope::send(&clock_b, &y, "b", vec![]);

    assert_eq!(env_a.causal_order(&env_b), CausalOrder::Before);
}

#[test]
fn causal_order_concurrent() {
    let p = provider();
    let x = p.issue(&NodeDescriptor::new("x", "1")).unwrap();
    let y = p.issue(&NodeDescriptor::new("y", "1")).unwrap();

    let (env_a, _) = CausalEnvelope::send(
        &VectorClock::new().increment(&x),
        &x,
        "a",
        vec![],
    );
    let (env_b, _) = CausalEnvelope::send(
        &VectorClock::new().increment(&y),
        &y,
        "b",
        vec![],
    );

    assert_eq!(env_a.causal_order(&env_b), CausalOrder::Concurrent);
}

#[test]
fn envelope_serde_round_trip() {
    let p = provider();
    let node = p.issue(&NodeDescriptor::new("test", "1")).unwrap();

    let payload = b"hello world".to_vec();
    let (envelope, _) = CausalEnvelope::send(
        &VectorClock::new().increment(&node),
        &node,
        "test.event",
        payload,
    );

    let json = serde_json::to_string(&envelope).unwrap();
    let deserialized: CausalEnvelope = serde_json::from_str(&json).unwrap();

    assert_eq!(envelope.source(), deserialized.source());
    assert_eq!(envelope.event_type(), deserialized.event_type());
    assert_eq!(envelope.payload(), deserialized.payload());
    assert_eq!(envelope.clock(), deserialized.clock());
}
