//! データサイズを変えて、実行時間（最小値）を測る。標準の `sort` と比べる。
//!
//! 選択ソートは $O(n^2)$ なので、サイズは2倍ずつ増やす（2倍で約4倍になるかを見る）。
//!
//! 実行：`cargo run --release --example selection_bench`

use se_handson::selection_sort;
use std::time::Instant;

fn main() {
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    println!("size,selection_sort,std_sort");

    for size in [1_000, 2_000, 4_000, 8_000, 16_000, 32_000, 64_000] {
        let input: Vec<i32> = (0..size)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                i32::try_from(state % 1_000_000).unwrap()
            })
            .collect();
        let reps = 3;

        let ours = best_of(reps, &input, selection_sort);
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
