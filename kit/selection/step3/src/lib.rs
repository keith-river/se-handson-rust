//! 選択ソート。

/// 整数のスライスを昇順に整列する。
pub fn selection_sort(a: &mut [i32]) {
    let n = a.len();
    if n < 2 {
        return;
    }
    for i in 0..n - 2 {
        let min = find_min(a, i);
        if min != i {
            a.swap(i, min);
        }
    }
}

/// `a[from..]` のうち、最小の要素の添字を返す。
fn find_min(a: &[i32], from: usize) -> usize {
    let mut min = from;
    for j in from + 1..a.len() {
        if a[j] < a[min] {
            min = j;
        }
    }
    min
}
