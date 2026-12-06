//! バブルソート。

/// 整数のスライスの先頭 `n` 個を昇順に整列する。
pub fn bubble_sort(n: usize, a: &mut [i32]) {
    if n < 2 {
        return;
    }
    for i in 0..n {
        for j in 1..n - i {
            if a[j - 1] > a[j] {
                a.swap(j - 1, j);
            }
        }
    }
}
