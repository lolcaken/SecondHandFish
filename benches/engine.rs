use criterion::{Criterion, criterion_group, criterion_main};
use shf_core::*;
use std::{hint::black_box, sync::atomic::AtomicBool};
fn suite(c: &mut Criterion) {
    let mut b = Board::new(Rules::new(3, 3, 3).unwrap());
    c.bench_function("tablebase", |s| s.iter(|| tablebase::probe(black_box(&b))));
    c.bench_function("perft6", |s| s.iter(|| b.perft(6)));
    for (w, k, d) in [(4, 4, 8), (15, 5, 2)] {
        let b = Board::replay(Rules::new(w, w, k).unwrap(), &[0, w + 1]).unwrap();
        c.bench_function(&format!("search-{w}"), |s| {
            s.iter(|| {
                search(
                    &b,
                    Limits {
                        depth: d,
                        exact: w == 4,
                        ms: u64::MAX,
                        mb: 1,
                        ..Limits::default()
                    },
                    &AtomicBool::new(false),
                    |_| {},
                )
            })
        });
    }
}
criterion_group! {name=benches;config=Criterion::default().sample_size(10).warm_up_time(std::time::Duration::from_secs(1)).measurement_time(std::time::Duration::from_secs(2));targets=suite}
criterion_main!(benches);
