use causal_clock::{CausalEnvelope, CausalOrder, VectorClock};
use node_identity::{NodeDescriptor, NodeIdProvider, SelfSignedProvider};

/// Demonstrates a multi-capability causal chain:
/// Accounting -> CRM -> Billing
///
/// Each step sends an envelope, the receiver merges and increments,
/// then sends its own event. The causal chain is verified at each step.
#[test]
fn multi_capability_causal_chain() {
    let provider = SelfSignedProvider::new();

    let accounting = provider
        .issue(&NodeDescriptor::new("accounting", "1"))
        .unwrap();
    let crm = provider
        .issue(&NodeDescriptor::new("crm", "1"))
        .unwrap();
    let billing = provider
        .issue(&NodeDescriptor::new("billing", "1"))
        .unwrap();

    // Step 1: Accounting sends "invoice.created"
    let acct_clock = VectorClock::new();
    let (invoice_env, acct_clock) =
        CausalEnvelope::send(&acct_clock, &accounting, "invoice.created", b"inv-001".to_vec());

    assert_eq!(acct_clock.get(&accounting), 1);

    // Step 2: CRM receives the invoice event, then sends "customer.updated"
    let crm_clock = VectorClock::new();
    let crm_clock = invoice_env.receive(&crm_clock, &crm);

    assert_eq!(crm_clock.get(&accounting), 1); // merged from envelope
    assert_eq!(crm_clock.get(&crm), 1); // incremented on receive

    let (customer_env, crm_clock) =
        CausalEnvelope::send(&crm_clock, &crm, "customer.updated", b"cust-042".to_vec());

    assert_eq!(crm_clock.get(&crm), 2);

    // Step 3: Billing receives the customer update
    let billing_clock = VectorClock::new();
    let billing_clock = customer_env.receive(&billing_clock, &billing);

    assert_eq!(billing_clock.get(&accounting), 1); // transitive causality
    assert_eq!(billing_clock.get(&crm), 2);
    assert_eq!(billing_clock.get(&billing), 1);

    // Verify causal ordering
    assert_eq!(
        invoice_env.causal_order(&customer_env),
        CausalOrder::Before,
        "invoice happened before customer update"
    );

    // Create an independent event on billing (no causal relation to invoice)
    let independent_clock = VectorClock::new();
    let (independent_env, _) =
        CausalEnvelope::send(&independent_clock, &billing, "billing.check", vec![]);

    assert_eq!(
        invoice_env.causal_order(&independent_env),
        CausalOrder::Concurrent,
        "independent events are concurrent"
    );
}
