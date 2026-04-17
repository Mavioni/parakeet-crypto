use criterion::{criterion_group, criterion_main, Criterion, black_box};
use ternary_backend::{Trit, TritVec, TernaryBackend, PortableBackend};

fn bench_add(c: &mut Criterion) {
    let a = TritVec::from_trits(&vec![Trit::Pos; 729]);
    let b = TritVec::from_trits(&vec![Trit::Neg; 729]);

    c.bench_function("portable_add_729", |bencher| {
        bencher.iter(|| PortableBackend::add(black_box(&a), black_box(&b)))
    });
}

fn bench_poly_mul(c: &mut Criterion) {
    let a = TritVec::from_trits(&vec![Trit::Pos; 509]);
    let b = TritVec::from_trits(&vec![Trit::Neg; 509]);

    c.bench_function("portable_poly_mul_509", |bencher| {
        bencher.iter(|| PortableBackend::poly_mul_ring(black_box(&a), black_box(&b), 509))
    });
}

fn bench_tritpack(c: &mut Criterion) {
    let tv = TritVec::from_trits(&vec![Trit::Pos; 1000]);

    c.bench_function("tritpack_encode_1000", |bencher| {
        bencher.iter(|| ternary_backend::tritpack_encode(black_box(&tv)))
    });
}

criterion_group!(benches, bench_add, bench_poly_mul, bench_tritpack);
criterion_main!(benches);
