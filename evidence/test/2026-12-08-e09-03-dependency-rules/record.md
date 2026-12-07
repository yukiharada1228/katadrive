# 禁止依存の検査（E09-03）の正例・負例の実行

```text
record_format: katadrive-manual-evidence/v0
issue: E09-03
requirement_ids: ARCH-01, CORE-04, CORE-01
kind: test-run
actor_type: ai
actor_role: 実装担当（E09-03）
ai_model: Claude Opus 5.5（Claude Agent SDK のワークフロー・サブエージェント）
started_at: 2026-12-08T03:07:00+09:00   # 概算（commands.sh の開始時刻を記録しておらず，ログの更新時刻 03:08:54 と所要時間から推定）
finished_at: 2026-12-08T03:09:05+09:00  # logs/clippy-probe.out の更新時刻
source_commit: 59c448cc01f70670dc34598a297684befbd3293c
base_commit: none
head_commit: none
worktree_clean: true        # 追跡対象の変更なし．未追跡は本ディレクトリ（commands.sh，clippy-probe.sh，logs/）だけ
config: rust-toolchain.toml, Cargo.toml, Cargo.lock, docs/development/dependency-allowlist.toml, docs/development/dependency-exceptions.toml
config_sha256: rust-toolchain.toml 91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74, Cargo.toml 3db83ea65fe39a9d753f20c7e8bc337021b1efb7d3a4b341485d9bb82fce9181, Cargo.lock 555f0baf0353447688484f10f4ea147233e51cce96d4c095fdd0406baba2cc3d, dependency-allowlist.toml e5e5e30882081b53c85572a03561056cd88d321040ba9877e00c43be195d3705, dependency-exceptions.toml b9919d01ea8bb0c39ded0d2a34af83d87bedf5caa51305bef3f14c712264e72c
tools:
  - rustc 1.97.1 (8bab26f4f 2026-07-14)
  - cargo 1.97.1 (c980f4866 2026-06-30)
  - clippy 0.1.97 (8bab26f4f6 2026-07-14)
  - Python 3.14.2
environment: macOS 26.5, arm64
inputs:
  - scripts/deps/check_deps.py  sha256:b318c846f45e1cdddd49080d360242491b9d03f06cc21839df4d45194d96880d
  - scripts/deps/tests/test_check_deps.py  sha256:02f565a5743dc5c3b7ca0a8e29c354a366e668082f78c519b4f2cd80f80c0bc0
  - scripts/ci/check.sh  sha256:b0ace1e51258a3461645deadbb884aca4319ffb48e126e6755c06cf2ad877dd7
  - examples/cabin-lighting/domain/clippy.toml  sha256:dba73537b158b251ce3765b9f832248e666c7f5bec1e6fd2795ebbdb3d471e31
  - examples/cabin-lighting/app/clippy.toml  sha256:4e60fe81cf2f5cf0917f520d4e0fa5a22f86dceaaf0a5d0789978c7838673016
commands:
  - cmd: scripts/ci/check.sh deps            # 正例（リポジトリそのもの）
    exit_code: 0
    result: passed
    log: logs/p0-check-deps.out
  - cmd: scripts/ci/check.sh deps-selftest   # 正例1件・負例16件・単体テスト（計25件）
    exit_code: 0
    result: passed
    log: logs/selftest.out
  - cmd: scripts/ci/check.sh fmt clippy test
    exit_code: 0
    result: passed
    log: logs/fmt-clippy-test.out
  - cmd: "AC1: コピーでドメインに extern crate std と std::time::Instant::now() を追加し scripts/ci/check.sh deps"
    exit_code: 1
    result: passed            # 合否基準は「失敗すること」．DR-05 の5件
    log: logs/ac1-std-check-deps.out
  - cmd: "AC1（参考）: 同じコピーで cargo build -p kd-lighting-domain --target thumbv7em-none-eabihf --locked"
    exit_code: 101
    result: passed            # can't find crate for `std` で失敗すること
    log: logs/ac1-std-mcu-build.out
  - cmd: "AC1（変種）: コピーでドメインが unicode-normalization に依存（Cargo.lock を更新）し scripts/ci/check.sh deps"
    exit_code: 1
    result: passed            # DR-01，HS-4（feature std・alloc）
    log: logs/ac1-std-feature-check-deps.out
  - cmd: "AC2: コピーでドメインが kd-lighting-host（composition）に依存（Cargo.lock を更新）し scripts/ci/check.sh deps"
    exit_code: 1
    result: passed            # DR-01，DR-07
    log: logs/ac2-platform-check-deps.out
  - cmd: "AC3: コピーでドメインが kd-graph（host-tool）に依存（Cargo.lock を更新）し scripts/ci/check.sh deps"
    exit_code: 1
    result: passed            # DR-01，HS-1，HS-3，HS-4
    log: logs/ac3-host-tool-check-deps.out
  - cmd: "AC3（変種）: 同じ変更で Cargo.lock を更新せずに scripts/ci/check.sh deps"
    exit_code: 1
    result: passed            # --locked により cargo tree が失敗し not_run（check.sh では failed）
    log: logs/ac3-stale-lock-check-deps.out
  - cmd: bash evidence/test/2026-12-08-e09-03-dependency-rules/clippy-probe.sh
    exit_code: 0
    result: passed            # ドメインだけで disallowed_* の警告5件（別名経由を含む）．application では0件
    log: logs/clippy-probe.out
outputs:
  - none
result: passed
supersedes: none
```

