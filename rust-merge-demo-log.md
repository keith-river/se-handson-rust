#  ソフトウェア評価 Guidance 0週事前実験

## RUST版マージソート

###  === ステップ0：作業ディレクトリと git の準備 ===


```bash
$ git log --oneline
edee8de chore: Cargo.toml、rustfmt.toml、.gitignore を追加
(終了コード: 0)
```

### == ステップ1：粗削り版 ===

```bash
$ RUSTFLAGS="-D warnings" cargo build
   Compiling se_handson v0.1.0 (/Users/horikawakeitaro/se-handson-rust-demo-merge)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.89s
(終了コード: 0)
```


### === ステップ2：フォーマッタ（cargo fmt） ===

```bash
$ git diff
diff --git a/src/lib.rs b/src/lib.rs
index f85f253..b5e8362 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,40 +1,40 @@
 pub fn merge_sort(a: &mut Vec<i32>) {
-let n = a.len();
-if n < 2 {
-return;
-}
-let mid = n / 2;
-let mut left = a[..mid].to_vec();
-let mut right = a[mid..].to_vec();
-merge_sort(&mut left);
-merge_sort(&mut right);
-merge(a, &left, &right);
+    let n = a.len();
+    if n < 2 {
+        return;
+    }
+    let mid = n / 2;
+    let mut left = a[..mid].to_vec();
+    let mut right = a[mid..].to_vec();
+    merge_sort(&mut left);
+    merge_sort(&mut right);
+    merge(a, &left, &right);
 }
 
 fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
-let n = left.len();
-let m = right.len();
-let mut i = 0;
-let mut j = 0;
-let mut k = 0;
-while i < n && j < m {
+    let n = left.len();
+    let m = right.len();
+    let mut i = 0;
+    let mut j = 0;
+    let mut k = 0;
+    while i < n && j < m {
         if left[i] >= right[j] {
             a[k] = left[i];
             i += 1;
         } else {
-    a[k] = right[j];
-    j += 1;
+            a[k] = right[j];
+            j += 1;
         }
-k += 1;
-}
-while i < n {
-a[k] = left[i];
-i += 1;
-k += 1;
-}
-while j < m {
-a[k] = right[j];
-j += 1;
-k += 1;
-}
+        k += 1;
+    }
+    while i < n {
+        a[k] = left[i];
+        i += 1;
+        k += 1;
+    }
+    while j < m {
+        a[k] = right[j];
+        j += 1;
+        k += 1;
+    }
 }
(終了コード: 0)

$ git diff -w
(終了コード: 0)
```

### === ステップ3：リンタ（clippy） ===

```bash

$ cargo clippy --all-targets
    Checking se_handson v0.1.0 (/Users/horikawakeitaro/se-handson-rust-demo-merge)
warning: 6 bindings with single-character names in scope
  --> src/lib.rs:14:10
   |
14 | fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
   |          ^
15 |     let n = left.len();
   |         ^
16 |     let m = right.len();
   |         ^
17 |     let mut i = 0;
   |             ^
18 |     let mut j = 0;
   |             ^
19 |     let mut k = 0;
   |             ^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#many_single_char_names
   = note: `-W clippy::many-single-char-names` implied by `-W clippy::pedantic`
   = help: to override `-W clippy::pedantic` add `#[allow(clippy::many_single_char_names)]`

warning: missing documentation for a function
  --> src/lib.rs:14:4
   |
14 | fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
   |    ^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#missing_docs_in_private_items
   = note: requested on the command line with `-W clippy::missing-docs-in-private-items`

warning: writing `&mut Vec` instead of `&mut [_]` involves a new object where a slice will do
  --> src/lib.rs:14:13
   |
14 | fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
   |             ^^^^^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#ptr_arg
   = note: `-W clippy::ptr-arg` implied by `-W clippy::all`
   = help: to override `-W clippy::all` add `#[allow(clippy::ptr_arg)]`
help: change this to
   |
