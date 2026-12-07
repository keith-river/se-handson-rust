#!/usr/bin/env bash
# ツールがそろっているかの点検（事前に各自1回だけ実行する）
KIT_DIR="$(cd "$(dirname "$0")" && pwd)"
ng=0
ok() { echo "OK   $1"; }
bad() { echo "NG   $1"; ng=1; }

for cmd in git cargo rustc cc; do
  if command -v "$cmd" >/dev/null 2>&1; then ok "$cmd ($(command -v "$cmd"))"; else bad "$cmd が見つかりません"; fi
done
[ "$ng" = 1 ] && { echo "→ 先に Rust（rustup）と C のリンカ（cc）を入れてください（手順書の「事前準備」）"; exit 1; }

ver=$(rustc --version | awk '{print $2}')
echo "     rustc $ver"
major=${ver%%.*}; rest=${ver#*.}; minor=${rest%%.*}
if [ "$major" -gt 1 ] 2>/dev/null || { [ "$major" -eq 1 ] && [ "$minor" -ge 81 ]; } 2>/dev/null; then
  ok "Rust 1.81 以上"
else
  bad "Rust 1.81 以上が必要です（今は $ver）。rustup update を実行してください"
fi

cargo fmt --version >/dev/null 2>&1 && ok "フォーマッタ（rustfmt）" || bad "rustfmt がありません（rustup component add rustfmt）"
cargo clippy --version >/dev/null 2>&1 && ok "リンタ（clippy）" || bad "clippy がありません（rustup component add clippy）"
if cargo llvm-cov --version >/dev/null 2>&1; then
  ok "カバレッジ（cargo-llvm-cov）"
else
  bad "cargo-llvm-cov がありません（cargo install cargo-llvm-cov --locked）"
fi
if command -v rustup >/dev/null 2>&1 && ! rustup component list --installed 2>/dev/null | grep -q '^llvm-tools'; then
  if [ -z "${LLVM_COV:-}" ]; then bad "llvm-tools がありません（rustup component add llvm-tools-preview）"; fi
fi

# 実際に、整形・リント・カバレッジが通るかを、配布物で試す
tmp=$(mktemp -d)
cp -r "$KIT_DIR"/step0/. "$tmp"/
cp -r "$KIT_DIR"/merge/step5/. "$tmp"/
cp -r "$KIT_DIR"/merge/step6/. "$tmp"/
if (cd "$tmp" && cargo fmt --check >/dev/null 2>&1); then ok "cargo fmt が動く"; else bad "cargo fmt が動きません"; fi
if (cd "$tmp" && cargo clippy --all-targets -- -D warnings >/dev/null 2>&1); then ok "cargo clippy が動く"; else bad "cargo clippy が動きません（初回は依存の取得のためネットワークが必要）"; fi
if (cd "$tmp" && cargo test >/dev/null 2>&1); then ok "cargo test が動く"; else bad "cargo test が動きません"; fi
if (cd "$tmp" && cargo llvm-cov --fail-under-lines 100 >/dev/null 2>&1); then ok "カバレッジ計測が動く（100%）"; else bad "カバレッジ計測が動きません"; fi
rm -rf "$tmp"

# git のコミット者情報（未設定だと、ハンズオンのコミットがすべて失敗する）
if [ -n "$(git config --get user.name)" ] && [ -n "$(git config --get user.email)" ]; then
  ok "git の user.name / user.email"
else
  bad "git の user.name / user.email が未設定（git config --global user.name \"名前\" と user.email を設定）"
fi

[ "$ng" = 0 ] && echo "準備完了" || { echo "上の NG を解消してください"; exit 1; }
