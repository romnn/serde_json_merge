//! Criterion benchmarks for the crate's traversal, merge, and sort operations.

use criterion::criterion_group;
use std::hint::black_box;
use std::sync::LazyLock;

#[allow(
    clippy::expect_used,
    reason = "static benchmark fixture is known to be valid JSON"
)]
static COMPLEX_JSON_1: LazyLock<serde_json::Value> =
    LazyLock::new(|| serde_json::from_slice(include_bytes!("sample.json")).expect("valid JSON"));

fn configure_group<M>(group: &mut criterion::BenchmarkGroup<M>)
where
    M: criterion::measurement::Measurement,
{
    group.sample_size(1000);
    group.sampling_mode(criterion::SamplingMode::Flat);
}

fn bench_iter_recursive(c: &mut criterion::Criterion) {
    let mut group = c.benchmark_group("iter/recursive");
    configure_group(&mut group);
    let value = &*COMPLEX_JSON_1;
    group.bench_function("dfs/sequential", |b| {
        b.iter(|| {
            use serde_json_merge::{Dfs, Iter};
            black_box(value.clone().iter_recursive::<Dfs>().count());
        });
    });
}

#[cfg(feature = "merge")]
fn bench_merge_recursive(c: &mut criterion::Criterion) {
    let mut group = c.benchmark_group("merge/recursive");
    configure_group(&mut group);
    let value = &*COMPLEX_JSON_1;
    group.bench_function("dfs/sequential", |b| {
        b.iter(|| {
            use serde_json_merge::{Dfs, Merge};
            black_box(value.clone()).merge_recursive::<Dfs>(value);
        });
    });
}

#[cfg(feature = "sort")]
fn bench_sort_recursive(c: &mut criterion::Criterion) {
    let mut group = c.benchmark_group("sort/recursive");
    configure_group(&mut group);
    let value = &*COMPLEX_JSON_1;
    group.bench_function("dfs/sequential", |b| {
        b.iter(|| {
            use serde_json_merge::Sort;
            black_box(value.clone()).sort_recursive();
        });
    });
}

criterion_group!(bench_iter, bench_iter_recursive);

#[cfg(feature = "merge")]
criterion_group!(bench_merge, bench_merge_recursive);

#[cfg(feature = "sort")]
criterion_group!(bench_sort, bench_sort_recursive);

fn main() {
    bench_iter();

    #[cfg(feature = "sort")]
    bench_sort();
    #[cfg(feature = "merge")]
    bench_merge();

    criterion::Criterion::default()
        .configure_from_args()
        .final_summary();
}