## 目的と前提

E09-03の受入条件1〜3（std依存・platform crateへの参照・ホストツールの依存の負例でCIが失敗する）を，CIのワークフローが実行するのと同じコマンド（`scripts/ci/check.sh deps`）で確かめる．負例はリポジトリのコピー（一時ディレクトリ）に適用し，リポジトリ自体は変更しない．依存を追加する負例は，実際のPRと同じく `Cargo.lock` をコピー内で更新してから検査する（`cargo metadata` を `--locked` なしで1回実行）．

合否基準（実行前に設定）: 正例は終了コード0，負例は終了コード0以外で，期待する規則IDの `ERROR` 行が出ること．

GitHub Actions上のCIは実行していない（`not_run`．このアカウントのジョブにランナーが割り当てられない．2026-12-07時点）．本記録はローカルの実行である．

## 手順

`evidence/test/2026-12-08-e09-03-dependency-rules/commands.sh` をリポジトリのルートで実行した．ログの絶対パスは `<repo>`・`<tmp>` に置き換えた．Clippyの補助（`docs/development/dependency-rules.md` §6）は `clippy-probe.sh` で確かめた．

## 結果

| ケース | 終了コード | 違反した規則ID |
|---|---|---|
| 正例（リポジトリ） | 0 | なし |
| AC1 std（`extern crate std`，`Instant`） | 1 | DR-05 |
| AC1 std feature（`unicode-normalization`） | 1 | DR-01，HS-4 |
| AC2 platform（`kd-lighting-host`） | 1 | DR-01，DR-07 |
| AC3 host tool（`kd-graph`） | 1 | DR-01，HS-1，HS-3，HS-4 |
| AC3 `Cargo.lock` 未更新 | 1 | （`cargo tree --locked` の失敗．not_run） |
| 自己テスト | 0 | 25件成功 |

## 解釈

- 3つの受入条件の負例は，いずれもCIと同じコマンドで失敗した．ワークフロー（`ci-deps.yml`）はこのコマンドだけを実行するため，ランナーが割り当てられれば同じ結果になると推測する（未確認）．
- `Cargo.lock` を更新しない場合も失敗するが，その場合は規則IDが出ない．規則違反の理由を確かめるには `Cargo.lock` を更新して再実行する．

## 未確認事項・既知の制限

- GitHub Actions上での実行（Ubuntu 24.04のPythonの版，ネットワーク越しのレジストリ索引の取得を含む）は未確認．
- 検査できない範囲は `docs/development/dependency-rules.md` §5に記載した．
