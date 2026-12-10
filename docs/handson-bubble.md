# ソフトウェア評価 ガイダンス：簡易ハンズオン（Rust版バブルソート・約20分）

予備実験（0週目）の流れを、**C 言語版と同じバブルソートを題材に**、Rust で手を動かして一周する。

ゴールは次の2つである。

- 「書く → 整形 → リント → テスト → 修正 → カバレッジ」という点検の流れを、実際のコマンドと出力で体験する。
- ソースコードが時間で変化する→　バージョン管理ツールgitを使うが、gitの詳細は割愛（本筋から逸脱）
- 作業の区切りごとに `git commit` して、ツールが変えた部分を **`git diff` の before/after** で確認する癖をつける。

この版は、**事前演習として、C 言語版にできるだけ近い Rust の書き方**にした。
引数は `n`（個数）と配列の2つ、添字 `a[j - 1]` で比べ、`t` を使って入れ替える二重ループである。
Rust らしい書き方（イテレータ、`swap`、スライスのメソッド）は、コードではなく、**clippy の指摘として、ステップ3で出会う**。
題材も、バグ（降順に整列する）も、最初のテストも、C 版と同じである。

「プログラミング言語が変わっても、流れと見つかるものは同じ」

git で使うのは `init`、`switch -c`、`add`、`commit`、`diff`、`log` だけ。**ステップごとにブランチを切って**、各段階の成果物をリポジトリに残す。

ステップごとの「口頭補足（C言語の場合）」の囲みは、実演で C 言語との対応を話すためのものである。一覧は [c-vs-rust.md](c-vs-rust.md) にまとめてある。

## 1. この題材について：C 言語版との対応

バブルソートは、隣り合う2つを比べて、順序が逆なら入れ替えることを、端から繰り返す整列である。
1回の外側のループで、いちばん大きい（このバグ入りの版では、小さい）要素が、末尾に「浮かぶ」。

粗削り版を、C 言語版と並べる（C 版は、リハーサルの配布物 `step1/bubble_sort.c`）。

C 言語：

```c
void bubble_sort(int n, int *a)
{ int i, j;
  for (i = 0; i < n; i++) {
     for (j = 1; j < n - i; j++) {
         if (a[j - 1] < a[j]) {
             int t = a[j - 1];
             a[j - 1] = a[j];
             a[j] = t;
         }
    }    
  }
}
```

Rust：

```rust
pub fn bubble_sort(n: usize, a: &mut Vec<i32>) {
for i in 0..n {
     for j in 1..n - i {
         if a[j - 1] < a[j] {
             let t = a[j - 1];
             a[j - 1] = a[j];
             a[j] = t;
         }
    }
  }
}
```

|C 言語|Rust|違い|
|-|-|-|
|`void bubble_sort(int n, int *a)`|`pub fn bubble_sort(n: usize, a: &mut Vec<i32>)`|`int *a` に当たるのが `&mut Vec<i32>`（変更できる参照）。個数 `n` の型は、負にならない `usize`|
|`int i, j;`（先頭でまとめて宣言）|（なし）|`for i in 0..n` が、`i` を宣言して、`0` から `n - 1` まで回す。**未初期化の変数は、書けない**|
|`for (j = 1; j < n - i; j++)`|`for j in 1..n - i`|`1..n - i` は、「`1` 以上 `n - i` **未満**」|
|`int t = a[j - 1];` など3行|`let t = a[j - 1];` など3行|そのまま。`let` で `t` を作る|
|`a[j - 1] < a[j]`|`a[j - 1] < a[j]`|同じ。**バグ（降順になる比較の向き）も同じ**|

違いは、型の書き方と、変数の宣言の仕方くらいで、**アルゴリズムの書き方は同じ**。

このハンズオンの目的は、バブルソートそのものの理解ではなく、**ツールで品質を点検する流れ**である。
コードの中身が分からなくても、ツールが何を見つけ、何を見つけないかは体験できる。　（ただし、ソフトウェアの品質を管理するということは、ロジック・アルゴリズムの説明責任が、最終的には求められる）

## 2. 全体の流れと時間配分

|時間|ステップ|やること|ブランチ|
|-|-|-|-|
|1.5分|0|作業ディレクトリを作り、`git init`|`main`|
|2分|1|粗削り版を置いてコンパイル、コミット|`step1-draft`|
|2.5分|2|`cargo fmt` → `git diff` で before/after|`step2-format`|
|3.5分|3|`cargo clippy` の指摘を読み、直して反映|`step3-lint`|
|2.5分|4|最初のテストを実行 → **失敗する**|`step4-test`|
|2分|5|原因を直す → `git diff` → テストが通る|`step5-fix`|
|4分|6|`cargo llvm-cov`：通っても行 **80.00%** → テストを足して100%|`step6-coverage`|
|2分|まとめ|ブランチ一覧と、今日の学びの確認|`main`|
|（予備）|7|ランダムテストと、標準ライブラリの `sort` との比較ベンチマーク|`step7-random-bench`|

各ステップの最後にコミットし、次のステップの最初に `git switch -c` で新しいブランチを切る。**つまずいたら、そのステップのブランチ名を `git switch` すれば、正解の状態に戻れる**（「6. 困ったとき」を参照）。　（合計約20分）

