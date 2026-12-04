# se-handson-rust：ソフトウェア評価ハンズオン（Rust・マージソート・約20分）

マージソートを題材に、「書く → 整形 → リント → テスト（失敗）→ 修正 → カバレッジ」の点検の流れを、
コマンドと `git diff` の before/after で一周する教材です。C 言語版（バブルソート）と**実験項目は同じ**で、
言語とツールを Rust 用に置き換えています。実演では、各ステップで C 言語との対応を口頭で補足します。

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
git clone https://github.com/<your-account>/se-handson-rust.git ~/se-handson-rust
bash ~/se-handson-rust/kit/check-env.sh        # 環境の点検
```

- 手順書（台本）：[docs/handson.md](docs/handson.md)
- C 言語との対応表（口頭補足の根拠）：[docs/c-vs-rust.md](docs/c-vs-rust.md)
- 自動再生（全ブランチ入りの完成版リポジトリを作る）：`bash kit/demo-auto.sh ~/se-handson-demo`
- 実行ログの実例：[sample-logs/](sample-logs/)

## 構成

```
docs/             手順書と、C 言語との対応表
kit/              配布物（step0〜step7、check-env.sh、demo-auto.sh）
sample-logs/      リハーサルで得た実ログ（Rust 1.97.0）
```

## 既知の制限

- 動作確認は Linux（Ubuntu 24.04）の Rust 1.97.0 のみです。macOS、WSL、Debian は未確認です。
- 分岐カバレッジは、stable の Rust では出ません（nightly の `--branch` のみ）。
- 作成環境から rustup の配布先に届かなかったため、カバレッジは LLVM 20 のツールで代用して集計しました（手順書の末尾を参照）。

## ライセンス

MIT（[LICENSE](LICENSE)）。
