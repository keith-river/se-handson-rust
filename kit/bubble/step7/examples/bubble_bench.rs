//! データサイズを変えて、実行時間（最小値）を測る。標準の `sort` と比べる。
//!
//! バブルソートは $O(n^2)$ なので、サイズは2倍や2.5倍ずつ増やす（2倍で約4倍になるかを見る）。
//!
//! 実行：`cargo run --release --example bubble_bench`

use se_handson::bubble_sort;
use std::time::Instant;

fn main() {
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    println!("size,bubble_sort,std_sort");

    for size in [100, 200, 500, 1_000, 2_000, 5_000, 10_000, 20_000] {
        let input: Vec<i32> = (0..size)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                i32::try_from(state % 1_000_000).unwrap()
            })
            .collect();
        let reps = if size <= 1_000 {
            100
        } else if size <= 10_000 {
            20
        } else {
            3
        };

        let ours = best_of(reps, &input, |v| bubble_sort(v.len(), v));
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
