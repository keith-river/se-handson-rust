# ソフトウェア評価 ガイダンス：簡易ハンズオン（Rust・選択ソート版・約20分）

予備実験（0週目）の流れを、**選択ソートを題材に**、Rust で手を動かして一周する。ゴールは次の2つである。

- 「書く → 整形 → リント → テスト → 修正 → カバレッジ」という点検の流れを、実際のコマンドと出力で体験する。
- 作業の区切りごとに `git commit` して、ツールが変えた部分を **`git diff` の before/after** で確認する癖をつける。

実験の項目と流れは、C 言語版（バブルソート）や、[マージソート版](handson-merge.md)と同じである。C 版に最も近い書き方で試したい場合（事前の演習）は、[バブルソート版](handson-bubble.md)を使う。**マージソート版は、再帰と2つの配列の併合があり、Rust の初学者には難しい**ので、より素朴な選択ソートを題材にした版を追加した。コードは短く（本体20行ほど）、ループと `swap` だけで読める。git の使い方も同じで、使うのは `init`、`switch -c`、`add`、`commit`、`diff`、`log` だけ。**ステップごとにブランチを切って**、各段階の成果物をリポジトリに残す。

ステップごとの「口頭補足（C言語の場合）」の囲みは、実演で C 言語との対応を話すためのものである。一覧は [c-vs-rust.md](c-vs-rust.md) にまとめてある。

## 1. この題材について

選択ソートは、「残りの中から最小の要素を**選んで**、先頭に置く」ことを繰り返す整列である。

1. `selection_sort`：長さが2未満なら何もしない。そうでなければ、位置 `i` を先頭から1つずつ進めて、`i` 以降で最小の要素の位置 `min` を `find_min` で探し、`i` と入れ替える（`swap`）。`i` までが整列済みになる。
2. `find_min`：`from` 以降を端から調べて、いちばん小さい要素の位置を返す。

例（`[3, 1, 2]`）：`i = 0` で最小は `1`（位置1）なので入れ替えて `[1, 3, 2]`。`i = 1` で最小は `2`（位置2）なので入れ替えて `[1, 2, 3]`。

このハンズオンの目的は、選択ソートそのものの理解ではなく、**ツールで品質を点検する流れ**である。コードの中身が分からなくても、ツールが何を見つけ、何を見つけないかは体験できる。なお、選択ソートは、要素数 $n$ に対して、比較が $n(n-1)/2$ 回かかる $O(n^2)$ の整列で、実用には向かない。ステップ7では、その増え方を測って確かめる。

## 2. 全体の流れと時間配分

|時間|ステップ|やること|ブランチ|
|-|-|-|-|
|1.5分|0|作業ディレクトリを作り、`git init`|`main`|
|2分|1|粗削り版を置いてコンパイル、コミット|`step1-draft`|
|2.5分|2|`cargo fmt` → `git diff` で before/after|`step2-format`|
|3.5分|3|`cargo clippy` の指摘を読み、直して反映|`step3-lint`|
|2.5分|4|最初のテストを実行 → **失敗する**|`step4-test`|
|2分|5|原因を直す → `git diff` → テストが通る|`step5-fix`|
|4分|6|`cargo llvm-cov`：通っても行 **94.74%** → テストを足して100%|`step6-coverage`|
|2分|まとめ|ブランチ一覧と、今日の学びの確認|`main`|
|（予備）|7|ランダムテストと、標準ライブラリの `sort` との比較ベンチマーク|`step7-random-bench`|

合計20分。各ステップの最後にコミットし、次のステップの最初に `git switch -c` で新しいブランチを切る。**つまずいたら、そのステップのブランチ名を `git switch` すれば、正解の状態に戻れる**（「6. 困ったとき」を参照）。

### C 言語版とのツール対応

|目的|C 言語版|Rust 版|
|-|-|-|
|コンパイラの警告|`gcc -Wall -Wextra`|`RUSTFLAGS="-D warnings" cargo build`|
|フォーマッタ|`clang-format`|`cargo fmt`（`rustfmt.toml`）|
|リンタ|`clang-tidy -checks='*'`|`cargo clippy`（`Cargo.toml` の `[lints]`、pedantic・nursery も有効）|
|テスト|`assert` を使った自作 `main`|`#[test]` と `cargo test`（`tests/` に置く）|
|カバレッジ|`gcov`／`lcov`（行・分岐）|`cargo llvm-cov`（行・リージョン・関数。分岐は nightly のみ）|
|ランダムテスト|`qsort` と比較|標準の `sort` と比較（乱数は自前の xorshift）|
|ベンチマーク|`clock_gettime`|`std::time::Instant`（`--release` で実行）|

## 3. 事前準備（配布物と環境）

配布物は、このリポジトリの `kit/` である。この版で使うのは `kit/step0/`（共通）と `kit/selection/`。

|ファイル|内容|
|-|-|
|`kit/step0/`|共通の設定（`Cargo.toml`、`rustfmt.toml`、`.gitignore`）|
|`kit/selection/step1/`、`step3/`〜`step7/`|各ステップで使うファイル（`cp -r` で作業ディレクトリに重ねる。ステップ2は `cargo fmt` を実行するだけなので、ファイルはない）|
|`kit/check-env.sh`|ツールがそろっているかの点検|
|`kit/demo-auto.sh`|全工程を自動再生（リハーサル・非常用）。`bash kit/demo-auto.sh selection <作業ディレクトリ>`|
|`sample-logs/selection/`|リハーサルで得た実行ログ（この資料に載せたものと同じ）|

