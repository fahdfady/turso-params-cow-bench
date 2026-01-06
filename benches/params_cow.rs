//! Benchmark comparing String allocation vs Cow for named parameters.
//!
//! Run with: cargo bench --bench params_cow

use criterion::{BenchmarkId, Criterion, black_box, criterion_group, criterion_main};
use std::borrow::Cow;

/// Simulates the old approach: always allocate String for parameter names
fn create_params_with_string_allocation(count: usize) -> Vec<(String, i64)> {
    (0..count)
        .map(|i| (format!(":param{}", i), i as i64))
        .collect()
}

/// Simulates the new approach with Cow: zero-cost for static strings
fn create_params_with_cow_borrowed(count: usize) -> Vec<(Cow<'static, str>, i64)> {
    // In real usage, these would be static strings like ":id", ":name"
    // For benchmark, we simulate the common case of reusing the same params
    static PARAM_NAMES: [&str; 10] = [
        ":param0", ":param1", ":param2", ":param3", ":param4", ":param5", ":param6", ":param7",
        ":param8", ":param9",
    ];

    (0..count)
        .map(|i| (Cow::Borrowed(PARAM_NAMES[i % 10]), i as i64))
        .collect()
}

/// Simulates runtime-generated parameter names (Cow::Owned case)
fn create_params_with_cow_owned(count: usize) -> Vec<(Cow<'static, str>, i64)> {
    (0..count)
        .map(|i| (Cow::Owned(format!(":param{}", i)), i as i64))
        .collect()
}

fn benchmark_param_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("named_params_creation");

    for count in [1, 5, 10].iter() {
        group.bench_with_input(
            BenchmarkId::new("String_allocation", count),
            count,
            |b, &count| b.iter(|| black_box(create_params_with_string_allocation(count))),
        );

        group.bench_with_input(
            BenchmarkId::new("Cow_borrowed", count),
            count,
            |b, &count| b.iter(|| black_box(create_params_with_cow_borrowed(count))),
        );

        group.bench_with_input(BenchmarkId::new("Cow_owned", count), count, |b, &count| {
            b.iter(|| black_box(create_params_with_cow_owned(count)))
        });
    }

    group.finish();
}

criterion_group!(benches, benchmark_param_creation);
criterion_main!(benches);

