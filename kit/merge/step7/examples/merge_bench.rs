//! データサイズを変えて、実行時間（最小値）を測る。標準の `sort` と比べる。
//!
//! 実行：`cargo run --release --example merge_bench`

use se_handson::merge_sort;
use std::time::Instant;

fn main() {
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    println!("size,merge_sort,std_sort");

    for size in [1_000, 10_000, 100_000, 1_000_000, 10_000_000] {
        let input: Vec<i32> = (0..size)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                i32::try_from(state % 1_000_000).unwrap()
            })
            .collect();
        let reps = if size >= 100_000 { 3 } else { 5 };

        let ours = best_of(reps, &input, merge_sort);
        let std = best_of(reps, &input, <[i32]>::sort);
        println!("{size},{ours:.6},{std:.6}");
    }
}

/// `input` のコピーに `sort` をかけて、かかった秒数の最小値を返す。
fn best_of(reps: u32, input: &[i32], sort: impl Fn(&mut [i32])) -> f64 {
    (0..reps)
        .map(|_| {
            let mut v = input.to_vec();
            let start = Instant::now();
            sort(&mut v);
            start.elapsed().as_secs_f64()
        })
        .fold(f64::INFINITY, f64::min)
}
