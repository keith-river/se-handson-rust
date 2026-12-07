# ソフトウェア評価 ガイダンス：簡易ハンズオン（Rust・マージソート版・約20分）

> 初学者には、より素朴な題材の[選択ソート版](handson-selection.md)や、C 言語版に最も近い[バブルソート版](handson-bubble.md)もある。流れと実験項目は同じである。

予備実験（0週目）の流れを、**マージソートを題材に**、Rust で手を動かして一周する。ゴールは次の2つである。

- 「書く → 整形 → リント → テスト → 修正 → カバレッジ」という点検の流れを、実際のコマンドと出力で体験する。
- 作業の区切りごとに `git commit` して、ツールが変えた部分を **`git diff` の before/after** で確認する癖をつける。

実験の項目と流れは、C 言語版（バブルソート）と同じである。**言語を Rust に、ツールを Rust 用に置き換え、題材をマージソートに替えた。** git の使い方も同じで、使うのは `init`、`switch -c`、`add`、`commit`、`diff`、`log` だけ。**ステップごとにブランチを切って**、各段階の成果物をリポジトリに残す。

ステップごとの「口頭補足（C言語の場合）」の囲みは、実演で C 言語との対応を話すためのものである。一覧は [c-vs-rust.md](c-vs-rust.md) にまとめてある。

## 1. この題材について

マージソートは、配列を半分に分け、それぞれを整列してから、整列済みの2つを**併合（merge）** して1つにする整列である。

1. `merge_sort`：長さが2未満なら何もしない。そうでなければ、前半と後半に分けて、それぞれに `merge_sort` をかける（再帰）。
2. `merge`：整列済みの `left` と `right` の先頭どうしを比べて、小さいほうから順に `out` へ書き出す。片方が尽きたら、残りをそのまま書き出す。

このハンズオンの目的は、マージソートそのものの理解ではなく、**ツールで品質を点検する流れ**である。コードの中身が分からなくても、ツールが何を見つけ、何を見つけないかは体験できる。

## 2. 全体の流れと時間配分

|時間|ステップ|やること|ブランチ|
|-|-|-|-|
|1.5分|0|作業ディレクトリを作り、`git init`|`main`|
|2分|1|粗削り版を置いてコンパイル、コミット|`step1-draft`|
|2.5分|2|`cargo fmt` → `git diff` で before/after|`step2-format`|
|3.5分|3|`cargo clippy` の指摘を読み、直すものを決めて反映|`step3-lint`|
|2.5分|4|最初のテストを実行 → **失敗する**|`step4-test`|
|2分|5|原因を直す → `git diff` → テストが通る|`step5-fix`|
|4分|6|`cargo llvm-cov`：通っても行 **81.58%** → テストを足して100%|`step6-coverage`|
|2分|まとめ|ブランチ一覧と、今日の学びの確認|`main`|
|（予備）|7|ランダムテストと、標準ライブラリの `sort` との比較ベンチマーク|`step7-random-bench`|

合計20分。各ステップの最後にコミットし、次のステップの最初に `git switch -c` で新しいブランチを切る。**つまずいたら、そのステップのブランチ名を `git switch` すれば、正解の状態に戻れる**（「5. 困ったとき」を参照）。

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

配布物は、このリポジトリの `kit/` である。

|ファイル|内容|
|-|-|
|`kit/step0/`（共通）、`kit/merge/step1/`、`step3/`〜`step7/`|各ステップで使うファイル（`cp -r` で作業ディレクトリに重ねる。ステップ2は `cargo fmt` を実行するだけなので、ファイルはない）|
|`kit/check-env.sh`|ツールがそろっているかの点検|
|`kit/demo-auto.sh`|全工程を自動再生（リハーサル・非常用）。`bash kit/demo-auto.sh merge <作業ディレクトリ>`|
|`sample-logs/merge/`|リハーサルで得た実行ログ（この資料に載せたものと同じ）|

### Rust を入れる

**Rust 1.81 以上**が必要である（動作確認は 1.97.0）。

1. rustup を入れる（管理者権限は不要で、`~/.cargo` に入る）：
   ```
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source ~/.cargo/env
   ```