Rust・rustfmt・clippy・cargo-llvm-cov の導入手順と、`check-env.sh` による点検は、[マージソート版の「3. 事前準備」](handson-merge.md#3-事前準備配布物と環境)と同じである（Rust 1.81 以上、C のリンカ `cc` が必要）。事前に各自で1回だけ：

```
git clone https://github.com/keith-river/se-handson-rust.git ~/se-handson-rust
bash ~/se-handson-rust/kit/check-env.sh
git config --global user.name  "あなたの名前"
git config --global user.email "you@example.com"
```

`check-env.sh` の最後に `準備完了` と出れば完了である。

## 4. 台本

以降のコマンドは、すべて作業ディレクトリ `~/se-handson` で行う。出力は、リハーサル（Rust 1.97.0、色なし）で実際に出たものである。ビルド先のハッシュ（`se_handson-1433e34d1d40ae3f` など）、スレッド番号、実行時間は、環境で変わる。

### ステップ0（1.5分）作業ディレクトリと git の準備

話すこと：作業場所を固定する。ここにだけファイルを置き、変更の履歴を git に残す。ビルドで自動的にできる `target/` は `.gitignore` に書いて、履歴に入れない。

> **口頭補足（C言語の場合）**：「ここは、作業場所と変更の履歴（git）を整える場面です。C 言語でも Rust でも、変更を履歴に残し、前後の差分を根拠に品質を点検できる状態にすることは、客観的な指摘を得る前提として同じです。」
>
> 補足：C 版は `.clang-format` と `.gitignore` を置きましたが、Rust は、ビルド・テスト・依存管理を1つにまとめた `cargo` があるので、プロジェクト定義（`Cargo.toml`）に、リンタの設定（`[lints]`）まで書きます。Makefile や CMake は要りません。評価観点の違いはありません。

```
export KIT_DIR=~/se-handson-rust/kit
mkdir ~/se-handson && cd ~/se-handson
git init -b main
cp -r $KIT_DIR/step0/. .
git add -A
git commit -m "chore: Cargo.toml、rustfmt.toml、.gitignore を追加"
git log --oneline
```

```
$ git log --oneline
9680039 chore: Cargo.toml、rustfmt.toml、.gitignore を追加
(終了コード: 0)
```

`Cargo.toml` の `[lints]` が、リンタ（clippy）の設定である。既定のチェックに加えて、厳格な `pedantic` と、実験的な `nursery` を有効にしてある。`rustfmt.toml` は、チームの規約（1行80桁）である。

### ステップ1（2分）粗削り版を書く

話すこと：最初のコードは、動くかどうかも分からない「粗削り」でよい。まずコンパイラの警告を見て、コミットする。字下げもそろっていない。**選択ソートの中身（最小を探して入れ替える）が読めれば十分**で、細かい書き方の良し悪しは、後のステップでツールに指摘してもらう。

> **口頭補足（C言語の場合）**：「ここはコンパイラの警告を使う場面で、言語の違いはあっても、ソフトウェア品質の特に“機械的に分かる基本的な誤り（未使用・未定義・型や所有権の不整合）”を、ツールで分析し、客観的な指摘を得ることは本質的に同じです。C 言語では `gcc -Wall -Wextra` を使います。」
>
> 補足：Rust のコンパイラは、C よりずっと多くを、コンパイル時に調べます。所有権と借用の規則で、解放後の利用やデータ競合が**コンパイルエラー**になり、配列の範囲外アクセスは、未定義動作ではなく**パニック（異常終了）**になります。そのため、C では clang-tidy やサニタイザで調べる種類の問題の多くが、ここで片付きます。ただし、**整数のオーバーフローは、デバッグビルドではパニックですが、リリースビルドでは既定で折り返す**ので、注意が必要です（この題材では、`n - 1` のような引き算が、ステップ6の補足で効いてきます）。`RUSTFLAGS="-D warnings"` は、警告を失敗扱いにする指定で、gcc の `-Werror` に相当します（C 版では使っていません）。
>
> どちらも「警告が出ない＝正しい」ではない点が重要です。外側のループの回数の誤りは、どちらでも見つかりません。

```
git switch -c step1-draft
cp -r $KIT_DIR/selection/step1/. .
cat src/lib.rs          # bat src/lib.rs でもよい
RUSTFLAGS="-D warnings" cargo build
git add -A
git commit -m "feat: 選択ソート粗削り版"
```

```
$ RUSTFLAGS="-D warnings" cargo build
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.15s
(終了コード: 0)
```

**警告は出ない。つまり、コンパイラを通ったことは正しさを保証しない**（後のステップで効いてくる）。

### ステップ2（2.5分）フォーマッタ：cargo fmt

話すこと：見た目の整形は機械に任せる。**整形しただけで挙動は変わらない**ことを、差分で確かめる。

> **口頭補足（C言語の場合）**：「ここはフォーマッタを使う場面で、言語の違いはあっても、ソフトウェア品質の特に“書式の一貫性（読みやすさ、レビューのしやすさ）”を、ツールで機械的に整え、差分で客観的に確かめることは本質的に同じです。C 言語では `clang-format` を使います。」
>
> 補足：評価観点は同じですが、「規約を決める手間」が違います。`clang-format` はインデント幅や波括弧の位置など設定項目が多く、チームで規約を決める必要があります。`rustfmt`（`cargo fmt`）は Rust 公式の整形で、設定はほぼ行の長さだけ（インデントは4スペース固定）なので、規約をめぐる議論がほとんど要りません。

```
git switch -c step2-format
cargo fmt
git diff
```

```
$ git diff
diff --git a/src/lib.rs b/src/lib.rs
index 31be7d2..56723f6 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,24 +1,24 @@
 pub fn selection_sort(a: &mut Vec<i32>) {
-let n = a.len();
-if n < 2 {
-return;
-}
-for i in 0..n - 2 {
-let min = find_min(a, i);
-if min != i {
-let tmp = a[i];
-a[i] = a[min];
-a[min] = tmp;
-}
-}
+    let n = a.len();
+    if n < 2 {
+        return;
+    }
+    for i in 0..n - 2 {
+        let min = find_min(a, i);
+        if min != i {
+            let tmp = a[i];
+            a[i] = a[min];
+            a[min] = tmp;
+        }
+    }
 }
 
 fn find_min(a: &Vec<i32>, from: usize) -> usize {
-let mut min = from;
-for j in from + 1..a.len() {
-if a[j] < a[min] {
-min = j;
-}
-}
-min
+    let mut min = from;
+    for j in from + 1..a.len() {
+        if a[j] < a[min] {
+            min = j;
+        }
+    }
+    min
 }
(終了コード: 0)
```

字下げだけが変わった。**本当に空白だけの変更か**は、空白を無視した差分で確かめる：

```
git diff -w
```

```
$ git diff -w
(終了コード: 0)
```

出力が空なので、空白以外は変わっていない。整形だけで1つのコミットにする。

```
git add -A
git commit -m "style: cargo fmt を適用（整形のみ）"
```

### ステップ3（3.5分）リンタ：clippy

話すこと：clippy は、コンパイルは通るが「直したほうがよい書き方」や、「間違いの兆候」を指摘する。指摘は事実だが、**直すかどうかは人が決める**。今回の指摘は3件で、どれも直す。

> **口頭補足（C言語の場合）**：「ここはリンタ（静的解析ツール）を使う場面で、言語の違いはあっても、ソフトウェア品質の特に“保守性・可読性・不具合の兆候”を、メトリクスのツールで分析し、客観的な指摘を得ることは本質的に同じです。C 言語では `clang-tidy` を使います。」
>
> 補足：指摘の中身には違いがあります。C 版の clang-tidy は、メモリ・初期化・型の安全性や、識別子の長さに関わる指摘が中心でした。Rust は、コンパイラがそれらを先に止めるので、clippy は、**書き方（イディオム）、性能、小さな間違いの兆候**が中心になります。今回も、手作業の入れ替え（`manual_swap`）、`&Vec` で受ける書き方（`ptr_arg`）、説明の欠落（`missing_docs_in_private_items`）で、メモリの安全性は出てきません。
>
> 共通するのは、全部有効にすると目的に合わない指摘も出ることです。1件ずつ「直す・見送る」を決めて、理由を残す作業は、どちらでも同じです。今回は3件とも直しますが、見送る場合は、Rust では、理由を**コードの中に `#[expect(..., reason = "...")]` として書き残せます**（マージソート版のステップ3に、その例がある）。

```
git switch -c step3-lint
cargo clippy --all-targets
```

```
$ cargo clippy --all-targets
    Checking se_handson v0.1.0 (~/se-handson)
warning: this looks like you are swapping elements of `a` manually
  --> src/lib.rs:9:13
   |
 9 | /             let tmp = a[i];
10 | |             a[i] = a[min];
11 | |             a[min] = tmp;
   | |_________________________^ help: try: `a.swap(i, min);`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#manual_swap
   = note: `-W clippy::manual-swap` implied by `-W clippy::all`
   = help: to override `-W clippy::all` add `#[allow(clippy::manual_swap)]`

warning: writing `&Vec` instead of `&[_]` involves a new object where a slice will do
  --> src/lib.rs:16:16
   |
16 | fn find_min(a: &Vec<i32>, from: usize) -> usize {
   |                ^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#ptr_arg
   = note: `-W clippy::ptr-arg` implied by `-W clippy::all`
   = help: to override `-W clippy::all` add `#[allow(clippy::ptr_arg)]`
help: change this to
   |
16 - fn find_min(a: &Vec<i32>, from: usize) -> usize {
16 + fn find_min(a: &[i32], from: usize) -> usize {
   |

warning: missing documentation for a function
  --> src/lib.rs:16:4
   |
16 | fn find_min(a: &Vec<i32>, from: usize) -> usize {
   |    ^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#missing_docs_in_private_items
   = note: requested on the command line with `-W clippy::missing-docs-in-private-items`

warning: `se_handson` (lib) generated 3 warnings (1 duplicate) (run `cargo clippy --fix --lib -p se_handson -- ` to apply 1 suggestion)
warning: `se_handson` (lib test) generated 2 warnings (1 duplicate)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
(終了コード: 0)
```

読み方：1件目は、`tmp` を使った手作業の入れ替えが、標準の `a.swap(i, min)` で書けるという指摘（`manual_swap`）。2件目は、`&Vec<i32>` ではなく、スライス `&[i32]` で受ければ、配列でも `Vec` でも渡せるという指摘（`ptr_arg`）。3件目は、`find_min` に説明（ドキュメントコメント）がないという指摘（`missing_docs_in_private_items`。公開されている `selection_sort` は対象外）。

一度に直してから、もう一度実行する。配布物の `step3` は、3件とも直したものである：

```
cp -r $KIT_DIR/selection/step3/. .
cargo clippy --all-targets
git diff
```

```
$ cargo clippy --all-targets
    Checking se_handson v0.1.0 (~/se-handson)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.04s
(終了コード: 0)
```

```
$ git diff
diff --git a/src/lib.rs b/src/lib.rs
index 56723f6..1422a25 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,4 +1,7 @@
-pub fn selection_sort(a: &mut Vec<i32>) {
+//! 選択ソート。
+
+/// 整数のスライスを昇順に整列する。
+pub fn selection_sort(a: &mut [i32]) {
     let n = a.len();
     if n < 2 {
         return;
@@ -6,14 +9,13 @@ pub fn selection_sort(a: &mut Vec<i32>) {
     for i in 0..n - 2 {
         let min = find_min(a, i);
         if min != i {
-            let tmp = a[i];
-            a[i] = a[min];
-            a[min] = tmp;
+            a.swap(i, min);
         }
     }
 }
 
-fn find_min(a: &Vec<i32>, from: usize) -> usize {
+/// `a[from..]` のうち、最小の要素の添字を返す。
+fn find_min(a: &[i32], from: usize) -> usize {
     let mut min = from;
     for j in from + 1..a.len() {
         if a[j] < a[min] {
(終了コード: 0)
```

指摘が0件になった。入れ替えが1行になり、引数はスライス（`&mut [i32]`、`&[i32]`）になり、説明が付いた。**ロジックは変えていない**（外側のループの回数 `n - 2` もそのままで、これがバグである。clippy は見つけない）。

補足：**1件直すと、次の指摘が現れることがある**。たとえば、`find_min` の引数だけを `&[i32]` に直すと、これまで `find_min` に `&Vec` を渡していたために出なかった、`selection_sort` の `&mut Vec<i32>` の指摘（`ptr_arg`）が新しく出る（実際に確認した）。リントは、0件になるまで繰り返し実行する。

```
git add -A
git commit -m "refactor: clippy の指摘に対応（swap、スライス化、ドキュメント）"
```

### ステップ4（2.5分）テストを書く：ここで落ちる

話すこと：ここまでの道具（コンパイラ・整形・リント）は、どれもコードの「形」しか見ていない。**動かして結果を確かめる**には、テストが要る。最初のテストは、3要素 `[3, 1, 2]` を整列して `[1, 2, 3]` になるか、である。

> **口頭補足（C言語の場合）**：「ここはテストを使う場面で、言語の違いはあっても、ソフトウェア品質の特に“機能の正しさ（仕様どおりに動くか）”を、実際に動かして客観的に確かめることは本質的に同じです。C 言語では `assert` と `memcmp` で自作のテストを書きます。ここで初めて、整形もリントも見つけられなかった不具合が見つかります。」
>
> 補足：テストを書く道具が違います。C 版の `assert` は、失敗するとプログラムが異常終了して（終了コード134）、何が違ったかは自分で調べます。Rust は、`#[test]` を付けた関数を `cargo test` が集めて実行し、`assert_eq!` の失敗は、期待値と実際の値を `left`／`right` で並べて表示します。1つのテストが落ちても、残りは続きます（終了コードは101）。
>
> また、C では範囲外アクセスなどの未定義動作によって、不具合があるのにテストが「たまたま通る」ことがあります。Rust では、範囲外はパニックとして表に出るので、テストの結果が安定しやすい傾向があります。

```
git switch -c step4-test
cp -r $KIT_DIR/selection/step4/. .
cat tests/selection_sort.rs
cargo test
```

```
$ cargo test
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.24s
     Running unittests src/lib.rs (target/debug/deps/se_handson-1433e34d1d40ae3f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/selection_sort.rs (target/debug/deps/selection_sort-115a1a9748c14c2a)

running 1 test
test three_elements_get_sorted ... FAILED

failures:

---- three_elements_get_sorted stdout ----

thread 'three_elements_get_sorted' (1629) panicked at tests/selection_sort.rs:7:5:
assertion `left == right` failed
  left: [1, 3, 2]
 right: [1, 2, 3]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    three_elements_get_sorted

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test selection_sort`
(終了コード: 101)
```

テストが**失敗した**（終了コード101）。`left` が実際の結果 `[1, 3, 2]`、`right` が期待値 `[1, 2, 3]` である。**先頭の `1` は正しい位置にあるのに、後ろの2つが入れ替わっていない**。整形でも、リントでも、コンパイラの警告でも見つからなかった、実際の不具合である。

ヒント（学生に考えさせる）：「選択ソートは、位置 `i` を何番目まで進める必要があるか」。要素が3個なら、`i = 0` と `i = 1` の2回が要る（最後の1個は、残りが1つなので動かさなくてよい）。コードは `0..n - 2` で、何回回るか？

```
git add -A
git commit -m "test: 最初のテストを追加（失敗する）"
```

### ステップ5（2分）修正する

話すこと：原因は、外側のループの回数である。`0..n - 2` は、`n = 3` のとき `0..1`、つまり `i = 0` の1回しか回らない。`i = 1`（最後の1組）が整列されない。`0..n - 1` に直す。

> **口頭補足（C言語の場合）**：「ここは欠陥を直して、その差分で確かめる場面です。言語が違っても、ツールの客観的な指摘（失敗したテスト）を根拠に修正して、変更の前後を `git diff` で追跡できることは、本質的に同じです。」
>
> 補足：C 版は、`NULL` や要素数0〜1の入力を `if` で調べて `return` する修正も入れました。Rust では、スライスは `NULL` になれず（「値がないかもしれない」は `Option` で明示する）、空のスライスも通常の値として扱えるので、その修正は要りません。なお、Rust では、`n - 1` のような **`usize`（符号なし整数）の引き算は、`n` が 0 のとき、デバッグビルドでパニック（`attempt to subtract with overflow`）** になります。この題材では、先頭の `if n < 2 { return; }` が、その保護にもなっています（ステップ6で確かめます）。

```
git switch -c step5-fix
cp -r $KIT_DIR/selection/step5/. .
git diff
```

```
$ git diff
diff --git a/src/lib.rs b/src/lib.rs
index 1422a25..375431b 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -6,7 +6,7 @@ pub fn selection_sort(a: &mut [i32]) {
     if n < 2 {
         return;
     }
-    for i in 0..n - 2 {
+    for i in 0..n - 1 {
         let min = find_min(a, i);
         if min != i {
             a.swap(i, min);
(終了コード: 0)
```

```
cargo test
```

```
$ cargo test
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.12s
     Running unittests src/lib.rs (target/debug/deps/se_handson-1433e34d1d40ae3f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/selection_sort.rs (target/debug/deps/selection_sort-115a1a9748c14c2a)

running 1 test
test three_elements_get_sorted ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests se_handson

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

(終了コード: 0)
```

テストが通った。

```
git add -A
git commit -m "fix: 外側ループの回数を修正（最後の1組が未整列）"
```

### ステップ6（4分）カバレッジ：テストが通っても安心できない

話すこと：「テストが通った」は「テストが実行した範囲で通った」にすぎない。**どの行が一度も実行されていないか**を調べる。このチームの規約は、行カバレッジ100%である（`--fail-under-lines 100`）。

> **口頭補足（C言語の場合）**：「ここはカバレッジの計測を使う場面で、言語の違いはあっても、ソフトウェア品質の特に“テストの網羅度（テストが何を確かめていないか）”を、ツールで分析し、客観的な指摘を得ることは本質的に同じです。C 言語では `gcov` と `lcov` を使います。」
>
> 補足：評価観点に違いがあります。C の `gcov` は、行・分岐・関数の3つを出し、`-b` で「分岐を一度でも通ったか」まで分かります。Rust の `cargo llvm-cov` は、行・**リージョン**・関数を出します。リージョンは、`if` の各側や、`&&` の右側といった、制御の流れが分かれる式の範囲で、分岐に近い役割を果たします。本物の**分岐カバレッジは、nightly 版の Rust でのみ**使えます（実験的）。また、集計の粒度が違うので、同じ題材でも、数値は言語をまたいで単純には比べられません。
>
> しきい値の扱いも違います。`cargo llvm-cov` は `--fail-under-lines` などで、下回ったら失敗（終了コード1）にできます。C 版のツールには、しきい値の標準がありません（CI などで別に決めます）。どちらも、カバレッジ100%は正しさの保証ではなく、「実行されたか」しか見ていない点は同じです。

```
git switch -c step6-coverage
cargo llvm-cov --fail-under-lines 100
```

```
$ cargo llvm-cov --fail-under-lines 100
info: cargo-llvm-cov currently setting cfg(coverage); you can opt-out it by passing --no-cfg-coverage
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.20s
     Running unittests src/lib.rs (target/llvm-cov-target/debug/deps/se_handson-1433e34d1d40ae3f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/selection_sort.rs (target/llvm-cov-target/debug/deps/selection_sort-115a1a9748c14c2a)

running 1 test
test three_elements_get_sorted ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Filename                    Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover    Branches   Missed Branches     Cover
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
~/se-handson/src/lib.rs          30                 2    93.33%           2                 0   100.00%          19                 1    94.74%           0                 0         -
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
TOTAL                            30                 2    93.33%           2                 0   100.00%          19                 1    94.74%           0                 0         -
(終了コード: 1)
```

テストは通ったのに、行カバレッジは **94.74%**（19行中、1行が未実行。Rust 1.100.1 では 89.47%、19行中2行）で、規約の100%に届かず、終了コード1で失敗する。表は横に長い（`Regions`＝リージョン、`Functions`＝関数、`Lines`＝行）。どの行かは、`report --text` で見る（行の左の数字が実行回数で、`0` が一度も実行されていない行）：

```
cargo llvm-cov report --text
```

```
$ cargo llvm-cov report --text
    1|       |//! 選択ソート。
    2|       |
    3|       |/// 整数のスライスを昇順に整列する。
    4|      1|pub fn selection_sort(a: &mut [i32]) {
    5|      1|    let n = a.len();
    6|      1|    if n < 2 {
    7|      0|        return;
    8|      1|    }
    9|      2|    for i in 0..n - 1 {
                           ^1
   10|      2|        let min = find_min(a, i);
   11|      2|        if min != i {
   12|      2|            a.swap(i, min);
   13|      2|        }
                      ^0
   14|       |    }
   15|      1|}
   16|       |
   17|       |/// `a[from..]` のうち、最小の要素の添字を返す。
   18|      2|fn find_min(a: &[i32], from: usize) -> usize {
   19|      2|    let mut min = from;
   20|      3|    for j in from + 1..a.len() {
                           ^2
   21|      3|        if a[j] < a[min] {
   22|      2|            min = j;
   23|      2|        }
                      ^1
   24|       |    }
   25|      2|    min
   26|      2|}

(終了コード: 0)
```

見るところは2つある。

- **7行目の `return;`**：実行回数が `0`。要素数が0や1の入力を、一度も試していない。
- **13行目の下の `^0`**：行の下に出る `^` は、その行の中の**リージョン**の実行回数である。ここは、`if min != i` が**偽になった（すでに正しい位置にあって入れ替えない）場面が一度もない**ことを表す。行としては、13行目は閉じ括弧なので、行カバレッジには現れない。

`[3, 1, 2]` の1件だけでは、「すでに最小が先頭にある」場面も、「要素が少なすぎる」場面も、起きなかった。昇順のもの、逆順のもの、負数と重複を含むもの、要素2個・1個・0個のテストを足す。

```
cp -r $KIT_DIR/selection/step6/. .
git diff --stat
```

```
$ git diff --stat
 tests/selection_sort.rs | 42 ++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 42 insertions(+)
(終了コード: 0)
```

```
cargo llvm-cov --fail-under-lines 100
```

```
$ cargo llvm-cov --fail-under-lines 100
info: cargo-llvm-cov currently setting cfg(coverage); you can opt-out it by passing --no-cfg-coverage
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.21s
     Running unittests src/lib.rs (target/llvm-cov-target/debug/deps/se_handson-1433e34d1d40ae3f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/selection_sort.rs (target/llvm-cov-target/debug/deps/selection_sort-115a1a9748c14c2a)

running 7 tests
test already_sorted_stays_sorted ... ok
test empty ... ok
test mixed_with_negatives_and_duplicates ... ok
test reversed_becomes_sorted ... ok
test one_element ... ok
test three_elements_get_sorted ... ok
test two_elements ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Filename                    Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover    Branches   Missed Branches     Cover
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
~/se-handson/src/lib.rs          30                 0   100.00%           2                 0   100.00%          19                 0   100.00%           0                 0         -
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
TOTAL                            30                 0   100.00%           2                 0   100.00%          19                 0   100.00%           0                 0         -
(終了コード: 0)
```

行・リージョン・関数とも100%になり、終了コードも 0 になった。（`cargo llvm-cov report --text` で、`0` の行や `^0` がなくなったことも確かめられる。）

```
$ cargo llvm-cov report --text
    1|       |//! 選択ソート。
    2|       |
    3|       |/// 整数のスライスを昇順に整列する。
    4|      7|pub fn selection_sort(a: &mut [i32]) {
    5|      7|    let n = a.len();
    6|      7|    if n < 2 {
    7|      2|        return;
    8|      5|    }
    9|     16|    for i in 0..n - 1 {
                           ^5
   10|     16|        let min = find_min(a, i);
   11|     16|        if min != i {
   12|      9|            a.swap(i, min);
   13|      9|        }
                      ^7
   14|       |    }
   15|      7|}
   16|       |
   17|       |/// `a[from..]` のうち、最小の要素の添字を返す。
   18|     16|fn find_min(a: &[i32], from: usize) -> usize {
   19|     16|    let mut min = from;
   20|     39|    for j in from + 1..a.len() {
                           ^16
   21|     39|        if a[j] < a[min] {
   22|     15|            min = j;
   23|     24|        }
   24|       |    }
   25|     16|    min
   26|     16|}

(終了コード: 0)
```

```
git add -A
git commit -m "test: 未実行の経路を網羅するテストを追加（行カバレッジ100%）"
```

補足1（**行と、リージョンの違い**。Rust 1.97.0 での結果で、1.100.1 では再現しない可能性が高い。末尾の「7. 他の版から変えた点」を参照）：テストが `[3, 1, 2]` と空配列（`empty`）の2件だけだったら、どうなるか。実際に確かめると、**行は100%になって規約を満たす（終了コード0）のに、リージョンは96.67%のまま**だった（`if min != i` が偽になる場面が、まだないため）：

```
$ cargo llvm-cov --fail-under-lines 100
（途中省略）

Filename                    Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover    Branches   Missed Branches     Cover
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
~/se-handson/src/lib.rs          30                 1    96.67%           2                 0   100.00%          19                 0   100.00%           0                 0         -
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
TOTAL                            30                 1    96.67%           2                 0   100.00%          19                 0   100.00%           0                 0         -
(終了コード: 0)
```

行だけをしきい値にすると、このすき間を見逃す。リージョンで見ると、終了コード1になって気づける（`--fail-under-regions 100`）：

```
$ cargo llvm-cov --fail-under-regions 100
（途中省略）

Filename                    Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover    Branches   Missed Branches     Cover
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
~/se-handson/src/lib.rs          30                 1    96.67%           2                 0   100.00%          19                 0   100.00%           0                 0         -
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
TOTAL                            30                 1    96.67%           2                 0   100.00%          19                 0   100.00%           0                 0         -
(終了コード: 1)
```

C の `gcov -b` が「分岐を通ったか」まで見るのと同じ役割である。チームで、**何のカバレッジをしきい値にするかを決める**必要がある。

補足2（**バグ入りの版でも、通るテストが多い**）：ステップ4の、バグ入りのコード（`0..n - 2`）に、いまの7件のテストをかけると、**5件は通り、落ちるのは2件だけ**（`three_elements_get_sorted` と `two_elements`）だった。5要素の逆順や、6要素の混在でさえ、バグ入りで通る（最後の1組が、たまたま、すでに正しい位置にあるため）。**テストが通った件数は、品質の目安にならない**。どんな入力を選ぶかで、見つかるかどうかが決まる。

補足3（**カバレッジ100%は、正しさの保証ではない**）：実行されたかどうかしか見ていない。先頭の `if n < 2 { return; }` を消すと、未実行だった `return` の行がなくなるので、行カバレッジの数字の上では不足が消えるが、空配列では `n - 1` がパニックする（`attempt to subtract with overflow`）。実際に、`empty` のテストが落ちた。**数値を満たすためにコードを削るのではなく、テストで確かめる**。

### まとめ（2分）

```
git switch main
git merge --ff-only step6-coverage
git log --oneline --graph --all --decorate
git branch -v
```

```
$ git log --oneline --graph --all --decorate
* 809d00a (step7-random-bench) test: ランダムテストとベンチマークを追加
* ec315ed (HEAD -> main, step6-coverage) test: 未実行の経路を網羅するテストを追加（行カバレッジ100%）
* f393c7a (step5-fix) fix: 外側ループの回数を修正（最後の1組が未整列）
* 5ce3b00 (step4-test) test: 最初のテストを追加（失敗する）
* c542db6 (step3-lint) refactor: clippy の指摘に対応（swap、スライス化、ドキュメント）
* ccbb8b4 (step2-format) style: cargo fmt を適用（整形のみ）
* 868817f (step1-draft) feat: 選択ソート粗削り版
* 9680039 chore: Cargo.toml、rustfmt.toml、.gitignore を追加
(終了コード: 0)
```

> **口頭補足（C言語の場合）**：「今日は、言語は Rust でしたが、点検の流れは C と同じです。静的に調べる（コンパイラ・フォーマッタ・リンタ）、動かして調べる（テスト）、調べた範囲を測る（カバレッジ）という3つの役割で、各ツールが何を見つけ、何を見つけられないかを確かめました。道具が変わっても、この役割分担を押さえておけば、他の言語でも同じ考え方で客観的な指摘を得られます。」
>
> 言語・ツール間の違いは、[c-vs-rust.md](c-vs-rust.md) に表でまとめてあります。

話すこと：ステップごとに残したブランチを見ると、「何をしたら何が変わったか」が全部たどれる。実験のレポートも、この履歴と `git diff` を根拠にして書く。差分を見るのはいつでもできる：

```
git diff step1-draft step3-lint     # 粗削り版 → リント反映版
git diff step4-test step5-fix       # 修正の前後（バグ修正）
git diff -w step1-draft step2-format
```

### ステップ7（予備／各自）ランダムテストと、標準ライブラリとの比較

時間が余ったとき、または各自で試す。固定のテストでは試せない入力を、乱数で大量に作って、標準の `sort` と比べる。さらに、データサイズを変えて実行時間を測り、標準の `sort` と比べる。

> **口頭補足（C言語の場合）**：「ここはランダムテストと性能測定の場面で、言語の違いはあっても、ソフトウェア品質の特に“思いつかない入力への耐性（堅牢性）”と“性能（計算量）”を、ツールで客観的に確かめることは本質的に同じです。C 言語では `qsort` と比べ、`clock_gettime` で時間を測ります。」
>
> 補足：Rust には、性質を満たすか大量に確かめるクレート（`proptest`、`quickcheck`）や、計測のクレート（`criterion`）が一般的ですが、ここでは標準機能（自前の xorshift、`std::time::Instant`）だけで最小限に書いています（外部クレートの取得が要らない）。
>
> 測定では、**必ず `--release` を付けます**。デバッグビルドは最適化がなく、桁違いに遅いからです（C の `-O2` に当たります）。絶対値ではなく、データが2倍になったときの増え方で比べます（約4倍なら $O(n^2)$）。

```
git switch -c step7-random-bench
cp -r $KIT_DIR/selection/step7/. .
cargo test --test selection_sort_random -- --nocapture
cargo run --release --example selection_bench
```

```
$ cargo test --test selection_sort_random -- --nocapture
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.21s
     Running tests/selection_sort_random.rs (target/debug/deps/selection_sort_random-494479655e43c199)

running 1 test
trials = 10000, failures = 0
test random_inputs_match_std_sort ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

(終了コード: 0)
```

```
$ cargo run --release --example selection_bench
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `release` profile [optimized] target(s) in 0.26s
     Running `target/release/examples/selection_bench`
size,selection_sort,std_sort
1000,0.000249,0.000007
2000,0.000904,0.000017
4000,0.003360,0.000039
8000,0.012857,0.000090
16000,0.049611,0.000202
32000,0.201692,0.000407
64000,0.772220,0.000906
(終了コード: 0)
```

読み取れること：

- ランダムテストは、10,000通りで失敗0件。修正後のコードは、標準の `sort` と同じ結果になった。**もし、このテストをステップ4の前（バグ入りのコード）に走らせていたら、10,000回中4,523回失敗した**（乱数の種を固定しているので、同じ値になる）。固定のテスト7件のうち5件が通ったバグを、ランダムテストは一発で見つける。
- データが**2倍になると、時間は約4倍**（1,000件で0.00025秒、2,000件で0.0009秒、…、64,000件で0.77秒）。$O(n^2)$ の増え方である。マージソートは10倍で約10〜13倍だった。
- **標準の `sort` は、はるかに速く、差はサイズとともに開く**（1,000件で約35倍、64,000件で約850倍）。選択ソートは、実用には向かない。
- 測定値は環境で変わる。

## 5. 振り返り：今日の道具が見つけたこと

|ステップ|道具|見つけたこと|見つけられなかったこと|
|-|-|-|-|
|1|`cargo build`（`-D warnings`）|（警告なし）|外側のループの回数の誤り|
|2|`cargo fmt`|見た目の不揃い|挙動|
|3|`cargo clippy`|手作業の入れ替え、`Vec` で受ける書き方、説明の欠落|外側のループの回数の誤り|
|4|`cargo test`|3要素が整列されないこと（バグ）|試していない入力の不具合|
|6|`cargo llvm-cov`|テストが実行していない行（`return`）とリージョン（入れ替えなし）|実行された行が正しいか|
|7|ランダムテスト|固定のテストで思いつかない入力の不具合（バグ入りなら4,523件）|（修正後のコードでは見つからなかった）|

## 6. 困ったとき

- 途中で手が止まったら、そのステップの**ブランチ名を指定して正解に戻る**：
  ```
  git switch step3-lint        # 未コミットの変更があると拒否される。その場合は下の2行
  git restore .                # 作業中の変更を捨てる（戻せない）
  git switch step3-lint
  ```
- どうしても進まない場合や、デモを一気に見せたい場合は、自動再生を使う（完成版のリポジトリが全ブランチ入りでできる）：
  ```
  bash ~/se-handson-rust/kit/demo-auto.sh selection ~/se-handson-demo-selection
  ```
  新しいディレクトリを作り、ステップ0〜7をすべて自動で実行して、同じブランチを作る。作業ディレクトリを省略すると `~/se-handson-rust-demo-selection` に作る。既に同じ名前のディレクトリがあると中断するので、別の場所を指定するか、削除してからやり直す。
- `Author identity unknown` と出てコミットできない：`git config --global user.name "名前"` と `git config --global user.email "you@example.com"` を設定する。
- `error: no such command: llvm-cov`：`cargo install cargo-llvm-cov --locked` が済んでいない。
- `error: ... llvm-tools` や、`llvm-profdata` が見つからない：`rustup component add llvm-tools-preview` を実行する。
- `linker 'cc' not found`：C のリンカがない（[マージソート版の「3. 事前準備」](handson-merge.md#3-事前準備配布物と環境)を参照）。
- `cargo llvm-cov` が終了コード1で終わるのは、行カバレッジが規約の100%に届かないためで、異常ではない。
- ステップ4で、テストが**通ってしまう**：`src/lib.rs` が、ステップ3の配布物（`0..n - 2` のまま）になっているか確認する。ステップ5の修正（`n - 1`）を、先に入れていないか。

## 7. 他の版から変えた点と、確認してほしい点

- **題材を選択ソートに替えた。** 再帰も、作業用の配列もなく、ループ2つと `swap` だけなので、Rust の初学者にも読みやすい。実験項目と流れは、他の版と同じである。
- **バグを変えた。** C 版は劣化版バブルソート、マージソート版は比較の向き（降順に整列）だった。選択ソート版は、**外側ループの回数が1つ足りず、最後の1組が整列されない**（`0..n - 2`）。コンパイラ・整形・リントでは見つからず、**3要素や2要素の入力でだけ落ちる**。
- **カバレッジの規約は行100%のまま。** C 版の63.64%、Elixir 版の75.00%、マージソート版の81.58%と違い、選択ソート版は94.74%（行）／93.33%（リージョン）で、未実行は `return` の1行（と、入れ替えをしない場面）である。コードが短いので、数値が高く出る。**行は100%でもリージョンが足りない例**（ステップ6の補足1）を、あえて入れた。
- **clippy の指摘は3件で、すべて直す。** マージソート版は、1件を `#[expect(..., reason)]` で見送る例があったが、この版では「直す」に絞った。見送りの練習には、マージソート版を使う。
- **ベンチマークのサイズを変えた。** 選択ソートは $O(n^2)$ なので、1,000〜64,000件の範囲で、2倍ずつ増やして測る（マージソート版は1,000〜1,000万件）。
- **動作確認の範囲。** 全工程を通して、終了コードと件数を確かめたのは、Linux（Ubuntu 24.04、x86_64）上の Rust 1.97.0 のみである。**macOS、WSL、Debian では未確認**である（マージソート版は、Debian［sudo なし］の Rust 1.99.0 で確認済み）。事前に `check-env.sh` で確認してほしい。clippy の文言やカバレッジの表の形式は、版で変わりうる。
- **カバレッジの計測は、作成環境の都合で代用した。** 作成環境からは、rustup のコンポーネント配布先に届かず、`llvm-tools-preview` を入れられなかった。そのため、Rust 1.97.0（LLVM 22）の出力を、LLVM 20 の `llvm-cov`／`llvm-profdata` で集計した（`LLVM_COV`／`LLVM_PROFDATA` で指定）。実機では `llvm-tools-preview`（rustc と同じ LLVM）が使われるので、結果は同じはずだが、表の細部が違う可能性がある。
- **ベンチマークの値**は、環境で変わる。傾向（2倍で約4倍、標準の `sort` のほうが速い）を見る。
- **カバレッジの数値と表示は、Rust の版で変わる。** この版の数値（94.74%）と、`^0` の表示は、Rust 1.97.0 の結果である。**WSL の Rust 1.100.1 では、行 89.47%（19行中2行が未実行：7行目の `return;` と、13行目の閉じ括弧）、リージョン 91.30%（23個中2個が未実行）**だった。新しい版では、`if min != i` の「入れ替えない側」が、`^0` ではなく、13行目の実行回数 `0` として表示される。終了コード（1回目は1、テストを足した後は0）と、流れは同じである。ステップ6の補足1（行は100%でもリージョンが足りない例）は、1.97.0 の動作で、**1.100.1 では再現しない可能性が高い**（未確認）。
