# 禁止依存の検査（E09-03）の正例・負例の実行

```text
record_format: katadrive-manual-evidence/v0
issue: E09-03
requirement_ids: ARCH-01, CORE-04, CORE-01
kind: test-run
actor_type: ai
actor_role: 実装担当（E09-03）
ai_model: Claude Opus 5.5（Claude Agent SDK のワークフロー・サブエージェント）
started_at: 2026-12-08T03:15:20+09:00   # 概算（commands.sh の所要時間 72秒と終了時刻から推定）
finished_at: 2026-12-08T03:17:37+09:00  # clippy-probe.sh の終了時刻
source_commit: c975879daa4969fc02d47a633f48cf8b67e08e83   # develop 55686d8（E10-01 #241 を含む）へ rebase した後のコミット
base_commit: 55686d8 (origin/develop)
head_commit: none
worktree_clean: true        # 実行開始時に変更なし．実行中に変わったのは本ディレクトリの logs/（実行が上書き）だけ
config: rust-toolchain.toml, Cargo.toml, Cargo.lock, docs/development/dependency-allowlist.toml, docs/development/dependency-exceptions.toml
config_sha256: rust-toolchain.toml 91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74, Cargo.toml 0041f332877eaaf0ca630b6a602faa35c1ced9b575e8a4bc0fa97f8ec9c1cc75, Cargo.lock 947eab6551ecbf19c484dc2a589b63e8aae9fd0cce4330b7466a1794b05943c9, dependency-allowlist.toml e5e5e30882081b53c85572a03561056cd88d321040ba9877e00c43be195d3705, dependency-exceptions.toml c436a2d6009ccf685c924a2c2c3d5938350cc31a4b441ee9529bf4c62b99cc50
tools:
  - rustc 1.97.1 (8bab26f4f 2026-07-14)
  - cargo 1.97.1 (c980f4866 2026-06-30)
  - clippy 0.1.97 (8bab26f4f6 2026-07-14)
  - Python 3.14.2
environment: macOS 26.5, arm64
inputs:
  - scripts/deps/check_deps.py  sha256:d10d0f76378cd83d3d950c3c9955be30d535237a6cd67e77f57a6dc20036326c
  - scripts/deps/tests/test_check_deps.py  sha256:93f5ad9d761787fd1f1f04c0e0006ede8383a84a422ef2f7b1d579ad4e7677c0
  - scripts/ci/check.sh  sha256:dbc9866a218ea2addf14da556f092f21176a5ba21881ee36a686759fa4e250fb
  - examples/cabin-lighting/domain/clippy.toml  sha256:dba73537b158b251ce3765b9f832248e666c7f5bec1e6fd2795ebbdb3d471e31
  - examples/cabin-lighting/app/clippy.toml  sha256:4e60fe81cf2f5cf0917f520d4e0fa5a22f86dceaaf0a5d0789978c7838673016
commands:
  - cmd: scripts/ci/check.sh deps            # 正例（リポジトリそのもの）
    exit_code: 0
    result: passed
    log: logs/p0-check-deps.out
  - cmd: scripts/ci/check.sh deps-selftest   # 正例1件・負例16件・単体テスト（計26件）
    exit_code: 0
    result: passed
    log: logs/selftest.out
  - cmd: scripts/ci/check.sh fmt clippy test
    exit_code: 0
    result: passed
    log: logs/fmt-clippy-test.out
  - cmd: scripts/ci/check.sh no-std no-std-selftest   # E10-01 の検査（rebase 後に check.sh を共有するため）
    exit_code: 0
    result: passed
    log: logs/no-std-checks.out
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

2026-12-08にE10-01（#241）がマージされた `develop`（55686d8）へrebaseし，`scripts/ci/check.sh`・`ci.yml`・`reproduce.md` の競合を両方の検査（`no-std*` と `deps*`）を残して解消した後に，全ケースを再実行した．前回の実行（source_commit 59c448c）の記録は本記録で置き換えた．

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
| 自己テスト | 0 | 26件成功 |
| E10-01の `no-std`・`no-std-selftest`（rebase後） | 0 | — |

## 解釈

- 3つの受入条件の負例は，いずれもCIと同じコマンドで失敗した．ワークフロー（`ci-deps.yml`）はこのコマンドだけを実行するため，ランナーが割り当てられれば同じ結果になると推測する（未確認）．
- `Cargo.lock` を更新しない場合も失敗するが，その場合は規則IDが出ない．規則違反の理由を確かめるには `Cargo.lock` を更新して再実行する．

## 未確認事項・既知の制限

- GitHub Actions上での実行（Ubuntu 24.04のPythonの版，ネットワーク越しのレジストリ索引の取得を含む）は未確認．
- 検査できない範囲は `docs/development/dependency-rules.md` §5に記載した．