14 - fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
14 + fn merge(a: &mut [i32], left: &Vec<i32>, right: &Vec<i32>) {
   |

warning: writing `&Vec` instead of `&[_]` involves a new object where a slice will do
  --> src/lib.rs:14:34
   |
14 | fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
   |                                  ^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#ptr_arg
help: change this to
   |
14 - fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
14 + fn merge(a: &mut Vec<i32>, left: &[i32], right: &Vec<i32>) {
   |

warning: writing `&Vec` instead of `&[_]` involves a new object where a slice will do
  --> src/lib.rs:14:52
   |
14 | fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
   |                                                    ^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#ptr_arg
help: change this to
   |
14 - fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
14 + fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &[i32]) {
   |

warning: `se_handson` (lib) generated 5 warnings (3 duplicates)
warning: `se_handson` (lib test) generated 4 warnings (1 duplicate)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.28s
(終了コード: 0)

$ cargo clippy --all-targets
    Checking se_handson v0.1.0 (/Users/horikawakeitaro/se-handson-rust-demo-merge)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s
(終了コード: 0)

$ git diff
diff --git a/src/lib.rs b/src/lib.rs
index b5e8362..9c37be8 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,4 +1,7 @@
-pub fn merge_sort(a: &mut Vec<i32>) {
+//! マージソート。
+
+/// 整数のスライスを昇順に整列する。
+pub fn merge_sort(a: &mut [i32]) {
     let n = a.len();
     if n < 2 {
         return;
@@ -11,7 +14,12 @@ pub fn merge_sort(a: &mut Vec<i32>) {
     merge(a, &left, &right);
 }
 
-fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
+/// 整列済みの `left` と `right` を併合して、`out` に書き戻す。
+#[expect(
+    clippy::many_single_char_names,
+    reason = "添字 i, j, k と長さ n, m は慣習的な名前で、関数も短い"
+)]
+fn merge(out: &mut [i32], left: &[i32], right: &[i32]) {
     let n = left.len();
     let m = right.len();
     let mut i = 0;
@@ -19,21 +27,21 @@ fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
     let mut k = 0;
     while i < n && j < m {
         if left[i] >= right[j] {
-            a[k] = left[i];
+            out[k] = left[i];
             i += 1;
         } else {
-            a[k] = right[j];
+            out[k] = right[j];
             j += 1;
         }
         k += 1;
     }
     while i < n {
-        a[k] = left[i];
+        out[k] = left[i];
         i += 1;
         k += 1;
     }
     while j < m {
-        a[k] = right[j];
+        out[k] = right[j];
         j += 1;
         k += 1;
     }
(終了コード: 0)
```



### === ステップ4：最初のテスト（失敗する） ===

```bash
$ cargo test
   Compiling se_handson v0.1.0 (/Users/horikawakeitaro/se-handson-rust-demo-merge)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.63s
     Running unittests src/lib.rs (target/debug/build/se_handson/1031da1429f19e83/out/se_handson-1031da1429f19e83)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/merge_sort.rs (target/debug/build/se_handson/c500445d0c6d9dcf/out/merge_sort-c500445d0c6d9dcf)

running 1 test
test sorted_stays_sorted ... FAILED

failures:

---- sorted_stays_sorted stdout ----

thread 'sorted_stays_sorted' (144951) panicked at tests/merge_sort.rs:7:5:
assertion `left == right` failed
  left: [5, 4, 3, 2, 1]
 right: [1, 2, 3, 4, 5]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    sorted_stays_sorted

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test merge_sort`
(終了コード: 101)
```

### === ステップ5：修正 ===

```bash
$ git diff
diff --git a/src/lib.rs b/src/lib.rs
index 9c37be8..22eb512 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -26,7 +26,7 @@ fn merge(out: &mut [i32], left: &[i32], right: &[i32]) {
     let mut j = 0;
     let mut k = 0;
     while i < n && j < m {
-        if left[i] >= right[j] {
+        if left[i] <= right[j] {
             out[k] = left[i];
             i += 1;
         } else {
(終了コード: 0)

$ cargo test
   Compiling se_handson v0.1.0 (/Users/horikawakeitaro/se-handson-rust-demo-merge)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.42s
     Running unittests src/lib.rs (target/debug/build/se_handson/1031da1429f19e83/out/se_handson-1031da1429f19e83)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/merge_sort.rs (target/debug/build/se_handson/c500445d0c6d9dcf/out/merge_sort-c500445d0c6d9dcf)

running 1 test
test sorted_stays_sorted ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests se_handson

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

(終了コード: 0)
```

### === ステップ6：カバレッジ ===

```bash
$ cargo llvm-cov --fail-under-lines 100
info: cargo-llvm-cov currently setting cfg(coverage); you can opt-out it by passing --no-cfg-coverage
   Compiling se_handson v0.1.0 (/Users/horikawakeitaro/se-handson-rust-demo-merge)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.53s
     Running unittests src/lib.rs (target/llvm-cov-target/debug/build/se_handson/1031da1429f19e83/out/se_handson-1031da1429f19e83)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/merge_sort.rs (target/llvm-cov-target/debug/build/se_handson/c500445d0c6d9dcf/out/merge_sort-c500445d0c6d9dcf)

running 1 test
test sorted_stays_sorted ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Filename                                                         Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover    Branches   Missed Branches     Cover
----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
/Users/horikawakeitaro/se-handson-rust-demo-merge/src/lib.rs          42                 7    83.33%           2                 0   100.00%          34                 5    85.29%           0                 0         -
----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
TOTAL                                                                 42                 7    83.33%           2                 0   100.00%          34                 5    85.29%           0                 0         -
(終了コード: 1)
```
```
$ cargo llvm-cov report --text
    1|       |//! マージソート。
    2|       |
    3|       |/// 整数のスライスを昇順に整列する。
    4|      9|pub fn merge_sort(a: &mut [i32]) {
    5|      9|    let n = a.len();
    6|      9|    if n < 2 {
    7|      5|        return;
    8|      4|    }
    9|      4|    let mid = n / 2;
   10|      4|    let mut left = a[..mid].to_vec();
   11|      4|    let mut right = a[mid..].to_vec();
   12|      4|    merge_sort(&mut left);
   13|      4|    merge_sort(&mut right);
   14|      4|    merge(a, &left, &right);
   15|      9|}
   16|       |
   17|       |/// 整列済みの `left` と `right` を併合して、`out` に書き戻す。
   18|       |#[expect(
   19|       |    clippy::many_single_char_names,
   20|       |    reason = "添字 i, j, k と長さ n, m は慣習的な名前で、関数も短い"
   21|       |)]
   22|      4|fn merge(out: &mut [i32], left: &[i32], right: &[i32]) {
   23|      4|    let n = left.len();
   24|      4|    let m = right.len();
   25|      4|    let mut i = 0;
   26|      4|    let mut j = 0;
   27|      4|    let mut k = 0;
   28|      9|    while i < n && j < m {
                                 ^5
   29|      5|        if left[i] <= right[j] {
   30|      5|            out[k] = left[i];
   31|      5|            i += 1;
   32|       |        } else {
   33|      0|            out[k] = right[j];
   34|      0|            j += 1;
   35|       |        }
   36|      5|        k += 1;
   37|       |    }
   38|      4|    while i < n {
   39|      0|        out[k] = left[i];
   40|      0|        i += 1;
   41|      0|        k += 1;
   42|       |    }
   43|     11|    while j < m {
   44|      7|        out[k] = right[j];
   45|      7|        j += 1;
   46|      7|        k += 1;
   47|       |    }
   48|      4|}

(終了コード: 0)
```

```bash
$ git diff --stat
 tests/merge_sort.rs | 35 +++++++++++++++++++++++++++++++++++
 1 file changed, 35 insertions(+)
(終了コード: 0)

$ cargo llvm-cov --fail-under-lines 100
info: cargo-llvm-cov currently setting cfg(coverage); you can opt-out it by passing --no-cfg-coverage
   Compiling se_handson v0.1.0 (/Users/horikawakeitaro/se-handson-rust-demo-merge)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.54s
     Running unittests src/lib.rs (target/llvm-cov-target/debug/build/se_handson/1031da1429f19e83/out/se_handson-1031da1429f19e83)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/merge_sort.rs (target/llvm-cov-target/debug/build/se_handson/c500445d0c6d9dcf/out/merge_sort-c500445d0c6d9dcf)

running 6 tests
test empty ... ok
test mixed_with_negatives_and_duplicates ... ok
test one_element ... ok
test sorted_stays_sorted ... ok
test two_elements ... ok
test reversed_becomes_sorted ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Filename                                                         Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover    Branches   Missed Branches     Cover
----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
/Users/horikawakeitaro/se-handson-rust-demo-merge/src/lib.rs          42                 0   100.00%           2                 0   100.00%          34                 0   100.00%           0                 0         -
----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
TOTAL                                                                 42                 0   100.00%           2                 0   100.00%          34                 0   100.00%           0                 0         -
(終了コード: 0)
```
```
$ cargo llvm-cov report --text
    1|       |//! マージソート。
    2|       |
    3|       |/// 整数のスライスを昇順に整列する。
    4|     34|pub fn merge_sort(a: &mut [i32]) {
    5|     34|    let n = a.len();
    6|     34|    if n < 2 {
    7|     20|        return;
    8|     14|    }
    9|     14|    let mid = n / 2;
   10|     14|    let mut left = a[..mid].to_vec();
   11|     14|    let mut right = a[mid..].to_vec();
   12|     14|    merge_sort(&mut left);
   13|     14|    merge_sort(&mut right);
   14|     14|    merge(a, &left, &right);
   15|     34|}
   16|       |
   17|       |/// 整列済みの `left` と `right` を併合して、`out` に書き戻す。
   18|       |#[expect(
   19|       |    clippy::many_single_char_names,
   20|       |    reason = "添字 i, j, k と長さ n, m は慣習的な名前で、関数も短い"
   21|       |)]
   22|     14|fn merge(out: &mut [i32], left: &[i32], right: &[i32]) {
   23|     14|    let n = left.len();
   24|     14|    let m = right.len();
   25|     14|    let mut i = 0;
   26|     14|    let mut j = 0;
   27|     14|    let mut k = 0;
   28|     38|    while i < n && j < m {
                                 ^32
   29|     24|        if left[i] <= right[j] {
   30|      9|            out[k] = left[i];
   31|      9|            i += 1;
   32|       |        } else {
   33|     15|            out[k] = right[j];
   34|     15|            j += 1;
   35|       |        }
   36|     24|        k += 1;
   37|       |    }
   38|     23|    while i < n {
   39|      9|        out[k] = left[i];
   40|      9|        i += 1;
   41|      9|        k += 1;
   42|       |    }
   43|     23|    while j < m {
   44|      9|        out[k] = right[j];
   45|      9|        j += 1;
   46|      9|        k += 1;
   47|       |    }
   48|     14|}

(終了コード: 0)
```

### === ステップ7：ランダムテストとベンチマーク ===
```
$ cargo test --test merge_sort_random -- --nocapture
   Compiling se_handson v0.1.0 (/Users/horikawakeitaro/se-handson-rust-demo-merge)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.55s
     Running tests/merge_sort_random.rs (target/debug/build/se_handson/70ed5af77f9cc9ef/out/merge_sort_random-70ed5af77f9cc9ef)

running 1 test
trials = 10000, failures = 0
test random_inputs_match_std_sort ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

(終了コード: 0)
```
```
$ cargo run --release --example merge_bench
   Compiling se_handson v0.1.0 (/Users/horikawakeitaro/se-handson-rust-demo-merge)
    Finished `release` profile [optimized] target(s) in 0.87s
     Running `target/release/examples/merge_bench`
size,merge_sort,std_sort
1000,0.000154,0.000011
10000,0.001717,0.000180
100000,0.015698,0.001688
1000000,0.163998,0.020429
10000000,1.903164,0.275886
(終了コード: 0)
```

### === まとめ ===

```
$ git log --oneline --graph --all --decorate
* 7ea7663 (step7-random-bench) test: ランダムテストとベンチマークを追加
* 03d93f7 (HEAD -> main, step6-coverage) test: 未実行の経路を網羅するテストを追加（行カバレッジ100%）
* 1f2a95c (step5-fix) fix: 比較の向きを修正（降順→昇順）
* a785bda (step4-test) test: 最初のテストを追加（失敗する）
* 4a7d582 (step3-lint) refactor: clippy の指摘に対応（スライス化、ドキュメント、見送りの理由を記録）
* a944cf6 (step2-format) style: cargo fmt を適用（整形のみ）
* d36488b (step1-draft) feat: マージソート粗削り版
* edee8de chore: Cargo.toml、rustfmt.toml、.gitignore を追加
(終了コード: 0)
```

```
$ git branch -v
* main               03d93f7 test: 未実行の経路を網羅するテストを追加（行カバレッジ100%）
  step1-draft        d36488b feat: マージソート粗削り版
  step2-format       a944cf6 style: cargo fmt を適用（整形のみ）
  step3-lint         4a7d582 refactor: clippy の指摘に対応（スライス化、ドキュメント、見送りの理由を記録）
  step4-test         a785bda test: 最初のテストを追加（失敗する）
  step5-fix          1f2a95c fix: 比較の向きを修正（降順→昇順）
  step6-coverage     03d93f7 test: 未実行の経路を網羅するテストを追加（行カバレッジ100%）
  step7-random-bench 7ea7663 test: ランダムテストとベンチマークを追加
(終了コード: 0)

```