2. フォーマッタ、リンタ、カバレッジ用のコンポーネントを足す：
   ```
   rustup component add rustfmt clippy llvm-tools-preview
   ```
3. カバレッジの道具を入れる（**コンパイルに1〜3分かかる**ので、事前に済ませる）：
   ```
   cargo install cargo-llvm-cov --locked
   ```
4. C のリンカ（`cc`）が必要である。Mac は `xcode-select --install`、Debian／Ubuntu は `sudo apt install build-essential`。管理者権限がない環境では、管理者に依頼するか、conda の `gcc` を使う。
5. Windows は、WSL（Ubuntu）の中で、上の手順に従うのを勧める。

### 事前に各自で1回だけ

```
git clone https://github.com/keith-river/se-handson-rust.git ~/se-handson-rust
bash ~/se-handson-rust/kit/check-env.sh
git config --global user.name  "あなたの名前"
git config --global user.email "you@example.com"
```

`check-env.sh` は、配布物を一時ディレクトリに置いて、`cargo fmt`、`cargo clippy`、`cargo test`、`cargo llvm-cov` が実際に動くかまで試す。git の `user.name`／`user.email` が設定されているかも点検する（未設定だと、コミットがすべて失敗する）。最後に `準備完了` と出れば完了である。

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
3a148be chore: Cargo.toml、rustfmt.toml、.gitignore を追加
(終了コード: 0)
```

`Cargo.toml` の `[lints]` が、リンタ（clippy）の設定である。既定のチェックに加えて、厳格な `pedantic` と、実験的な `nursery` を有効にしてある。`rustfmt.toml` は、チームの規約（1行80桁）である。

### ステップ1（2分）粗削り版を書く

話すこと：最初のコードは、動くかどうかも分からない「粗削り」でよい。まずコンパイラの警告を見て、コミットする。

> **口頭補足（C言語の場合）**：「ここはコンパイラの警告を使う場面で、言語の違いはあっても、ソフトウェア品質の特に“機械的に分かる基本的な誤り（未使用・未定義・型や所有権の不整合）”を、ツールで分析し、客観的な指摘を得ることは本質的に同じです。C 言語では `gcc -Wall -Wextra` を使います。」
>
> 補足：Rust のコンパイラは、C よりずっと多くを、コンパイル時に調べます。所有権と借用の規則で、解放後の利用やデータ競合が**コンパイルエラー**になり、配列の範囲外アクセスは、未定義動作ではなく**パニック（異常終了）**になります。そのため、C では clang-tidy やサニタイザで調べる種類の問題の多くが、ここで片付きます。ただし、**整数のオーバーフローは、デバッグビルドではパニックですが、リリースビルドでは既定で折り返す**ので、注意が必要です。`RUSTFLAGS="-D warnings"` は、警告を失敗扱いにする指定で、gcc の `-Werror` に相当します（C 版では使っていません）。
>
> どちらも「警告が出ない＝正しい」ではない点が重要です。比較の向きの誤りは、どちらでも見つかりません。

```
git switch -c step1-draft
cp -r $KIT_DIR/merge/step1/. .
cat src/lib.rs          # bat src/lib.rs でもよい
RUSTFLAGS="-D warnings" cargo build
git add -A
git commit -m "feat: マージソート粗削り版"
```

```
$ RUSTFLAGS="-D warnings" cargo build
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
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
```

インデントがそろっていないので、全行が変わったように見える。空白を無視する `-w` を付けると、**差分が1行も出ない**。つまり、整形は空白を変えただけで、コードの中身は同じである。

```
git diff -w
```

```
$ git diff -w
(終了コード: 0)
```

```
git add -A
git commit -m "style: cargo fmt を適用（整形のみ）"
```

### ステップ3（3.5分）リンタ：clippy

話すこと：`Cargo.toml` の設定で、clippy は、既定のチェックに `pedantic`・`nursery` を加えて、広く有効にしてある（C 版の `-checks='*'` に近い）。目的に合わない指摘も出るので、**1件ずつ「直す・直さない」を決めて、理由を残す**ことが大事である。

> **口頭補足（C言語の場合）**：「ここはリンタを使う場面で、言語の違いはあっても、ソフトウェア品質の特に“保守性・可読性・不具合の兆候（コードの臭い）”を、静的解析のツールで分析し、客観的な指摘を得ることは本質的に同じです。C 言語では `clang-tidy` を使います。」
>
> 補足：指摘の性質が違います。`clang-tidy` は、命名、未初期化の変数、ポインタやメモリの扱いなど、C 特有の安全性に関わる指摘が中心です。Rust では、その種の問題はコンパイラが先に止めるので、clippy の指摘は、より良い書き方（スライスで受ける、`for` で回す、など）、可読性、性能、小さな間違いの兆候が中心になります。また、clippy にはチェックの「グループ」があり、`restriction` グループは互いに矛盾する指摘を含むため、全部は有効にせず、必要なものを選んで有効にします（今回は `missing_docs_in_private_items` だけ）。
>
> 共通するのは、全部有効にすると目的に合わない指摘も出ることです。C 版では識別子の長さ（`i`、`j` が短い）、Rust 版では1文字の名前の多さが、その例です。1件ずつ「直す・見送る」を決めて、理由を残す作業は、どちらでも同じです。Rust では、見送りの理由を、**コードの中に `#[expect(..., reason = "...")]` として書き残せる**のが特徴です。

