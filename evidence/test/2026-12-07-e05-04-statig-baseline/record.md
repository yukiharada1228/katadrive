# ベースラインD（statig）の検査: ビルド・Lint・テスト・no_std・全ゴールデン・意図的な欠陥

```text
record_format: katadrive-manual-evidence/v0
issue: E05-04
requirement_ids: EXP-01, LGT-001, LGT-003
kind: test-run
actor_type: ai
actor_role: 実装担当（E05-04）
ai_model: Claude Opus 5.5（claude-opus-5-5．Claude Code のサブエージェント）
started_at: 2026-12-07T13:18:27Z
finished_at: 2026-12-07T13:19:26Z
source_commit: f8e591329ae425e5a7d1e922227267597e1496f9
base_commit: none
head_commit: none
worktree_clean: true        # 追跡対象のファイルに未コミットの変更なし．本ディレクトリ（未追跡）だけが追加されていた
config: rust-toolchain.toml, benchmarks/statig/Cargo.toml, benchmarks/statig/Cargo.lock
config_sha256: rust-toolchain.toml 91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74, benchmarks/statig/Cargo.toml 277c752bb34d46f58e7f29c1aa0e635ac3ac54199428ee47e0e4ec30e7746f9d, benchmarks/statig/Cargo.lock 6a54c77dabeb5c6250e88ee0cc4a4565e7d66e7d1bb51d1caf15519b609efafd
tools:
  - rustc 1.97.1 (8bab26f4f 2026-07-14)
  - cargo 1.97.1 (c980f4866 2026-06-30)
  - clippy 0.1.97 (8bab26f4f6 2026-07-14)
  - rustfmt 1.9.0-stable (8bab26f4f6 2026-07-14)
  - cargo-audit-audit 0.22.2（advisory-db c3bc49d6e15567a54597cb9be2abb292001b7f6e）
  - Python 3.14.2
  - rustc 1.98.0 (88d9e12ae 2026-08-18)   # 手順7だけ．リポジトリ外の一時ディレクトリでは rust-toolchain.toml が効かない
environment: macOS 26.5, arm64
inputs:
  - docs/requirements/lighting.md  sha256:17eefa51e3ca65a3c8d1f793f0bc750fd44185372dbe5b28c78cf657b7f46d4f
  - docs/requirements/lighting-transitions.csv  sha256:7666a5ca47de69f0df0975ab55cb0ffa98ca47900a41db608481111a1edb90b1
  - testdata/golden/*.jsonl（16ファイル．各SHA-256は out/harness-golden.json の inputs にあり，testdata/golden/README.md §7 の凍結値と一致）
commands:
  - cmd: sh evidence/test/2026-12-07-e05-04-statig-baseline/commands.sh
    exit_code: 0
    result: passed            # 以下の各手順の結果
    log: none（手順ごとのログは次の行）
  - cmd: benchmarks/statig/ci.sh evidence/test/2026-12-07-e05-04-statig-baseline/out/harness-golden.json   # cargo clean の後
    exit_code: 0
    result: passed            # fmt，clippy -D warnings，test，thumbv7em-none-eabihf の lib ビルド，全ゴールデン16シナリオ合格
    log: logs/ci.log
  - cmd: scripts/ci/check.sh fmt clippy test
    exit_code: 0
    result: passed            # KataDrive のワークスペースの検査に影響しないこと
    log: logs/root-checks.log
  - cmd: python3 evidence/test/2026-12-07-e05-04-statig-baseline/mutants.py
    exit_code: 0
    result: passed            # 6種類の意図的な欠陥が全てテストで検出された
    log: logs/mutants.log, logs/mutant-m1.log 〜 logs/mutant-m6.log
  - cmd: python3 evidence/test/2026-12-07-e05-04-statig-baseline/compile_fail_reasons.py
    exit_code: 0
    result: passed            # compile_fail の4行が意図したエラーコードで失敗し，対照の1行はコンパイルできる
    log: logs/compile-fail-reasons.log
  - cmd: python3 scripts/security/audit.py --lockfile benchmarks/statig/Cargo.lock
    exit_code: 0
    result: passed            # 脆弱性・unsound なし．保守終了の警告1件（RUSTSEC-2026-0173）
    log: logs/audit.log
  - cmd: cargo tree -e normal / loc.py / cargo report future-incompatibilities
    exit_code: 0
    result: passed            # 記録の取得のみ（合否判定なし）
    log: out/cargo-tree-normal.txt, out/loc.txt, logs/future-incompat.log
  - cmd: statig 0.4.1 の before_transition の引数順の確認（raw/hook-order-check.rs を一時ディレクトリで cargo run）
    exit_code: 0
    result: passed            # 記録の取得（README §5 L-09）
    log: logs/hook-order.log
outputs:
  - out/harness-golden.json（SHA256SUMS を参照）
  - out/loc.txt, out/cargo-tree-normal.txt
  - raw/effort-record.json（実装工数．E06-05の形式）
result: passed
supersedes: none
```

