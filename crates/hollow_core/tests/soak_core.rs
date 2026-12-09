use hollow_core::testing::headless_app;

/// Accelerated headless soak test verifying bounded entity count across thousands of ticks.
#[test]
#[ignore = "Long-running soak test; run with `cargo test --workspace --release -- --ignored soak_`"]
fn soak_headless_fixed_ticks() {
    let mut app = headless_app();
    app.update();
    let baseline_entities = app.world().entities().len();

    for _ in 0..10_000 {
        app.update();
    }

    let final_entities = app.world().entities().len();
    assert_eq!(
        final_entities, baseline_entities,
        "Headless core loop leaked entities during soak test"
    );
}
