# 照明例題の数値仕様（オーバーフロー・単位・丸め・境界値）の検査・Lintの負例・ゴールデン比較

```text
record_format: katadrive-manual-evidence/v0
issue: E07-03
requirement_ids: CORE-05, LGT-002
kind: test-run
actor_type: ai
actor_role: 実装担当（E07-03）
ai_model: Claude Opus 5.5（Claude Agent SDK のワークフロー・サブエージェント）
started_at: 2026-12-08T03:10:55+09:00
finished_at: 2026-12-08T03:11:29+09:00
source_commit: 468d617440132fa2edf399ab0c4792181141ebe9
base_commit: none
head_commit: none
worktree_clean: true        # 実行時点で追跡対象の変更なし．未追跡は本ディレクトリ（commands.sh）だけ．手順6〜8は追跡対象のファイルに欠陥を一時的に加え，git checkout -- で戻した（logs/git-status-after.out）
config: rust-toolchain.toml, Cargo.toml, Cargo.lock, examples/cabin-lighting/domain/Cargo.toml, examples/cabin-lighting/app/Cargo.toml
config_sha256: rust-toolchain.toml 91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74, Cargo.toml 3db83ea65fe39a9d753f20c7e8bc337021b1efb7d3a4b341485d9bb82fce9181, Cargo.lock f8e64e4eb2459675f42269e2654d7a07316b327c4923fd4fea5a51a1f6416c48, examples/cabin-lighting/domain/Cargo.toml 4227fb7afdfa88c99a5bd7eb8590e0d66ec75221f286a56df774030c0e0fa403, examples/cabin-lighting/app/Cargo.toml cf52fcc995c01a459f05063d5e5f567ab7504ce36fcdeb465cb6ded24209120f
tools:
  - rustc 1.97.1 (8bab26f4f 2026-07-14)
  - cargo 1.97.1 (c980f4866 2026-06-30)
  - clippy 0.1.97 (8bab26f4f6 2026-07-14)
  - trybuild 1.0.126（dev-dependency，Cargo.lock で固定）
  - Apple clang version 21.0.0 (clang-2100.0.123.102)（cc．ゴールデン生成）
  - Python 3.14.2
environment: macOS 26.5, arm64
inputs:
  - docs/requirements/lighting.md  sha256:17eefa51e3ca65a3c8d1f793f0bc750fd44185372dbe5b28c78cf657b7f46d4f
  - docs/domain/numeric-spec.md  sha256:725eea13f2513e2704d9eb673baf4ba1dd72fae6378c124bb4d4e49a4f6501e1
  - benchmarks/c/src/kd_lighting.c  sha256:9d977df15ca07a13eaa0a00e9bfca388b17fbe109ec40c14ed9682c147568e87
  - benchmarks/c/src/kd_deadline.c  sha256:dfacbd032f8174f8a966a5a2e41e7572c4c7af17e81da90148e02179deda97e0
  - testdata/numeric/c-baseline-a-v1.tsv  sha256:1992634b60ce3aa7a2afa318415548ef529edc934feeca59bdbd9d09ee9577e0
commands:
  - cmd: scripts/ci/check.sh fmt clippy test
    exit_code: 0
    result: passed            # fmt，clippy（-D warnings，数値のLintを含む），test（cargo test --workspace --locked．26テストバイナリ，計76件のテストが成功）
    log: logs/check.out, logs/fmt.log, logs/clippy.log, logs/test.log
  - cmd: python3 scripts/domain/check_numeric_spec.py
    exit_code: 0
    result: passed            # 演算表10行（checked=9，comparison=1），src/ の演算・変換11箇所が全てタグ付きで方針と一致
    log: logs/check-numeric-spec.out
  - cmd: python3 -m unittest discover -s scripts/domain -p 'test_*.py' -v
    exit_code: 0
    result: passed            # 13件（正例2件，負例11件）
    log: logs/checker-selftest.out
  - cmd: python3 scripts/domain/check_numeric_lints.py
    exit_code: 0
    result: passed            # 2crate×（対照1件が通過，負例6件が期待したLintで失敗）
    log: logs/check-numeric-lints.out
  - cmd: scripts/domain/numeric_golden.sh --check
    exit_code: 0
    result: passed            # ベースラインAの出力とゴールデン（1076行）が一致
    log: logs/numeric-golden-check.out
  - cmd: （value.rs に as 変換と + を加えて）scripts/ci/check.sh clippy
    exit_code: 1
    result: passed            # 負例．期待どおり失敗（as_conversions，cast_possible_truncation，arithmetic_side_effects）
    log: logs/negative-ci-clippy.out, logs/negative-ci-clippy.log
  - cmd: （SPAN_PERCENT を 60→61 にして）cargo test -p kd-lighting-domain --locked --test numeric_golden
    exit_code: 101
    result: passed            # 負例．期待どおり失敗（照度33でCは21，変更後は22）
    log: logs/negative-golden-domain.out
  - cmd: （has_reached の >= を > にして）cargo test -p kd-lighting-app --locked --test time_golden
    exit_code: 101
    result: passed            # 負例．期待どおり失敗（起点0・時刻500でCは期限切れ，変更後は未到達）
    log: logs/negative-golden-app.out
  - cmd: cargo build -p kd-lighting-domain -p kd-lighting-app --target thumbv7em-none-eabihf --locked
    exit_code: 0
    result: passed
    log: logs/no-std-build.log
  - cmd: grep -nE '<ADR-0004 DR-05 の語句>' examples/cabin-lighting/domain/src/*.rs examples/cabin-lighting/app/src/*.rs
    exit_code: 0
    result: passed            # 一致は両crateの #![forbid(unsafe_code)] の行だけ
    log: logs/dr05-grep.out
  - cmd: python3 scripts/check_claims/check_claims.py
    exit_code: 0
    result: passed
    log: logs/check-claims.out
  - cmd: python3 scripts/security/check_action_pins.py
    exit_code: 0
    result: passed            # 追加した numeric-spec.yml を含む28ファイル，問題0件
    log: logs/check-action-pins.out
  - cmd: python3 scripts/requirements/check_lighting_spec.py
    exit_code: 0
    result: passed
    log: logs/check-lighting-spec.out
outputs:
  - none                      # 本実行は生成物を作らない（ゴールデンは source_commit に含まれる）
result: passed
supersedes: none
```

