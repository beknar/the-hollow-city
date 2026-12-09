use criterion::{Criterion, black_box, criterion_group, criterion_main};
use hollow_core::QualityTier;

fn bench_quality_tier_budget(c: &mut Criterion) {
    c.bench_function("quality_tier_max_debris", |b| {
        b.iter(|| {
            black_box(QualityTier::High.max_debris_chunks())
                + black_box(QualityTier::Medium.max_debris_chunks())
                + black_box(QualityTier::Low.max_debris_chunks())
        });
    });
}

criterion_group!(benches, bench_quality_tier_budget);
criterion_main!(benches);
