# CI検査のローカル再現（クリーンクローン・負例・未実行の表示）

```text
record_format: katadrive-manual-evidence/v0
issue: E04-05
requirement_ids: OPS-01, VFY-01
kind: test-run
actor_type: ai
actor_role: 実装担当（E04-05）
ai_model: Claude Opus 5.5（Claude Code のサブエージェント）
started_at: 2026-12-07T08:58:00Z
finished_at: 2026-12-07T09:05:00Z
source_commit: e8ab5cbe9809a58bd69ecc8999a671728988c02d
base_commit: 31e29b20e715fa19abf17bf64ac1f600ccd34385
head_commit: none
worktree_clean: true        # 正例（クリーンクローン）について．負例は下記「手順」の注を参照
config: rust-toolchain.toml, Cargo.toml, Cargo.lock
config_sha256: rust-toolchain.toml 91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74, Cargo.toml 3db83ea65fe39a9d753f20c7e8bc337021b1efb7d3a4b341485d9bb82fce9181, Cargo.lock c275252844a09ae632924eb19abf96f1d8efd31653076125d82ff089226db174
tools:
  - rustup 1.29.3 (edbc831ce 2026-11-02)
  - rustc 1.97.1 (8bab26f4f 2026-07-14)
  - cargo 1.97.1 (c980f4866 2026-06-30)
  - rustfmt 1.9.0-stable (8bab26f4f6 2026-07-14)
  - clippy 0.1.97 (8bab26f4f6 2026-07-14)
  - GNU Make 3.81
  - Apple clang version 21.0.0 (clang-2100.0.123.102)   # CC=gcc はmacOSではApple clangを指す
environment: macOS 26.5, arm64
inputs:
  - scripts/ci/check.sh  sha256:df2e98e5d32eb05fb94eb26bbc69da58fa9d5b18fe3e16988aeebe3b0a1f1ff3
commands:
  - cmd: scripts/ci/setup-rust.sh   # 空の RUSTUP_HOME で実行（ツールチェーンを新規に導入）
    exit_code: 0
    result: passed
    log: none
  - cmd: CC=gcc scripts/ci/check.sh all   # クリーンクローン，上記の新規ツールチェーン
    exit_code: 0
    result: passed
    log: logs/clean-clone-check-all.out
  - cmd: CC=no-such-cc scripts/ci/check.sh all   # 負例（fmt・clippy・testに誤りを注入，Cコンパイラなし）
    exit_code: 1
    result: passed            # 期待どおり fmt/clippy/test が failed，c-harness が not_run で非0終了
    log: logs/negative-check-all.out
  - cmd: scripts/ci/check.sh c-harness   # 負例（Cに未使用変数を注入，-Werror）
    exit_code: 1
    result: passed            # 期待どおり failed
    log: logs/negative-c-warning.log
  - cmd: sh summary-cases.sh <repo> <scratch>   # summary.sh に5種類のジョブ結果を与える
    exit_code: 0
    result: passed
    log: logs/summary-cases.out
  - cmd: python3 wfcheck.py <repo>   # 外部アクションのSHA固定とジョブ構成の照合
    exit_code: 0
    result: passed
    log: logs/workflow-pinning.out
outputs:
  - logs/  （SHA256SUMS を参照）
result: passed
supersedes: none
```

## 目的と前提

Issue E04-05の受入条件のうち，ローカルで確かめられるもの（クリーンクローンからの1コマンド列での実行，負例での失敗，未実行の表示，外部アクションの固定）を確かめる．GitHub Actions上のCIは，このアカウントのジョブにランナーが割り当てられず待機状態のまま進まないため（2026-12-07時点），実行していない（`not_run`）．

## 手順

1. 正例: ブランチ `issue/e04-05`（`e8ab5cb`）を作業領域へ `git clone` し，空の `RUSTUP_HOME` で `scripts/ci/setup-rust.sh` を実行してから `CC=gcc scripts/ci/check.sh all` を実行した．
2. 負例（全検査）: コミット前の作業ツリー（`31e29b2` に本Issueの未コミットの成果物を加えた状態．`worktree_clean: false` 相当）で，`tools/graph/src/lib.rs` に整形されていない未使用関数 `fn  unused(){}` を，`tools/harness/tests/negative.rs` に失敗するテスト（`assert_eq!(1 + 1, 3)`）を一時的に加え，`CC=no-such-cc scripts/ci/check.sh all` を実行した．終了後に注入を取り除いた．
3. 負例（C）: `tools/harness/c/src/harness_selftest.c` の `main` に未使用変数を一時的に加え，`scripts/ci/check.sh c-harness` を実行した．終了後に元へ戻した．
4. 未実行の表示: `summary-cases.sh` で `scripts/ci/summary.sh fmt <結果>` を `success`，`failure`，`skipped`，`cancelled`，空文字の5通りで実行し，`GITHUB_STEP_SUMMARY` に書かれた表の行と終了コードを記録した．
5. 外部アクションの固定: `wfcheck.py` で `.github/workflows/*.yml` の `uses:` が40桁のコミットSHAで固定されていること，`ci-*.yml` のジョブ構成，`--workspace` とMCUターゲットの同時指定（ADR-0005 HS-5）がないことを照合した．SHAとタグの対応は `gh api repos/actions/checkout/git/ref/tags/v4.2.2` と `gh api repos/actions/upload-artifact/git/ref/tags/v7.0.2` で確かめた（いずれも `object.type` が `commit`）．

ログの中の作業領域の絶対パスは `<clone>`，`<worktree>`，`<scratch>` に置き換えた（`evidence/README.md` §5）．

## 結果

- 正例: `fmt`，`clippy`，`test`，`c-harness` がすべて `passed`，終了コード0（`logs/clean-clone-*.log`）．
- 負例（全検査）: `fmt` は差分を検出して `failed`，`clippy` は `dead_code`（`-D warnings`）で `failed`，`test` は失敗するテストで `failed`，`c-harness` は `no-such-cc` が見つからず `not_run`．全体の終了コード1．
- 負例（C）: `-Werror,-Wunused-variable` で `failed`，終了コード1．
- 未実行の表示: `success` → 「成功」・終了コード0．`failure` → 「失敗」・1．`skipped` → 「未実行（スキップ）」・1．`cancelled` → 「未実行（取消）」・1．空文字 → 「未実行（結果不明: ''）」・1．

## 制限

- 別OS・コンテナでの再現は行っていない（`not_run`）．Docker の `ubuntu:24.04` コンテナでの実行を試みたが，ローカルのDockerのストレージが読み取り専用でイメージを取得できず，開始できなかった．正例はホストと同じmacOS上の別ディレクトリへのクリーンクローンと，新規の `RUSTUP_HOME` で行った．
- CIが使う `ubuntu-24.04` の `gcc` では実行していない．Apple clangとGCCで警告の出方が異なる可能性がある（未確認）．
- GitHub Actions上での `ci.yml` の挙動（再利用ワークフロー，`skip` 入力，サマリ，artifact）は未確認（`not_run`）．