```
git switch -c step3-lint
cargo clippy --all-targets
```

```
$ cargo clippy --all-targets
    Checking se_handson v0.1.0 (~/se-handson)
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
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#many_single_char_names
   = note: `-W clippy::many-single-char-names` implied by `-W clippy::pedantic`
   = help: to override `-W clippy::pedantic` add `#[allow(clippy::many_single_char_names)]`

warning: missing documentation for a function
  --> src/lib.rs:14:4
   |
14 | fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
   |    ^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#missing_docs_in_private_items
   = note: requested on the command line with `-W clippy::missing-docs-in-private-items`

warning: writing `&mut Vec` instead of `&mut [_]` involves a new object where a slice will do
  --> src/lib.rs:14:13
   |
14 | fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
   |             ^^^^^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#ptr_arg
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
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#ptr_arg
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
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#ptr_arg
help: change this to
   |
14 - fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &Vec<i32>) {
14 + fn merge(a: &mut Vec<i32>, left: &Vec<i32>, right: &[i32]) {
   |

warning: `se_handson` (lib) generated 5 warnings (4 duplicates)
warning: `se_handson` (lib test) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.06s
(終了コード: 0)
```

警告は出るが、終了コードは 0 である（`-- -D warnings` を付けると、指摘があれば失敗になる。CI ではこちらを使う）。今回の判断は次のとおり（ここを学生と一緒に読む）：

|チェック名|指摘の内容|対応|理由|
|-|-|-|-|
|`ptr_arg`（3件）|引数が `&Vec<i32>`、`&mut Vec<i32>`|直す|スライス（`&[i32]`、`&mut [i32]`）で受ければ、配列でも `Vec` でも渡せる。呼び出し側は変わらない|
|`missing_docs_in_private_items`|`merge` の説明がない|直す|`///` で、何をする関数かを書く。公開の `merge_sort` にも書く（こちらは clippy は指摘しないが、公開 API には必要）|
|`many_single_char_names`|1文字の名前が6個|一部直す、残りは見送り|`a` は `out` に改名する。添字 `i`、`j`、`k` と長さ `n`、`m` は慣習的で、関数も短いので見送る。理由を `#[expect]` で残す|

反映したファイルを置いて、もう一度リンタをかけ、差分を見る。

```
cp -r $KIT_DIR/merge/step3/. .
cargo clippy --all-targets
```

```
$ cargo clippy --all-targets
    Checking se_handson v0.1.0 (~/se-handson)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.04s
(終了コード: 0)
```

指摘は0件になった。「見送り」は、削除ではなく、理由つきの `#[expect]` として残っている。差分は次のとおり：

```
git diff
```

```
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

```
git add -A
git commit -m "refactor: clippy の指摘に対応（スライス化、ドキュメント、見送りの理由を記録）"
```

### ステップ4（2.5分）テストを書く：ここで落ちる

話すこと：テストは「期待値を先に決めて、実際の出力と比べる」プログラムである。まず最小の1ケース（昇順にそろった配列は、そのまま変わらない）を試す。

> **口頭補足（C言語の場合）**：「ここはテストを使う場面で、言語の違いはあっても、ソフトウェア品質の特に“機能の正しさ（仕様どおりに動くか）”を、実際に動かして客観的に確かめることは本質的に同じです。C 言語では `assert` と `memcmp` で自作のテストを書きます。ここで初めて、整形もリントも見つけられなかった不具合が見つかります。」
>
> 補足：テストを書く道具が違います。C 版の `assert` は、失敗するとプログラムが異常終了して（終了コード134）、何が違ったかは自分で調べます。Rust は、`#[test]` を付けた関数を `cargo test` が集めて実行し、`assert_eq!` の失敗は、期待値と実際の値を `left`／`right` で並べて表示します。1つのテストが落ちても、残りは続きます（終了コードは101）。
>
> また、C では範囲外アクセスなどの未定義動作によって、不具合があるのにテストが「たまたま通る」ことがあります。Rust では、範囲外はパニックとして表に出るので、テストの結果が安定しやすい傾向があります。

```
git switch -c step4-test
cp -r $KIT_DIR/merge/step4/. .
cargo test
```

```
$ cargo test
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.22s
     Running unittests src/lib.rs (target/debug/deps/se_handson-1433e34d1d40ae3f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/merge_sort.rs (target/debug/deps/merge_sort-e2986cb9ce090f9f)

running 1 test
test sorted_stays_sorted ... FAILED

failures:

---- sorted_stays_sorted stdout ----

thread 'sorted_stays_sorted' (2815) panicked at tests/merge_sort.rs:7:5:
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

**失敗する。** 整形もリントも通ったのに、中身が間違っていた、という場面である。`[1, 2, 3, 4, 5]` を渡したのに `[5, 4, 3, 2, 1]` が返っている（降順）。原因は、`merge` の `if left[i] >= right[j]` で、**左が大きいときに左を先に書き出している**ことである。失敗したままコミットしておく。

```
git add -A
git commit -m "test: 最初のテストを追加（失敗する）"
```

### ステップ5（2分）修正する

話すこと：原因は比較の向き。`>=` を `<=` に直す。差分は1行なので、`git diff` でそのまま読める。

> **口頭補足（C言語の場合）**：「ここは欠陥を直して、その差分で確かめる場面です。言語が違っても、ツールの客観的な指摘（失敗したテスト）を根拠に修正して、変更の前後を `git diff` で追跡できることは、本質的に同じです。」
>
> 補足：C 版は、`NULL` や要素数0〜1の入力を `if` で調べて `return` する修正も入れました。Rust では、スライスは `NULL` になれず（「値がないかもしれない」は `Option` で明示する）、空のスライスも通常の値として扱えるので、その修正は要りません。なお、`<=`（等しいときは左を先に出す）は、**同じ値の順序が変わらない（安定な）整列**にもなります。

```
git switch -c step5-fix
cp -r $KIT_DIR/merge/step5/. .
git diff
```

```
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
```

```
cargo test
```

```
$ cargo test
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.11s
     Running unittests src/lib.rs (target/debug/deps/se_handson-1433e34d1d40ae3f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/merge_sort.rs (target/debug/deps/merge_sort-e2986cb9ce090f9f)

running 1 test
test sorted_stays_sorted ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests se_handson

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

(終了コード: 0)
```

```
git add -A
git commit -m "fix: 比較の向きを修正（降順→昇順）"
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
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.25s
     Running unittests src/lib.rs (target/llvm-cov-target/debug/deps/se_handson-1433e34d1d40ae3f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/merge_sort.rs (target/llvm-cov-target/debug/deps/merge_sort-e2986cb9ce090f9f)

running 1 test
test sorted_stays_sorted ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Filename                                                       Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover    Branches   Missed Branches     Cover
--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
~/se-handson/src/lib.rs                                             50                 3    94.00%           2                 0   100.00%          38                 7    81.58%           0                 0         -
--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
TOTAL                                                               50                 3    94.00%           2                 0   100.00%          38                 7    81.58%           0                 0         -
(終了コード: 1)
```

テストは通ったのに、行カバレッジは **81.58%**（38行中、7行が未実行）で、規約の100%に届かず、終了コード1で失敗する。表は横に長い（`Regions`＝リージョン、`Functions`＝関数、`Lines`＝行）。どの行かは、`report --text` で見る（行の左の数字が実行回数で、`0` が一度も実行されていない行）：

```
cargo llvm-cov report --text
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
   32|      5|        } else {
   33|      0|            out[k] = right[j];
   34|      0|            j += 1;
   35|      0|        }
   36|      5|        k += 1;
   37|       |    }
   38|      4|    while i < n {
   39|      0|        out[k] = left[i];
   40|      0|        i += 1;
   41|      0|        k += 1;
   42|      0|    }
   43|     11|    while j < m {
   44|      7|        out[k] = right[j];
   45|      7|        j += 1;
   46|      7|        k += 1;
   47|      7|    }
   48|      4|}

(終了コード: 0)
```

実行されていないのは、33〜35行目（右の要素が小さいときに右を書き出す `else` 側）と、39〜42行目（左の要素が残ったときの書き出し）である。**昇順の配列だけを試したので、右が小さい場面も、右が先に尽きる場面も、一度も起きなかった。** 逆順、負数と重複、要素2個・1個・0個のテストを足す。

> **数値は、Rust の版で変わる。** 上の 81.58%（38行中7行）は、Rust 1.97.0 の結果である。**Rust 1.100.1（WSL）では、行カバレッジは 85.29%（34行中5行が未実行）、リージョンは 83.33%** だった。新しい版では、`} else {` や閉じ括弧だけの行が、行として数えられなくなり、未実行の行は、33〜34行目（`else` の中身）と、39〜41行目（左の残り）になった。**規約の100%に届かず、終了コード1で失敗する流れは、どの版でも同じ**である。数値を、そのまま暗記させず、「0 の行を探す」ことを教える。

```
cp -r $KIT_DIR/merge/step6/. .
git diff --stat
```

```
$ git diff --stat
 tests/merge_sort.rs | 35 +++++++++++++++++++++++++++++++++++
 1 file changed, 35 insertions(+)
(終了コード: 0)
```

```
cargo llvm-cov --fail-under-lines 100
```

```
$ cargo llvm-cov --fail-under-lines 100
info: cargo-llvm-cov currently setting cfg(coverage); you can opt-out it by passing --no-cfg-coverage
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.29s
     Running unittests src/lib.rs (target/llvm-cov-target/debug/deps/se_handson-1433e34d1d40ae3f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/merge_sort.rs (target/llvm-cov-target/debug/deps/merge_sort-e2986cb9ce090f9f)

running 6 tests
test empty ... ok
test mixed_with_negatives_and_duplicates ... ok
test one_element ... ok
test reversed_becomes_sorted ... ok
test two_elements ... ok
test sorted_stays_sorted ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Filename                                                       Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover    Branches   Missed Branches     Cover
--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
~/se-handson/src/lib.rs                                             50                 0   100.00%           2                 0   100.00%          38                 0   100.00%           0                 0         -
--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
TOTAL                                                               50                 0   100.00%           2                 0   100.00%          38                 0   100.00%           0                 0         -
(終了コード: 0)
```

行・リージョン・関数とも100%になり、終了コードも 0 になった。（`cargo llvm-cov report --text` で、`0` の行がなくなったことも確かめられる。）

```
git add -A
git commit -m "test: 未実行の経路を網羅するテストを追加（行カバレッジ100%）"
```

注意点：**カバレッジ100%は、正しさの保証ではない**。実行されたかどうかしか見ていない（結果が正しいかは、テストの期待値次第）。これが、ステップ7の「ランダムテスト」へつながる。

### まとめ（2分）

```
git switch main
git merge --ff-only step6-coverage
git log --oneline --graph --all --decorate
git branch -v
```

```
$ git log --oneline --graph --all --decorate
* a942fd3 (step7-random-bench) test: ランダムテストとベンチマークを追加
* 87bf0b5 (HEAD -> main, step6-coverage) test: 未実行の経路を網羅するテストを追加（行カバレッジ100%）
* 189fd51 (step5-fix) fix: 比較の向きを修正（降順→昇順）
* 601e650 (step4-test) test: 最初のテストを追加（失敗する）
* a9d2b97 (step3-lint) refactor: clippy の指摘に対応（スライス化、ドキュメント、見送りの理由を記録）
* 590f3a5 (step2-format) style: cargo fmt を適用（整形のみ）
* d4d6b3f (step1-draft) feat: マージソート粗削り版
* 3a148be chore: Cargo.toml、rustfmt.toml、.gitignore を追加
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
> 測定では、**必ず `--release` を付けます**。デバッグビルドは最適化がなく、桁違いに遅いからです（C の `-O2` に当たります）。絶対値ではなく、データが10倍になったときの増え方（約10〜13倍なら $O(n \log n)$）で比べます。

```
git switch -c step7-random-bench
cp -r $KIT_DIR/merge/step7/. .
cargo test --test merge_sort_random -- --nocapture
cargo run --release --example merge_bench
```

```
$ cargo test --test merge_sort_random -- --nocapture
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.22s
     Running tests/merge_sort_random.rs (target/debug/deps/merge_sort_random-c8a52f5fa9ab0233)

running 1 test
trials = 10000, failures = 0
test random_inputs_match_std_sort ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

(終了コード: 0)
```

```
$ cargo run --release --example merge_bench
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `release` profile [optimized] target(s) in 0.28s
     Running `target/release/examples/merge_bench`
size,merge_sort,std_sort
1000,0.000057,0.000006
10000,0.000763,0.000117
100000,0.009443,0.001435
1000000,0.106117,0.016961
10000000,1.201957,0.222635
(終了コード: 0)
```

読み取れること：

- データが10倍になると、時間は約10〜13倍である。$O(n \log n)$ らしい振る舞いである（バブルソートは約100倍になる）。
- **標準の `sort` は、このコードの約5〜10倍速い。** 計算量は同じでも、定数が違う。このコードは、再帰のたびに `to_vec()` で新しい配列を確保しているが、標準の `sort` は、作業用の領域を最初に1回だけ確保し、すでに整列済みの区間も利用する。
- 測定値は環境で変わる。

## 5. 振り返り：今日の道具が見つけたこと

|ステップ|道具|見つけたこと|見つけられなかったこと|
|-|-|-|-|
|1|`cargo build`（`-D warnings`）|（警告なし）|比較の向きの間違い|
|2|`cargo fmt`|見た目の不揃い|挙動|
|3|`cargo clippy`|`Vec` で受ける書き方、説明の欠落、1文字の名前の多さ|比較の向きの間違い|
|4|`cargo test`|昇順にならないこと（バグ）|試していない入力の不具合|
|6|`cargo llvm-cov`|テストが実行していない行（右が小さい場面、左の残り）|実行された行が正しいか|
|7|ランダムテスト|固定のテストで思いつかない入力の不具合|（このコードでは見つからなかった）|

## 6. 困ったとき

- 途中で手が止まったら、そのステップの**ブランチ名を指定して正解に戻る**：
  ```
  git switch step3-lint        # 未コミットの変更があると拒否される。その場合は下の2行
  git restore .                # 作業中の変更を捨てる（戻せない）
  git switch step3-lint
  ```
- どうしても進まない場合や、デモを一気に見せたい場合は、自動再生を使う（完成版のリポジトリが全ブランチ入りでできる）：
  ```
  bash ~/se-handson-rust/kit/demo-auto.sh merge ~/se-handson-demo-merge
  ```
  新しいディレクトリを作り、ステップ0〜7をすべて自動で実行して、同じブランチを作る。作業ディレクトリを省略すると `~/se-handson-rust-demo-merge` に作る。既に同じ名前のディレクトリがあると中断するので、別の場所を指定するか、削除してからやり直す（他の題材や、他の言語版のデモと名前が重ならないようにする）。
- `Author identity unknown` と出てコミットできない：`git config --global user.name "名前"` と `git config --global user.email "you@example.com"` を設定する。
- `error: no such command: llvm-cov`：`cargo install cargo-llvm-cov --locked` が済んでいない。
- `error: ... llvm-tools` や、`llvm-profdata` が見つからない：`rustup component add llvm-tools-preview` を実行する。
- `linker 'cc' not found`：C のリンカがない。「3. 事前準備」の4を参照。
- 初回の `cargo build` が遅い：ビルド結果は `target/` に溜まり、2回目以降は速い。
- `error: The following untracked working tree files would be overwritten` などと出たら、`git status` で状態を確認して、不要なファイルは消す。
- `cargo llvm-cov` が終了コード1で終わるのは、行カバレッジが規約の100%に届かないためで、異常ではない。

## 7. 他の版から変えた点と、確認してほしい点

- **実験項目は同じ**で、題材のバグ（粗削り版は降順に整列する）も踏襲した。マージソートでは、バグは `merge` の比較の向き（`>=`）で、直すと `<=`（安定な整列）になる。粗削り版は、添字を使う手続き的な書き方（C 言語のマージソートを素直に写した形）である。`RUSTFLAGS="-D warnings" cargo build` では警告が出ないところも同じである。
- **カバレッジの規約を行100%にした。** C 版の63.64%、Elixir 版の75.00%と違い、Rust 版は81.58%（行）／94.00%（リージョン）で、未実行になるのは、右が小さい場面と左の残りである。
- **分岐カバレッジは、stable の Rust では出ない。** 代わりに、リージョンを見る。nightly では `cargo +nightly llvm-cov --branch` で分岐も見られる（実験的）。
- **clippy の指摘が違う。** C 版は命名・未初期化変数が中心だったが、Rust 版は `ptr_arg`、ドキュメント、1文字の名前の多さになった。`#[expect(..., reason = "...")]` で、見送りの理由をコードに残す点は Rust 固有である。`Cargo.toml` の `rust-version = "1.81"` は、`#[expect]` が使える最小の版である。
- **カバレッジの道具の導入に手間がある。** `cargo-llvm-cov` のコンパイルに1〜3分かかり、`llvm-tools-preview` も要る。事前準備で済ませておく。
- **動作確認の範囲。** 全工程を通して、終了コードと件数を確かめたのは、Linux（Ubuntu 24.04、x86_64）上の Rust 1.97.0 である。加えて、**Debian（管理者権限なし、`cc` はシステム標準）上の Rust 1.99.0 で、`check-env.sh` と `demo-auto.sh` が最後まで通ること**を、利用者の実行結果で確認した（clippy の指摘件数、テストの失敗、カバレッジの81.58%／100%は同じで、変わったのはパスと所要時間、clippy の案内 URL の版表記のみ）。さらに、**WSL（Ubuntu）上の Rust 1.100.1** でも、`check-env.sh` と `demo-auto.sh`（3題材とも）が最後まで通ることを確認した（終了コードと、clippy の件数・テストの失敗は同じ。**カバレッジの数値だけが、上のとおり変わる**。ビルド先のパスの形式も、新しい版では変わった）。**macOS では未確認**である。事前に `check-env.sh` で確認してほしい。clippy の文言やカバレッジの表の形式は、版で変わりうる。
- **カバレッジの計測は、作成環境の都合で代用した。** 作成環境からは、rustup のコンポーネント配布先に届かず、`llvm-tools-preview` を入れられなかった。そのため、Rust 1.97.0（LLVM 22）の出力を、LLVM 20 の `llvm-cov`／`llvm-profdata` で集計した（`LLVM_COV`／`LLVM_PROFDATA` で指定）。実機では `llvm-tools-preview`（rustc と同じ LLVM）が使われるので、結果は同じはずだが、表の細部が違う可能性がある。
- **ベンチマークの値**は、環境で変わる。傾向（10倍で約10〜13倍、標準の `sort` のほうが速い）を見る。