## 目的と前提

Issue E05-04 の受入条件のうち機械的に確かめられるものを，実装のコミット `f8e5913` でローカルに実行して確かめる．合否基準（実行前に設定）:

1. `benchmarks/statig/ci.sh` が終了コード0（fmt・clippy `-D warnings`・テスト全件・`thumbv7em-none-eabihf` での no_std ビルド・`kd-harness run` の全ゴールデン16シナリオが `passed`）．
2. 6種類の意図的な欠陥（`mutants.py` の m1〜m6）のそれぞれで `cargo test` が失敗する（E24-01 の検証計画と同じ方法）．
3. compile-fail の doctest が意図した理由（エラーコード）で失敗する．

GitHub Actions 上のCI（`.github/workflows/baseline-statig.yml`）は，このアカウントのジョブにランナーが割り当てられないため（2026-12-07時点）実行していない（`not_run`）．同じコマンドを本記録でローカルに実行した．

## 手順

`commands.sh` をリポジトリのルートで実行した．ログの中の作業領域の絶対パスは `<worktree>` と `<home>` に置き換えた（`evidence/README.md` §5）．

## 結果

- 手順1: 全ゴールデン16シナリオ（判断13・期限監視3，215ステップ）が `passed`．アダプタの能力は `decision deadline state inject wide` で，`not_run`・`not_compared` はない（`out/harness-golden.json` の `overall: passed`）．テストは unit（要求ごと）15，遷移表の行単位1（69行・5,904ケース），境界値 6＋7，property 3，compile-fail doctest 4 が全て成功．
- 手順2: 6種類の欠陥が全てテストで検出された．ゴールデンは m2〜m6 を検出し，m1（復帰条件から保留中指令の確認を外す）を検出しなかった（16シナリオ全て `passed`）．

  | 欠陥 | 失敗したテスト | ゴールデンで失敗したシナリオ |
  |---|---|---|
  | m1 復帰条件が保留中指令を見ない | 遷移表の行単位，`lgt_003_2_...` | なし |
  | m2 FAULT中の入力期限切れで指令を出す | 遷移表の行単位，property，`lgt_004_1_...` | S07 |
  | m3 自動輝度を切り上げる | `lgt_002_4_...` | S03 |
  | m4 保留中でも新しい指令を出す | 遷移表の行単位，property，`lgt_005_2_...`，`lgt_005_6_...` | S05，S10，S11 |
  | m5 指令IDが65535の次に2へ巡回 | `lgt_005_2_command_id_wraps_...` | S12 |
  | m6 入力期限を1 ms遅れて判定 | `lgt_004_2_...` 2件 | M01，M02，M03 |

- 手順3: 4行がそれぞれ E0063・E0423・E0308・E0423 で失敗し，正しく構築した対照の1行はコンパイルできた．
- KataDrive のワークスペースの fmt・clippy・test は `passed`（`benchmarks/` はワークスペースから除外されている）．
- アドバイザリ検査は `passed`．警告 `RUSTSEC-2026-0173`（proc-macro-error2 2.0.1 は保守終了）．
- `before_transition` は（遷移先，遷移元）の順に引数を受けた（`before_transition source=B target=A`）．
- 実装工数の記録 `raw/effort-record.json` は `python3 scripts/evaluation/validate_effort_record.py --summary` で `OK`（本記録の作成後に実行．AI壁時計時間の合計 0.345 時間）．

## 解釈（推測を含む）

- ゴールデン一致は有限の入力列での一致であり，一般的な正しさを示さない（`docs/evaluation/preregistration.md` §1）．
- m1 をゴールデンが検出しないのは，ゴールデンに「FAULT，確認済み出力0，保留中指令あり」でのRESETが含まれないためと判断した（S06・S07 の T-069 のステップを読んだ）．ゴールデンの追加は E06-02 の範囲であり，本Issueでは変更していない．

## 未確認事項・既知の制限

- GitHub Actions 上での実行（ランナー未割当）．Ubuntu 24.04 での実行．
- 実装担当と別の担当によるレビュー（E05-05）は未実施．
- 意図的な欠陥は作成者が選んだ6種類であり，網羅的な変異テストではない．
