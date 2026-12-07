# ベースラインB（通常のRust）の検査・ゴールデン一致・意図的欠陥の検出

```text
record_format: katadrive-manual-evidence/v0
issue: E05-03
requirement_ids: EXP-01, LGT-001, LGT-002, LGT-003, LGT-004, LGT-005
kind: test-run
actor_type: ai
actor_role: 実装担当（E05-03）
ai_model: Claude Opus 5.5（Claude Agent SDK のワークフロー・サブエージェント）
started_at: 2026-12-07T22:16:34+09:00
finished_at: 2026-12-07T22:17:30+09:00
source_commit: 1c0bf608eaebedbf1442db8a1d422346d8db765c
base_commit: none
head_commit: none
worktree_clean: true        # 実行時点で追跡対象の変更なし．未追跡は本ディレクトリ（commands.sh，mutants.py）だけ
config: rust-toolchain.toml, benchmarks/rust/Cargo.toml, benchmarks/rust/Cargo.lock
config_sha256: rust-toolchain.toml 91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74, benchmarks/rust/Cargo.toml 19eefc1db5deebba56a0c5f603de20a563bd669244c8ecb752fb39baab27a547, benchmarks/rust/Cargo.lock 6f63f7c7f1df63eda5a9152eab15dad003ce80c180a02a7eb33ae1301d420d7e
tools:
  - rustc 1.97.1 (8bab26f4f 2026-07-14)
  - cargo 1.97.1 (c980f4866 2026-06-30)
  - GNU Make 3.81
  - Apple clang version 21.0.0 (clang-2100.0.123.102)   # CC=gcc はmacOSではApple clangを指す
  - Python 3.14.2
  - cargo-audit-audit 0.22.2   # `cargo audit --version` の出力どおり
environment: macOS 26.5, arm64
inputs:
  - docs/requirements/lighting.md  sha256:17eefa51e3ca65a3c8d1f793f0bc750fd44185372dbe5b28c78cf657b7f46d4f
  - docs/requirements/lighting-transitions.csv  sha256:7666a5ca47de69f0df0975ab55cb0ffa98ca47900a41db608481111a1edb90b1
  - testdata/golden/*.jsonl（16ファイル．各SHA-256は out/golden.json の inputs と testdata/golden/README.md §7 に一致）
commands:
  - cmd: rm -rf benchmarks/rust/target && SOURCE_COMMIT=<source_commit> CC=gcc scripts/ci/check.sh all
    exit_code: 0
    result: passed            # fmt, clippy, test, c-harness, harness, baseline-rust がすべて passed
    log: logs/check-all.out（検査ごとは logs/<検査名>.log）
  - cmd: python3 evidence/test/2026-12-07-e05-03-baseline-b/mutants.py
    exit_code: 0
    result: passed            # 7種の欠陥が全てcargo testで検出された．step 5の負例2件も検出
    log: out/mutants.md, logs/mutants.stderr
  - cmd: python3 scripts/security/audit.py --lockfile benchmarks/rust/Cargo.lock
    exit_code: 0
    result: passed            # 17依存，アドバイザリ該当なし
    log: logs/audit.out
  - cmd: python3 scripts/evaluation/validate_effort_record.py --summary evidence/test/2026-12-07-e05-03-baseline-b/raw/effort-record.json
    exit_code: 0
    result: passed            # 記録の作成後に実行（commands.sh の外）
    log: logs/effort-record-validate.out
outputs:
  - out/golden.json（kd-harness の報告）
  - out/mutants.md
  - raw/effort-record.json
  - SHA256SUMS を参照
result: passed
supersedes: none
```

## 目的と前提

Issue E05-03の受入条件のうち，機械的に確かめられるもの（ゴールデン全シナリオの一致，no_stdかつallocなしのビルド，外部依存がテスト用途以外にないこと，テスト階層）を，CIと同じコマンドで実行して記録する．

合否基準（実行前に決めた）:

1. `scripts/ci/check.sh all` の全検査（新しい `baseline-rust` を含む）が `passed`．`baseline-rust` は `benchmarks/rust/check.sh` の6段（書式，clippy，テスト，`thumbv7em-none-eabihf` 向けライブラリのビルド，alloc・std・依存の検査，ゴールデン全件）がすべて成功すること
2. ゴールデンの報告で `overall: passed`，16シナリオ全てが `passed`，`not_run`・`not_compared` なし
3. 意図的な欠陥（7種）がそれぞれテストで検出される．`check.sh` 段5の負例（`extern crate alloc` の追加，通常の依存の追加）が検出される
4. `benchmarks/rust/Cargo.lock` にRustSecのアドバイザリ該当がない（補助．受入条件ではない）

## 手順

`bash evidence/test/2026-12-07-e05-03-baseline-b/commands.sh 1c0bf608eaebedbf1442db8a1d422346d8db765c` をリポジトリのルートで実行した（手順1〜3）．続いて工数記録を書き，検査した（手順4）．保存したログの絶対パスは `<repo>`，`<home>` に置き換えた．

## 結果

1. `check-all`: 6検査すべて `passed`（`logs/check-all.out`）．`baseline-rust` のテストは47件すべて成功（`logs/baseline-rust.log`: unit 2，境界値 7，期限監視 7，プロパティ 5，シナリオ 3，遷移表・要求 20，compile-failのdoctest 3）．段4で `thumbv7em-none-eabihf` 向けにライブラリをビルドし，段5の `cargo tree -e normal,build` の出力は `baseline-b` 自身の1行だけだった
2. ゴールデン: `overall: passed`，16シナリオ・215ステップ，不一致0．アダプタの能力は `decision deadline state inject wide`（`out/golden.json`）
3. 意図的な欠陥（`out/mutants.md`）: 7種すべてで `cargo test` が失敗した．ゴールデンは7種中6種で失敗し，`reset-ignores-pending`（復帰条件で保留中指令を見ない）では成功した．段5の負例2件はどちらも検出された
4. アドバイザリ: 17依存を検査し，該当なし（`logs/audit.out`）

## 解釈（推測を含む）

- 推測: `reset-ignores-pending` をゴールデンが検出しないのは，ゴールデンに「FAULT中に確認済み出力が0のまま保留中指令がある状態でRESETする」手順がないためと考える（シナリオ全件を手順ごとに確かめてはいない．未確認）．本実装ではunitテスト（境界値）とプロパティテストが検出した．
- 欠陥はすべて同じ作成者が選んだ．作成者が誤りやすいと考えた箇所に偏っている可能性がある．

## 未確認事項・既知の制限

- GitHub Actions上の `ci-baseline-rust.yml` は未実行（2026-12-07時点でランナーが割り当てられない）．本記録はローカル実行であり，CIの結果ではない．
- Ubuntu 24.04（CIの実行環境）での実行は未確認．
- `thumbv7em-none-eabihf` はビルドのみで，MCU上での実行・性能は測っていない．
- 別担当によるレビュー（E05-05を含む）は未実施．