### C 言語版とのツール対応

|目的|C 言語版|Rust 版|
|-|-|-|
|コンパイラの警告|`gcc -Wall -Wextra`|`RUSTFLAGS="-D warnings" cargo build`|
|フォーマッタ|`clang-format`|`cargo fmt`（`rustfmt.toml`）|
|リンタ|`clang-tidy -checks='*'`|`cargo clippy`（`Cargo.toml` の `[lints]`、pedantic・nursery も有効）|
|テスト|`assert` と `memcmp` を使った自作 `main`|`#[test]` と `cargo test`（`tests/` に置く）|
|カバレッジ|`gcov`／`lcov`（行・分岐）|`cargo llvm-cov`（行・リージョン・関数。分岐は nightly のみ）|
|ランダムテスト|`qsort` と比較|標準の `sort` と比較（乱数は自前の xorshift）|
|ベンチマーク|`clock_gettime`|`std::time::Instant`（`--release` で実行）|

## 3. 事前準備（配布物と環境）

配布物は、このリポジトリの `kit/` である。この版で使うのは `kit/step0/`（共通）と `kit/bubble/`。

|ファイル|内容|
|-|-|
|`kit/step0/`|共通の設定（`Cargo.toml`、`rustfmt.toml`、`.gitignore`）|
|`kit/bubble/step1/`、`step3/`〜`step7/`|各ステップで使うファイル（`cp -r` で作業ディレクトリに重ねる。ステップ2は `cargo fmt` を実行するだけなので、ファイルはない）|
|`kit/check-env.sh`|ツールがそろっているかの点検|
|`kit/demo-auto.sh`|全工程を自動再生（リハーサル・非常用）。`bash kit/demo-auto.sh bubble <作業ディレクトリ>`|
|`sample-logs/bubble/`|リハーサルで得た実行ログ（この資料に載せたものと同じ）|