## 目的と前提

Issue E07-03の受入条件（全算術演算の分類，as変換と暗黙wrapを禁止するLintのCIでの有効化，各演算の上下限の境界値テスト，ベースラインAとのゴールデン一致）を，source_commit のコードで確かめる．GitHub上のCIはランナーが割り当てられず実行されないため（2026-12-07時点），ワークフローが実行するコマンドをローカルで実行した．

## 手順

`commands.sh` をリポジトリのルートで実行した（`bash evidence/test/2026-12-08-e07-03-numeric-spec/commands.sh`）．手順6〜8は欠陥を一時的に加えて検査が失敗することを確かめ，`git checkout --` で元に戻した．

## 結果

上の `commands` のとおり．負例3件は全て期待どおり失敗し，正例は全て成功した．実行後の `git status --short` は本ディレクトリだけを示した（欠陥の除去を確認）．

## 解釈

- `scripts/ci/check.sh clippy` は `ci-clippy.yml` が実行するコマンドと同じであるため，同じ欠陥を含むPRでは `ci-clippy` が失敗すると推測する（GitHub上では未実行）．
- ゴールデンは境界値と換算の全入力（照度0〜1000）を含み，換算の定数や期限の比較の誤りを検出した．

## 未確認事項・既知の制限

- GitHub Actions（`ci-clippy.yml`，`ci-test.yml`，`numeric-spec.yml`）はランナー未割当のため未実行．Linux（gcc）でのゴールデン生成結果が本実行（macOS，Apple clang）と一致することは未確認である（出力は整数の `printf` だけであり，差は出ないと推測する）．
- compile-failの `.stderr` は aarch64-apple-darwin 上の rustc 1.97.1 で生成した．
- 別担当によるレビューは未実施である．
