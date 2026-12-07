# se-handson-rust：ソフトウェア評価ハンズオン（Rust・約20分）

整列アルゴリズムを題材に、「書く → 整形 → リント → テスト（失敗）→ 修正 → カバレッジ」の点検の流れを、
コマンドと `git diff` の before/after で一周する教材です。C 言語版（バブルソート）と**実験項目は同じ**で、
言語とツールを Rust 用に置き換えています。実演では、各ステップで C 言語との対応を口頭で補足します。

題材は3つあります（どれも、流れと実験項目は同じです）。

|題材|向いている人|手順書|
|-|-|-|
|バブルソート|**事前の演習**。C 言語版に、書き方もバグも最も近い|[docs/handson-bubble.md](docs/handson-bubble.md)|
|選択ソート|Rust の初学者。ループと `swap` だけで読める|[docs/handson-selection.md](docs/handson-selection.md)|
|マージソート|再帰に慣れている人。clippy の指摘を「見送る」例がある|[docs/handson-merge.md](docs/handson-merge.md)|

使うツール（両題材で共通）：

|目的|ツール|
|-|-|
|コンパイラ警告|`RUSTFLAGS="-D warnings" cargo build`|
|フォーマッタ|`cargo fmt`（rustfmt）|
|リンタ|`cargo clippy`（pedantic・nursery 有効）|
|テスト|`cargo test`|
|カバレッジ|`cargo llvm-cov`（行・リージョン・関数）|

## クイックスタート

Rust 1.81 以上（動作確認：1.97.0、Linux）を、rustup で入れてから：

```
rustup component add rustfmt clippy llvm-tools-preview
cargo install cargo-llvm-cov --locked          # コンパイルに1〜3分
git clone https://github.com/keith-river/se-handson-rust.git ~/se-handson-rust
bash ~/se-handson-rust/kit/check-env.sh        # 環境の点検
```

- C 言語との対応表（口頭補足の根拠）：[docs/c-vs-rust.md](docs/c-vs-rust.md)
- 自動再生（全ブランチ入りの完成版リポジトリを作る）：`bash kit/demo-auto.sh bubble`（または `selection`、`merge`）。作業ディレクトリを省略すると `~/se-handson-rust-demo-<題材>` に作ります
- 実行ログの実例：[sample-logs/](sample-logs/)

## 構成

```
docs/             手順書と、C 言語との対応表
kit/              配布物（step0＝共通、merge/・selection/＝題材ごとの step1〜7、check-env.sh、demo-auto.sh）
sample-logs/      リハーサルで得た実ログ（題材ごと。Rust 1.97.0）
```

## 既知の制限

- 動作確認：Linux（Ubuntu 24.04）の Rust 1.97.0（3題材とも）。マージソート版は、Debian（管理者権限なし）の Rust 1.99.0 でも通ることを確認済みです。WSL（Ubuntu）の Rust 1.100.1 でも、3題材とも最後まで通ることを確認済みです（カバレッジの数値と表示は、版で変わります）。macOS は未確認です。
- 分岐カバレッジは、stable の Rust では出ません（nightly の `--branch` のみ）。
- 作成環境から rustup の配布先に届かなかったため、カバレッジは LLVM 20 のツールで代用して集計しました（手順書の末尾を参照）。

## ライセンス

MIT（[LICENSE](LICENSE)）。
