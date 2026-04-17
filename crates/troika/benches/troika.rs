use criterion::{criterion_group, criterion_main, Criterion};

fn bench_troika_placeholder(c: &mut Criterion) {
    c.bench_function("troika_placeholder", |bencher| {
        bencher.iter(|| {
            // TODO: Benchmark troika_243 and troika_384 once implemented
            42
        })
    });
}

criterion_group!(benches, bench_troika_placeholder);
criterion_main!(benches);
