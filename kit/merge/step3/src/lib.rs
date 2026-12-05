//! マージソート。

/// 整数のスライスを昇順に整列する。
pub fn merge_sort(a: &mut [i32]) {
    let n = a.len();
    if n < 2 {
        return;
    }
    let mid = n / 2;
    let mut left = a[..mid].to_vec();
    let mut right = a[mid..].to_vec();
    merge_sort(&mut left);
    merge_sort(&mut right);
    merge(a, &left, &right);
}

/// 整列済みの `left` と `right` を併合して、`out` に書き戻す。
#[expect(
    clippy::many_single_char_names,
    reason = "添字 i, j, k と長さ n, m は慣習的な名前で、関数も短い"
)]
fn merge(out: &mut [i32], left: &[i32], right: &[i32]) {
    let n = left.len();
    let m = right.len();
    let mut i = 0;
    let mut j = 0;
    let mut k = 0;
    while i < n && j < m {
        if left[i] >= right[j] {
            out[k] = left[i];
            i += 1;
        } else {
            out[k] = right[j];
            j += 1;
        }
        k += 1;
    }
    while i < n {
        out[k] = left[i];
        i += 1;
        k += 1;
    }
    while j < m {
        out[k] = right[j];
        j += 1;
        k += 1;
    }
}
