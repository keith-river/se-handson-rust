//! ランダムな入力で、標準ライブラリの `sort` と同じ結果になることを確かめる。

use se_handson::selection_sort;

/// 乱数生成器（xorshift64）。外部クレートを使わないための最小の実装。
struct XorShift(u64);

impl XorShift {
    const fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// 0 以上 `bound` 未満の乱数。
    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }
}

#[test]
fn random_inputs_match_std_sort() {
    const TRIALS: u32 = 10_000;
    let mut rng = XorShift::new(0x2545_F491_4F6C_DD1D);
    let mut failures = 0_u32;

    for _ in 0..TRIALS {
        let len = usize::try_from(rng.below(30)).unwrap();
        let mut input: Vec<i32> = (0..len)
            .map(|_| i32::try_from(rng.below(201)).unwrap() - 100)
            .collect();
        let mut expected = input.clone();
        expected.sort_unstable();

        selection_sort(&mut input);
        if input != expected {
            failures += 1;
        }
    }

    println!("trials = {TRIALS}, failures = {failures}");
    assert_eq!(failures, 0);
}
