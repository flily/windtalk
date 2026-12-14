#![feature(test, random)]

extern crate test;

use std::random::{Rng, SystemRng};

const DATA_SIZE: usize = 10_000;

#[bench]
fn bench_digest_sum_on_10m_data(b: &mut test::Bencher) {
    let mut data = vec![0u8; DATA_SIZE];
    SystemRng.fill_bytes(&mut data);

    b.iter(|| {
        let mut state = sm3::new();
        state.update(&data);
        state.finalize();
    });
}

#[bench]
fn bench_digest_sum_opt_on_10m_data(b: &mut test::Bencher) {
    let mut data = vec![0u8; DATA_SIZE];
    SystemRng.fill_bytes(&mut data);

    b.iter(|| {
        let mut state = sm3::new_opt();
        state.update(&data);
        state.finalize();
    });
}