Rust・rustfmt・clippy・cargo-llvm-cov の導入手順と、`check-env.sh` による点検は、[マージソート版の「3. 事前準備」](handson-merge.md#3-事前準備配布物と環境)と同じである（Rust 1.81 以上、C のリンカ `cc` が必要）。事前に各自で1回だけ：

```
git clone https://github.com/keith-river/se-handson-rust.git ~/se-handson-rust
bash ~/se-handson-rust/kit/check-env.sh
```

**gitを初めて使うときは…**
```
git config --global user.name  "あなたの名前"
git config --global user.email "you@example.com"
```

`check-env.sh` の最後に `準備完了` と出れば完了である。

## 4. 簡易ハンズオンのながれ　

以降のコマンドは、すべて作業ディレクトリ `~/se-handson` で行う。
出力は、リハーサル（Rust 1.97.0）で実際に出たものである。ビルド先のハッシュ（`se_handson-1433e34d1d40ae3f` など）、スレッド番号、実行時間は、環境で変わる。

### ステップ0（1.5分）作業ディレクトリと git の準備

★⇒⇒　作業場所を固定する。ここにだけファイルを置き、変更の履歴を git に残す。
ビルドで自動的にできる `target/` は `.gitignore` に書いて、履歴に入れない。

> **口頭補足（C言語の場合）**：「ここは、作業場所と変更の履歴（git）を整える場面です。C 言語でも Rust でも、変更を履歴に残し、前後の差分を根拠に品質を点検できる状態にすることは、客観的な指摘を得る前提として同じです。」
>
> 補足：C 版は `.clang-format` と `.gitignore` を置きましたが、Rust は、ビルド・テスト・依存管理を1つにまとめた `cargo` があるので、プロジェクト定義（`Cargo.toml`）に、リンタの設定（`[lints]`）まで書きます。Makefile や CMake は要りません。評価観点の違いはありません。

```
export KIT_DIR=~/se-handson-rust/kit
mkdir ~/se-handson && cd ~/se-handson
git init -b main
cp -r $KIT_DIR/bubble/step0/* .
git add -A
git commit -m "chore: Cargo.toml、rustfmt.toml、.gitignore を追加"
git log --oneline
```

```
$ git log --oneline
7f4b5d2 chore: Cargo.toml、rustfmt.toml、.gitignore を追加
(終了コード: 0)
```

`Cargo.toml` の `[lints]` が、リンタ（clippy）の設定である。既定のチェックに加えて、厳格な `pedantic` と、実験的な `nursery` を有効にしてある。`rustfmt.toml` は、チームの規約（1行80桁）である。

### ステップ1（2分）粗削り版を書く

★⇒⇒　最初のコードは、動くかどうかも分からない「粗削り」でよい。C 版のバブルソートと見比べながら読む（上の「1. この題材について」の対応表）。まずコンパイラの警告を見て、コミットする。字下げもそろっていない。

> **口頭補足（C言語の場合）**：「ここはコンパイラの警告を使う場面で、言語の違いはあっても、ソフトウェア品質の特に“機械的に分かる基本的な誤り（未使用・未定義・型や所有権の不整合）”を、ツールで分析し、客観的な指摘を得ることは本質的に同じです。C 言語では `gcc -Wall -Wextra` を使います。」
>
> 補足：Rust のコンパイラは、C よりずっと多くを、コンパイル時に調べます。所有権と借用の規則で、解放後の利用やデータ競合が**コンパイルエラー**になり、配列の範囲外アクセスは、未定義動作ではなく**パニック（異常終了）**になります。たとえば、個数 `n` に、配列より大きい値（`bubble_sort(5, &mut vec![2, 1])`）を渡すと、C では範囲外を読み書きする未定義動作ですが、Rust では `index out of bounds: the len is 2 but the index is 2` というパニックで、**その場で気づけます**（実際に確かめた）。ただし、**整数のオーバーフローは、デバッグビルドではパニックですが、リリースビルドでは既定で折り返す**ので、注意が必要です。`RUSTFLAGS="-D warnings"` は、警告を失敗扱いにする指定で、gcc の `-Werror` に相当します（C 版では使っていません）。
>
> どちらも「警告が出ない＝正しい」ではない点が重要です。比較の向きの誤り（降順になる）は、どちらでも見つかりません。

```
git switch -c step1-draft
cp -r $KIT_DIR/bubble/step1/* .
cat src/lib.rs          # bat src/lib.rs でもよい
RUSTFLAGS="-D warnings" cargo build
git add -A
git commit -m "feat: バブルソート粗削り版"
```

```
$ RUSTFLAGS="-D warnings" cargo build
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.06s
(終了コード: 0)
```

**警告は出ない。つまり、コンパイラを通ったことは正しさを保証しない**（後のステップで効いてくる）。

### ステップ2（2.5分）フォーマッタ：cargo fmt

★⇒⇒　見た目の整形は機械に任せる。**整形しただけで挙動は変わらない**ことを、差分で確かめる。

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
index 17359d5..9a876ef 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,11 +1,11 @@
 pub fn bubble_sort(n: usize, a: &mut Vec<i32>) {
-for i in 0..n {
-     for j in 1..n - i {
-         if a[j - 1] < a[j] {
-             let t = a[j - 1];
-             a[j - 1] = a[j];
-             a[j] = t;
-         }
+    for i in 0..n {
+        for j in 1..n - i {
+            if a[j - 1] < a[j] {
+                let t = a[j - 1];
+                a[j - 1] = a[j];
+                a[j] = t;
+            }
+        }
     }
-  }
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

★⇒⇒　clippy は、コンパイルは通るが「直したほうがよい書き方」や、「間違いの兆候」を指摘する。指摘は事実だが、**直すかどうかは人が決める**。今回の指摘は2件で、どちらも直す。

> **口頭補足（C言語の場合）**：「ここはリンタ（静的解析ツール）を使う場面で、言語の違いはあっても、ソフトウェア品質の特に“保守性・可読性・不具合の兆候”を、メトリクスのツールで分析し、客観的な指摘を得ることは本質的に同じです。C 言語では `clang-tidy` を使います。」
>
> 補足：指摘の中身には違いがあります。C 版の clang-tidy は、**識別子の短さ、複数の変数をまとめた宣言、未初期化の変数**、ループの展開の提案など、8件ほどを出しました。Rust の clippy は、**2件**です（手作業の入れ替え、`&mut Vec` で受ける書き方）。違いの理由は次のとおりです。
>
> - 未初期化の変数と、複数宣言は、Rust の `for i in 0..n` では、書き方として起きません（コンパイラが、未初期化の変数の使用を止めます）。
> - 識別子の短さは、clippy の既定では見ません（`min_ident_chars` という、任意で有効にするチェックがあり、下で試します）。
> - clippy は、Rust らしい書き方への置き換え（`swap`、スライス）を勧めます。C には、これに当たる指摘がありません。
>
> 共通するのは、全部有効にすると目的に合わない指摘も出ることです。1件ずつ「直す・見送る」を決めて、理由を残す作業は、どちらでも同じです。Rust では、見送りの理由を、**コードの中に `#[expect(..., reason = "...")]` として書き残せます**（マージソート版のステップ3に、その例がある）。

```
git switch -c step3-lint
cargo clippy --all-targets
```

```
$ cargo clippy --all-targets
    Checking se_handson v0.1.0 (~/se-handson)
warning: writing `&mut Vec` instead of `&mut [_]` involves a new object where a slice will do
 --> src/lib.rs:1:33
  |
1 | pub fn bubble_sort(n: usize, a: &mut Vec<i32>) {
  |                                 ^^^^^^^^^^^^^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#ptr_arg
  = note: `-W clippy::ptr-arg` implied by `-W clippy::all`
  = help: to override `-W clippy::all` add `#[allow(clippy::ptr_arg)]`
help: change this to
  |
1 - pub fn bubble_sort(n: usize, a: &mut Vec<i32>) {
1 + pub fn bubble_sort(n: usize, a: &mut [i32]) {
  |

warning: this looks like you are swapping elements of `a` manually
 --> src/lib.rs:5:17
  |
5 | /                 let t = a[j - 1];
6 | |                 a[j - 1] = a[j];
7 | |                 a[j] = t;
  | |_________________________^ help: try: `a.swap(j - 1, j);`
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#manual_swap
  = note: `-W clippy::manual-swap` implied by `-W clippy::all`
  = help: to override `-W clippy::all` add `#[allow(clippy::manual_swap)]`

warning: `se_handson` (lib test) generated 2 warnings (run `cargo clippy --fix --lib -p se_handson --tests -- ` to apply 1 suggestion)
warning: `se_handson` (lib) generated 2 warnings (2 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.06s
(終了コード: 0)
```

**読み方**：1件目は、`&mut Vec<i32>` ではなく、スライス `&mut [i32]` で受ければ、配列でも `Vec` でも渡せるという指摘（`ptr_arg`）。C の `int *a` に近いのは、実は、`Vec` より**スライス**のほうである（どちらも「連続した要素の並びへの参照」）。2件目は、`t` を使った手作業の入れ替えが、標準の `a.swap(j - 1, j)` で書けるという指摘（`manual_swap`）。

直してから、もう一度実行する。配布物の `step3` は、2件とも直し、説明（ドキュメントコメント）を足したものである：

```
cp -r $KIT_DIR/bubble/step3/. .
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
index 9a876ef..38a8ce1 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,10 +1,11 @@
-pub fn bubble_sort(n: usize, a: &mut Vec<i32>) {
+//! バブルソート。
+
+/// 整数のスライスの先頭 `n` 個を昇順に整列する。
+pub fn bubble_sort(n: usize, a: &mut [i32]) {
     for i in 0..n {
         for j in 1..n - i {
             if a[j - 1] < a[j] {
-                let t = a[j - 1];
-                a[j - 1] = a[j];
-                a[j] = t;
+                a.swap(j - 1, j);
             }
         }
     }
(終了コード: 0)
```

指摘が0件になった。入れ替えが1行になり、引数はスライスになった。**ロジックは変えていない**（比較の向き `<` もそのままで、これがバグである。clippy は見つけない）。

おまけ（C 版の「識別子が短い」指摘に当たるもの）：clippy にも、1文字の名前を指摘するチェックがある。既定では無効なので、指定して有効にする。**ステップ2の状態**（`git switch step2-format` してから）で試すと、次のようになる：

```
git switch step2-format
cargo clippy --all-targets -- -W clippy::min_ident_chars
git switch step3-lint
```

```
$ cargo clippy --all-targets -- -W clippy::min_ident_chars
    Checking se_handson v0.1.0 (~/se-handson)
warning: writing `&mut Vec` instead of `&mut [_]` involves a new object where a slice will do
 --> src/lib.rs:1:33
  |
1 | pub fn bubble_sort(n: usize, a: &mut Vec<i32>) {
  |                                 ^^^^^^^^^^^^^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#ptr_arg
  = note: `-W clippy::ptr-arg` implied by `-W clippy::all`
  = help: to override `-W clippy::all` add `#[allow(clippy::ptr_arg)]`
help: change this to
  |
1 - pub fn bubble_sort(n: usize, a: &mut Vec<i32>) {
1 + pub fn bubble_sort(n: usize, a: &mut [i32]) {
  |

warning: this ident consists of a single char
 --> src/lib.rs:1:30
  |
1 | pub fn bubble_sort(n: usize, a: &mut Vec<i32>) {
  |                              ^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#min_ident_chars
  = note: requested on the command line with `-W clippy::min-ident-chars`

warning: this looks like you are swapping elements of `a` manually
 --> src/lib.rs:5:17
  |
5 | /                 let t = a[j - 1];
6 | |                 a[j - 1] = a[j];
7 | |                 a[j] = t;
  | |_________________________^ help: try: `a.swap(j - 1, j);`
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#manual_swap
  = note: `-W clippy::manual-swap` implied by `-W clippy::all`
  = help: to override `-W clippy::all` add `#[allow(clippy::manual_swap)]`

warning: this ident consists of a single char
 --> src/lib.rs:5:21
  |
5 |                 let t = a[j - 1];
  |                     ^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#min_ident_chars

warning: `se_handson` (lib) generated 4 warnings (run `cargo clippy --fix --lib -p se_handson -- -W clippy::min_ident_chars` to apply 1 suggestion)
warning: `se_handson` (lib test) generated 4 warnings (4 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.06s
(終了コード: 0)
```

`a` と `t` が指摘された（`i`、`j`、`n` は、慣習的な名前として、既定で許される）。このように、**どのチェックを有効にするかは、チームが決める**。このハンズオンでは、C 版と同じく、名前は直さない。

```
git add -A
git commit -m "refactor: clippy の指摘に対応（swap、スライス化、ドキュメント）"
```

### ステップ4（2.5分）テストを書く：ここで落ちる

★⇒⇒　ここまでの道具（コンパイラ・整形・リント）は、どれもコードの「形」しか見ていない。**動かして結果を確かめる**には、テストが要る。最初のテストは、すでに昇順の `[1, 2, 3, 4, 5]` を整列しても、`[1, 2, 3, 4, 5]` のままか、である（C 版と同じ）。

> **口頭補足（C言語の場合）**：「ここはテストを使う場面で、言語の違いはあっても、ソフトウェア品質の特に“機能の正しさ（仕様どおりに動くか）”を、実際に動かして客観的に確かめることは本質的に同じです。C 言語では `assert` と `memcmp` で自作のテストを書きます。ここで初めて、整形もリントも見つけられなかった不具合が見つかります。」
>
> 補足：テストを書く道具が違います。C 版の `assert` は、失敗するとプログラムが異常終了して（終了コード134）、何が違ったかは自分で調べます。Rust は、`#[test]` を付けた関数を `cargo test` が集めて実行し、`assert_eq!` の失敗は、期待値と実際の値を `left`／`right` で並べて表示します。1つのテストが落ちても、残りは続きます（終了コードは101）。
>
> また、C では範囲外アクセスなどの未定義動作によって、不具合があるのにテストが「たまたま通る」ことがあります。Rust では、範囲外はパニックとして表に出るので、テストの結果が安定しやすい傾向があります。

```
git switch -c step4-test
cp -r $KIT_DIR/bubble/step4/. .
cat tests/bubble_sort.rs
cargo test
```

```
$ cargo test
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.29s
     Running unittests src/lib.rs (target/debug/deps/se_handson-1433e34d1d40ae3f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/bubble_sort.rs (target/debug/deps/bubble_sort-ebf55588588bdad3)

running 1 test
test sorted_stays_sorted ... FAILED

failures:

---- sorted_stays_sorted stdout ----

thread 'sorted_stays_sorted' (545) panicked at tests/bubble_sort.rs:7:5:
assertion `left == right` failed
  left: [5, 4, 3, 2, 1]
 right: [1, 2, 3, 4, 5]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    sorted_stays_sorted

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test bubble_sort`
(終了コード: 101)
```

テストが**失敗した**（終了コード101）。`left` が実際の結果 `[5, 4, 3, 2, 1]`、`right` が期待値 `[1, 2, 3, 4, 5]` である。**昇順に整列したはずが、降順になっている**。整形でも、リントでも、コンパイラの警告でも見つからなかった、実際の不具合である。

ヒント（学生に考えさせる）：「隣り合う2つを、どちらが大きいときに入れ替えるべきか」。コードの `<` は、どちらのときに入れ替えているか？

```
git add -A
git commit -m "test: 最初のテストを追加（失敗する）"
```

### ステップ5（2分）修正する

★⇒⇒　原因は、比較の向きである。`a[j - 1] < a[j]`（左が小さいときに入れ替える）が、降順になる。`>`（左が大きいときに入れ替える）に直す。C 版と同じく、**短い配列（2個未満）は何もしない**、という早期 `return` も足す。

> **口頭補足（C言語の場合）**：「ここは欠陥を直して、その差分で確かめる場面です。言語が違っても、ツールの客観的な指摘（失敗したテスト）を根拠に修正して、変更の前後を `git diff` で追跡できることは、本質的に同じです。」
>
> 補足：C 版は、`NULL` と要素数0〜1の入力を `if (arr == NULL || n < 2)` で調べて `return` しました。Rust では、スライスは `NULL` になれず（「値がないかもしれない」は `Option` で明示する）、`NULL` の確認は要りません。`n < 2` の確認も、Rust では**実は必須ではありません**。`for i in 0..n` は、`n` が 0 や 1 のとき、中身が回らないだけだからです（確認のため、この `if` を消して、後のステップ6のテストをかけると、全部通り、カバレッジも100%になった）。ここでは、C 版に合わせて残しました。

```
git switch -c step5-fix
cp -r $KIT_DIR/bubble/step5/. .
git diff
```

```
$ git diff
diff --git a/src/lib.rs b/src/lib.rs
index 38a8ce1..b3da494 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -2,9 +2,12 @@
 
 /// 整数のスライスの先頭 `n` 個を昇順に整列する。
 pub fn bubble_sort(n: usize, a: &mut [i32]) {
+    if n < 2 {
+        return;
+    }
     for i in 0..n {
         for j in 1..n - i {
-            if a[j - 1] < a[j] {
+            if a[j - 1] > a[j] {
                 a.swap(j - 1, j);
             }
         }
(終了コード: 0)
```

```
cargo test
```

```
$ cargo test
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.10s
     Running unittests src/lib.rs (target/debug/deps/se_handson-1433e34d1d40ae3f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/bubble_sort.rs (target/debug/deps/bubble_sort-ebf55588588bdad3)

running 1 test
test sorted_stays_sorted ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests se_handson

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

(終了コード: 0)
```

テストが通った。

```
git add -A
git commit -m "fix: 比較の向きを修正（降順→昇順）、短い配列を早期 return"
```

### ステップ6（4分）カバレッジ：テストが通っても安心できない

★⇒⇒　「テストが通った」は「テストが実行した範囲で通った」にすぎない。**どの行が一度も実行されていないか**を調べる。このチームの規約は、行カバレッジ100%である（`--fail-under-lines 100`）。

> **口頭補足（C言語の場合）**：「ここはカバレッジの計測を使う場面で、言語の違いはあっても、ソフトウェア品質の特に“テストの網羅度（テストが何を確かめていないか）”を、ツールで分析し、客観的な指摘を得ることは本質的に同じです。C 言語では `gcov` と `lcov` を使います。」
>
> 補足：評価観点に違いがあります。C の `gcov` は、行・分岐・関数の3つを出し、`-b` で「分岐を一度でも通ったか」まで分かります。Rust の `cargo llvm-cov` は、行・**リージョン**・関数を出します。リージョンは、`if` の各側や、`&&` の右側といった、制御の流れが分かれる式の範囲で、分岐に近い役割を果たします。本物の**分岐カバレッジは、nightly 版の Rust でのみ**使えます（実験的）。また、集計の粒度が違うので、同じ題材でも、数値は言語をまたいで単純には比べられません（C 版は行63.64%、Rust 版は行80.00%）。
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
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.22s
     Running unittests src/lib.rs (target/llvm-cov-target/debug/deps/se_handson-1433e34d1d40ae3f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/bubble_sort.rs (target/llvm-cov-target/debug/deps/bubble_sort-ebf55588588bdad3)

running 1 test
test sorted_stays_sorted ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Filename                    Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover    Branches   Missed Branches     Cover
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
~/se-handson/src/lib.rs          14                 4    71.43%           1                 0   100.00%          10                 2    80.00%           0                 0         -
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
TOTAL                            14                 4    71.43%           1                 0   100.00%          10                 2    80.00%           0                 0         -
(終了コード: 1)
```

テストは通ったのに、行カバレッジは **80.00%**（10行中、2行が未実行。Rust 1.100.1 でも同じ。リージョンは 71.43% が 78.57% に変わる）で、規約の100%に届かず、終了コード1で失敗する。表は横に長い（`Regions`＝リージョン、`Functions`＝関数、`Lines`＝行）。どの行かは、`report --text` で見る（行の左の数字が実行回数で、`0` が一度も実行されていない行）：

```
cargo llvm-cov report --text
```

```
$ cargo llvm-cov report --text
    1|       |//! バブルソート。
    2|       |
    3|       |/// 整数のスライスの先頭 `n` 個を昇順に整列する。
    4|      1|pub fn bubble_sort(n: usize, a: &mut [i32]) {
    5|      1|    if n < 2 {
    6|      0|        return;
    7|      1|    }
    8|      5|    for i in 0..n {
                           ^1
    9|     10|        for j in 1..n - i {
                               ^5
   10|     10|            if a[j - 1] > a[j] {
   11|      0|                a.swap(j - 1, j);
   12|     10|            }
   13|       |        }
   14|       |    }
   15|      1|}

(終了コード: 0)
```

実行されていないのは、次の2行である（C 版の `gcov` で `#####` が付いた行と同じ）。

- **6行目の `return;`**：要素数が0や1の入力を、一度も試していない。
- **11行目の `a.swap(j - 1, j);`**：入れ替えが、**一度も起きていない**。最初のテストの入力は、**すでに昇順**なので、`a[j - 1] > a[j]` が、一度も成り立たなかった。

昇順の入力だけでは、バブルソートの肝心の入れ替えを、一度も試せない。逆順、負数と重複を含むもの、要素1個・0個のテストを足す。

```
cp -r $KIT_DIR/bubble/step6/. .
git diff --stat
```

```
$ git diff --stat
 tests/bubble_sort.rs | 28 ++++++++++++++++++++++++++++
 1 file changed, 28 insertions(+)
(終了コード: 0)
```

```
cargo llvm-cov --fail-under-lines 100
```

```
$ cargo llvm-cov --fail-under-lines 100
info: cargo-llvm-cov currently setting cfg(coverage); you can opt-out it by passing --no-cfg-coverage
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.22s
     Running unittests src/lib.rs (target/llvm-cov-target/debug/deps/se_handson-1433e34d1d40ae3f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/bubble_sort.rs (target/llvm-cov-target/debug/deps/bubble_sort-ebf55588588bdad3)

running 5 tests
test mixed_with_negatives_and_duplicates ... ok
test empty ... ok
test one_element ... ok
test sorted_stays_sorted ... ok
test reversed_becomes_sorted ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Filename                    Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover    Branches   Missed Branches     Cover
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
~/se-handson/src/lib.rs          14                 0   100.00%           1                 0   100.00%          10                 0   100.00%           0                 0         -
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
TOTAL                            14                 0   100.00%           1                 0   100.00%          10                 0   100.00%           0                 0         -
(終了コード: 0)
```

行・リージョン・関数とも100%になり、終了コードも 0 になった。`report --text` で、`0` の行がなくなったことも確かめられる（入れ替えが19回、入れ替えない場面が16回）：

```
$ cargo llvm-cov report --text
    1|       |//! バブルソート。
    2|       |
    3|       |/// 整数のスライスの先頭 `n` 個を昇順に整列する。
    4|      5|pub fn bubble_sort(n: usize, a: &mut [i32]) {
    5|      5|    if n < 2 {
    6|      2|        return;
    7|      3|    }
    8|     16|    for i in 0..n {
                           ^3
    9|     35|        for j in 1..n - i {
                               ^16
   10|     35|            if a[j - 1] > a[j] {
   11|     19|                a.swap(j - 1, j);
   12|     19|            }
                          ^16
   13|       |        }
   14|       |    }
   15|      5|}

(終了コード: 0)
```

```
git add -A
git commit -m "test: 未実行の経路を網羅するテストを追加（行カバレッジ100%）"
```

C 版との違い：C 版のテストには、`NULL` を渡す場合（`bubble_sort(3, NULL)`）があったが、Rust では `NULL` を渡せないので、この確認は要らない。また、**カバレッジ100%は、正しさの保証ではない**。実行されたかどうかしか見ていない（結果が正しいかは、テストの期待値次第）。これが、ステップ7の「ランダムテスト」へつながる。

### まとめ（2分）

```
git switch main
git merge --ff-only step6-coverage
git log --oneline --graph --all --decorate
git branch -v
```

```
$ git log --oneline --graph --all --decorate
* f29b237 (step7-random-bench) test: ランダムテストとベンチマークを追加
* 78689b4 (HEAD -> main, step6-coverage) test: 未実行の経路を網羅するテストを追加（行カバレッジ100%）
* 7f78035 (step5-fix) fix: 比較の向きを修正（降順→昇順）、短い配列を早期 return
* 09c9ac1 (step4-test) test: 最初のテストを追加（失敗する）
* 5c8fc54 (step3-lint) refactor: clippy の指摘に対応（swap、スライス化、ドキュメント）
* cae56d4 (step2-format) style: cargo fmt を適用（整形のみ）
* 02e869d (step1-draft) feat: バブルソート粗削り版
* 7f4b5d2 chore: Cargo.toml、rustfmt.toml、.gitignore を追加
(終了コード: 0)
```

> **口頭補足（C言語の場合）**：「今日は、言語は Rust でしたが、点検の流れは C と同じです。静的に調べる（コンパイラ・フォーマッタ・リンタ）、動かして調べる（テスト）、調べた範囲を測る（カバレッジ）という3つの役割で、各ツールが何を見つけ、何を見つけられないかを確かめました。道具が変わっても、この役割分担を押さえておけば、他の言語でも同じ考え方で客観的な指摘を得られます。」
>
> 言語・ツール間の違いは、[c-vs-rust.md](c-vs-rust.md) に表でまとめてあります。

★⇒⇒　ステップごとに残したブランチを見ると、「何をしたら何が変わったか」が全部たどれる。実験のレポートも、この履歴と `git diff` を根拠にして書く。差分を見るのはいつでもできる：

```
git diff step1-draft step3-lint     # 粗削り版 → リント反映版
git diff step4-test step5-fix       # 修正の前後（バグ修正）
git diff -w step1-draft step2-format
```

### ステップ7（予備／各自）ランダムテストと、標準ライブラリとの比較

時間が余ったとき、または各自で試す。固定のテストでは試せない入力を、乱数で大量に作って、標準の `sort` と比べる（C 版の `qsort` との比較に当たる）。さらに、データサイズを変えて実行時間を測り、標準の `sort` と比べる。入力の範囲（長さ0〜64、値 −50〜50）と、ベンチマークのサイズ（100〜20,000）は、C 版と同じである。

> **口頭補足（C言語の場合）**：「ここはランダムテストと性能測定の場面で、言語の違いはあっても、ソフトウェア品質の特に“思いつかない入力への耐性（堅牢性）”と“性能（計算量）”を、ツールで客観的に確かめることは本質的に同じです。C 言語では `qsort` と比べ、`clock_gettime` で時間を測ります。」
>
> 補足：Rust には、性質を満たすか大量に確かめるクレート（`proptest`、`quickcheck`）や、計測のクレート（`criterion`）が一般的ですが、ここでは標準機能（自前の xorshift、`std::time::Instant`）だけで最小限に書いています（外部クレートの取得が要らない）。
>
> 測定では、**必ず `--release` を付けます**。デバッグビルドは最適化がなく、桁違いに遅いからです（C の `-O2` に当たります）。絶対値ではなく、データが増えたときの増え方で比べます（バブルソートは $O(n^2)$ なので、2倍で約4倍）。

```
git switch -c step7-random-bench
cp -r $KIT_DIR/bubble/step7/. .
cargo test --test bubble_sort_random -- --nocapture
cargo run --release --example bubble_bench
```

```
$ cargo test --test bubble_sort_random -- --nocapture
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.25s
     Running tests/bubble_sort_random.rs (target/debug/deps/bubble_sort_random-adca94176d3edd6c)

running 1 test
trials = 10000, failures = 0
test random_inputs_match_std_sort ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s

(終了コード: 0)
```

```
$ cargo run --release --example bubble_bench
   Compiling se_handson v0.1.0 (~/se-handson)
    Finished `release` profile [optimized] target(s) in 0.30s
     Running `target/release/examples/bubble_bench`
size,bubble_sort,std_sort
100,0.000003,0.000000
200,0.000013,0.000001
500,0.000112,0.000003
1000,0.000417,0.000006
2000,0.001486,0.000013
5000,0.009044,0.000041
10000,0.038286,0.000107
20000,0.324002,0.000246
(終了コード: 0)
```

読み取れること：

- ランダムテストは、10,000通りで失敗0件。修正後のコードは、標準の `sort` と同じ結果になった。
- 時間は、データが増えると、おおまかに $n^2$ で伸びる（1,000件→2,000件で約3.6倍、2,000件→5,000件で約6倍、5,000件→10,000件で約4.2倍）。**ただし、10,000件→20,000件は、約8.5倍に跳ねた**。この環境で、3回測っても同じだった（WSL の Rust 1.100.1 では、全体に約2〜4倍速く、10,000件→20,000件は約5.6倍。跳ねる傾向は残るが、程度は環境で違う）。メモリのキャッシュや、分岐予測など、ハードの影響が疑われるが、原因は調べていない。**計算量は目安であり、実測では、途中で傾きが変わることもある**。C 版のリハーサルでは、約3.8倍だった。
- **標準の `sort` は、はるかに速く、差はサイズとともに開く**（1,000件で約70倍、20,000件で約1,300倍）。バブルソートは、実用には向かない。
- 測定値は環境で変わる。

## 5. 振り返り：今日の道具が見つけたこと

|ステップ|道具|見つけたこと|見つけられなかったこと|
|-|-|-|-|
|1|`cargo build`（`-D warnings`）|（警告なし）|比較の向きの間違い|
|2|`cargo fmt`|見た目の不揃い|挙動|
|3|`cargo clippy`|手作業の入れ替え、`Vec` で受ける書き方|比較の向きの間違い|
|4|`cargo test`|降順に整列されること（バグ）|試していない入力の不具合|
|6|`cargo llvm-cov`|テストが実行していない行（`return`、入れ替え）|実行された行が正しいか|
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
  bash ~/se-handson-rust/kit/demo-auto.sh bubble ~/se-handson-demo-bubble
  ```
  新しいディレクトリを作り、ステップ0〜7をすべて自動で実行して、同じブランチを作る。作業ディレクトリを省略すると `~/se-handson-rust-demo-bubble` に作る。既に同じ名前のディレクトリがあると中断するので、別の場所を指定するか、削除してからやり直す。
- `Author identity unknown` と出てコミットできない：`git config --global user.name "名前"` と `git config --global user.email "you@example.com"` を設定する。
- `error: no such command: llvm-cov`：`cargo install cargo-llvm-cov --locked` が済んでいない。
- `error: ... llvm-tools` や、`llvm-profdata` が見つからない：`rustup component add llvm-tools-preview` を実行する。
- `linker 'cc' not found`：C のリンカがない（[マージソート版の「3. 事前準備」](handson-merge.md#3-事前準備配布物と環境)を参照）。
- `cargo llvm-cov` が終了コード1で終わるのは、行カバレッジが規約の100%に届かないためで、異常ではない。
- ステップ4で、テストが**通ってしまう**：`src/lib.rs` が、ステップ3の配布物（`<` のまま）になっているか確認する。ステップ5の修正を、先に入れていないか。

## 7. 他の版から変えた点と、確認してほしい点

- **題材は C 版と同じバブルソートで、書き方も C に近づけた。** 引数に個数 `n` を取り、添字 `a[j - 1]` と、`t` を使った入れ替えで、二重ループを書く。Rust らしい書き方は、clippy の指摘（ステップ3）で出会う。実験項目と流れは、他の版と同じである。
- **バグも C 版と同じ。** 比較の向き（`<`）で、降順に整列する。最初のテストも、C 版と同じ `[1, 2, 3, 4, 5]` である。失敗の出方（`left` が `[5, 4, 3, 2, 1]`）は、マージソート版と同じになる。
- **clippy の指摘は2件。** C 版の clang-tidy は8件ほどだった。理由は、ステップ3の補足のとおり、未初期化・複数宣言が Rust では起きず、識別子の短さが既定では見られないためである。
- **カバレッジの規約は行100%のまま。** C 版の63.64%、Elixir 版の75.00%、マージソート版の81.58%、選択ソート版の94.74%と違い、バブルソート版は80.00%（行）／71.43%（リージョン）で、未実行は `return` と入れ替えの2行である。
- **`n < 2` の早期 return は、Rust では必須でない。** C 版に合わせて残した（ステップ5の補足）。
- **ベンチマークは C 版と同じサイズ**（100〜20,000件）で、標準の `sort` との比較の列を足した。10,000件→20,000件で、約8.5倍に跳ねる（ステップ7）。
- **動作確認の範囲。** 全工程を通して、終了コードと件数を確かめたのは、Linux（Ubuntu 24.04、x86_64）上の Rust 1.97.0 のみである。**macOS、WSL、Debian では未確認**である（マージソート版は、Debian［sudo なし］の Rust 1.99.0 で確認済み）。事前に `check-env.sh` で確認してほしい。clippy の文言やカバレッジの表の形式は、版で変わりうる。
- **カバレッジの計測は、作成環境の都合で代用した。** 作成環境からは、rustup のコンポーネント配布先に届かず、`llvm-tools-preview` を入れられなかった。そのため、Rust 1.97.0（LLVM 22）の出力を、LLVM 20 の `llvm-cov`／`llvm-profdata` で集計した（`LLVM_COV`／`LLVM_PROFDATA` で指定）。実機では `llvm-tools-preview`（rustc と同じ LLVM）が使われるので、結果は同じはずだが、表の細部が違う可能性がある。
- **ベンチマークの値**は、環境で変わる。
- **カバレッジの数値は、Rust の版で変わる。** この版の数値（行80.00%、リージョン71.43%）は Rust 1.97.0 の結果である。**WSL の Rust 1.100.1 では、行は同じ 80.00%（10行中2行が未実行）で、リージョンが 78.57%（14個中3個が未実行）**だった。流れと終了コードは同じである。
