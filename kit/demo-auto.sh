#!/usr/bin/env bash
# ハンズオンの全工程（ステップ0〜7）を自動で再生し、同じブランチを作る。
# 使い方: bash demo-auto.sh [merge|selection|bubble] [作業ディレクトリ]
#   題材を省略すると merge（マージソート）。作業ディレクトリを省略すると
#   ~/se-handson-rust-demo-<題材> に作る。
#   LOG_DIR=<dir> を指定すると、各コマンドの出力を <dir>/<タグ>.txt に保存する。
KIT_DIR="$(cd "$(dirname "$0")" && pwd)"
TOPIC=merge
case "${1:-}" in merge|selection|bubble) TOPIC="$1"; shift ;; esac
if [ ! -f "$KIT_DIR/$TOPIC/topic.env" ]; then echo "題材 $TOPIC が見つかりません"; exit 1; fi
# shellcheck disable=SC1090
. "$KIT_DIR/$TOPIC/topic.env"
TOPIC_DIR="$KIT_DIR/$TOPIC"
export KIT_DIR TOPIC_DIR
W="${1:-$HOME/se-handson-rust-demo-$TOPIC}"
export RUST_BACKTRACE=0 CARGO_TERM_COLOR=never NO_COLOR=1

if [ -z "$(git config --get user.name)" ] || [ -z "$(git config --get user.email)" ]; then
  echo "git の user.name / user.email が未設定です。先に次を実行してください："
  echo '  git config --global user.name  "あなたの名前"'
  echo '  git config --global user.email "you@example.com"'
  exit 1
fi
if [ -e "$W" ]; then echo "$W は既にあります。別の場所を指定してください。"; exit 1; fi
[ -n "${LOG_DIR:-}" ] && mkdir -p "$LOG_DIR"

# run <タグ> <コマンド>：コマンドを表示して実行し、終了コードを添える
run() {
  local tag="$1" cmd="$2" out
  out=$( { eval "$cmd"; } 2>&1 </dev/null; echo "(終了コード: $?)" )
  printf '$ %s\n%s\n\n' "$cmd" "$out"
  if [ -n "${LOG_DIR:-}" ]; then printf '$ %s\n%s\n' "$cmd" "$out" > "$LOG_DIR/$tag.txt"; fi
}
step() { printf '\n=== %s ===\n' "$1"; }
quiet() { eval "$1" >/dev/null 2>&1 </dev/null; }

step "ステップ0：作業ディレクトリと git の準備"
mkdir -p "$W" && cd "$W" || exit 1
git init -q -b main
cp -r "$KIT_DIR"/step0/. .
git add -A
git commit -q -m "chore: Cargo.toml、rustfmt.toml、.gitignore を追加"
run s0_log "git log --oneline"

step "ステップ1：粗削り版"
git switch -q -c step1-draft
cp -r "$TOPIC_DIR"/step1/. .
run s1_build 'RUSTFLAGS="-D warnings" cargo build'
git add -A && git commit -q -m "$MSG_DRAFT"

step "ステップ2：フォーマッタ（cargo fmt）"
git switch -q -c step2-format
quiet "cargo fmt"
run s2_diff "git diff"
run s2_diffw "git diff -w"
git add -A && git commit -q -m "style: cargo fmt を適用（整形のみ）"

step "ステップ3：リンタ（clippy）"
git switch -q -c step3-lint
run s3_clippy1 "cargo clippy --all-targets"
cp -r "$TOPIC_DIR"/step3/. .
run s3_clippy2 "cargo clippy --all-targets"
run s3_diff "git diff"
git add -A && git commit -q -m "$MSG_LINT"

step "ステップ4：最初のテスト（失敗する）"
git switch -q -c step4-test
cp -r "$TOPIC_DIR"/step4/. .
run s4_test "cargo test"
git add -A && git commit -q -m "test: 最初のテストを追加（失敗する）"

step "ステップ5：修正"
git switch -q -c step5-fix
cp -r "$TOPIC_DIR"/step5/. .
run s5_diff "git diff"
run s5_test "cargo test"
git add -A && git commit -q -m "$MSG_FIX"

step "ステップ6：カバレッジ"
git switch -q -c step6-coverage
run s6_cov1 "cargo llvm-cov --fail-under-lines 100"
run s6_lines1 "cargo llvm-cov report --text"
cp -r "$TOPIC_DIR"/step6/. .
run s6_stat "git diff --stat"
run s6_cov2 "cargo llvm-cov --fail-under-lines 100"
run s6_lines2 "cargo llvm-cov report --text"
git add -A && git commit -q -m "test: 未実行の経路を網羅するテストを追加（行カバレッジ100%）"

git switch -q main
git merge -q --ff-only step6-coverage

step "ステップ7：ランダムテストとベンチマーク"
git switch -q -c step7-random-bench
cp -r "$TOPIC_DIR"/step7/. .
run s7_random "cargo test --test $RANDOM_TEST -- --nocapture"
run s7_bench "cargo run --release --example $BENCH"
git add -A && git commit -q -m "test: ランダムテストとベンチマークを追加"

git switch -q main
step "まとめ"
run s8_graph "git log --oneline --graph --all --decorate"
run s8_branch "git branch -v"
echo "完了（題材：$TOPIC_JA）: $W"
