use criterion::{criterion_group, criterion_main, Criterion};

fn bench_lattice_placeholder(c: &mut Criterion) {
    c.bench_function("lattice_placeholder", |bencher| {
        bencher.iter(|| {
            // TODO: Benchmark NTRU and Dilithium once implemented
            42
        })
    });
}

criterion_group!(benches, bench_lattice_placeholder);
criterion_main!(benches);
