# 起動手順のTypestate（TS-1）のcompile-fail・意図的欠陥・実行時検査との比較

```text
record_format: katadrive-manual-evidence/v0
issue: E08-03
requirement_ids: CORE-03, VFY-01 (hypothesis H2)
kind: test-run
actor_type: ai
actor_role: 実装担当（E08-03）
ai_model: Claude Opus 5.5（Claude Agent SDK のワークフロー・サブエージェント）
started_at: 2026-12-08T03:04:08+09:00
finished_at: 2026-12-08T03:05:32+09:00
source_commit: 71a348b038f415679a95dbdd060cf7133dd2f4b7
base_commit: 0c9f3abbe6879b53bae673e980d47fbefd030741   # 分岐元の develop
head_commit: none
worktree_clean: true        # 追跡対象の変更なし．未追跡は本ディレクトリだけ
config: rust-toolchain.toml, Cargo.toml, Cargo.lock, examples/cabin-lighting/app/Cargo.toml
config_sha256: rust-toolchain.toml 91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74, Cargo.toml 3db83ea65fe39a9d753f20c7e8bc337021b1efb7d3a4b341485d9bb82fce9181, Cargo.lock 9842916ddd2627656907a8dbb4dbf04fb970b6655bb521e029214243150b761e, examples/cabin-lighting/app/Cargo.toml 88d39025efed7438b229c26b7c454ca3ddf8bda763d0109261593808ef94efbc
tools:
  - rustc 1.97.1 (8bab26f4f 2026-07-14) / cargo 1.97.1 (c980f4866 2026-06-30)（rust-toolchain.toml）
  - rustc 1.98.0 (88d9e12ae 2026-08-18)（版の更新の確認だけに使用．cargo +1.98.0）
  - trybuild 1.0.126（dev-dependency，Cargo.lock で固定）
  - Python 3.14.2
environment: macOS 26.5, arm64
inputs:
  - docs/adr/0008-state-model.md  sha256:1cbd96d43059960f817ff1d15cfed592ce7962c03db1566c5dad6127cc31f2e9
  - docs/requirements/lighting.md  sha256:17eefa51e3ca65a3c8d1f793f0bc750fd44185372dbe5b28c78cf657b7f46d4f
commands:
  - cmd: scripts/ci/check.sh fmt clippy test
    exit_code: 0
    result: passed            # fmt, clippy (-D warnings), test (cargo test --workspace --locked)
    log: logs/check.out, logs/fmt.log, logs/clippy.log, logs/test.log
  - cmd: cargo test -p kd-lighting-app --test compile_fail --locked
    exit_code: 0
    result: passed            # compile-fail 9件 ok，対照1件 ok，見出しの検査 ok
    log: logs/compile-fail-1.97.1.log
  - cmd: CARGO_TARGET_DIR=target/e08-03-rust-1.98.0 cargo +1.98.0 test -p kd-lighting-app --test compile_fail --locked
    exit_code: 0
    result: passed            # 1.98.0 でも9件の .stderr がすべて一致
    log: logs/compile-fail-1.98.0.log
  - cmd: cargo build -p kd-lighting-app --target thumbv7em-none-eabihf --locked
    exit_code: 0
    result: passed
    log: logs/no-std-build.log
  - cmd: cargo tree -p kd-lighting-app --target thumbv7em-none-eabihf -e features,normal,build --prefix none --locked
    exit_code: 0
    result: passed            # kd-lighting-app と kd-lighting-domain だけ．std・alloc の feature なし
    log: logs/cargo-tree-features-normal-build.out
  - cmd: grep -nE '<ADR-0004 DR-05 の語句>' examples/cabin-lighting/app/src/*.rs
    exit_code: 0
    result: passed            # 一致は lib.rs の #![forbid(unsafe_code)] の1行だけ
    log: logs/dr05-grep.out
  - cmd: grep -nE 'trait |dyn|macro_rules!' examples/cabin-lighting/app/src/*.rs
    exit_code: 1
    result: passed            # 一致なし（終了コード1は grep の「一致なし」）
    log: logs/gate-grep.out
  - cmd: python3 evidence/test/2026-12-08-e08-03-typestate/mutants.py
    exit_code: 0
    result: passed            # 8種の欠陥がすべて cargo test で検出された
    log: out/mutants.md, logs/mutants.stderr
  - cmd: python3 evidence/test/2026-12-08-e08-03-typestate/compare.py target/e08-03-compare
    exit_code: 0
    result: passed            # 下記「手順」の注を参照
    log: out/compare.md, logs/compare.stderr
  - cmd: python3 scripts/security/audit.py
    exit_code: 0
    result: passed            # 35依存，アドバイザリ該当なし
    log: logs/audit.out
  - cmd: python3 scripts/check_claims/check_claims.py
    exit_code: 0
    result: passed            # 違反0件（README 追加前の実行．追加後の再実行は PR 本文に記録）
    log: logs/check-claims.out
outputs:
  - out/mutants.md
  - out/compare.md
  - SHA256SUMS を参照
result: passed
supersedes: none
```

## 目的と合否基準

Issue E08-03の受入条件と検証計画のうち機械的に確かめられるものを，CIと同じコマンドで実行して記録する．合否基準（実行前に決めた）:

1. `scripts/ci/check.sh fmt clippy test` がすべて `passed`．その中で `kd-lighting-app` のtrybuildの9件（`should fail to compile ... ok`）と対照1件，見出しの検査（F1〜F4の網羅とエラーコードの一致）が成功する
2. 意図的な欠陥（Typestateを弱める5種，テスト集合を壊す3種）がそれぞれ `cargo test -p kd-lighting-app` を失敗させる
3. 版の更新の確認: rustc 1.98.0で `.stderr` が一致するかを記録する（一致しなくても失敗とはせず，結果を記録する）
4. `thumbv7em-none-eabihf` 向けにライブラリがビルドできる

## 手順

`bash evidence/test/2026-12-08-e08-03-typestate/commands.sh` をリポジトリのルートで実行した．保存したログの絶対パスは `<repo>`，`<home>` に置き換えた．

注: `compare.py` は，commands.sh の実行後に，実行時検査の版の `unwrap` のメッセージを取り出す行の選び方を直して（ファイルの場所の行ではなくメッセージの行を取る）再実行し，`out/compare.md` を上書きした．入力（ソースコミット）は同じである．

## 結果

1. `check`: fmt・clippy・testがすべて `passed`（`logs/check.out`）．`logs/test.log` で `kd-lighting-app` は `compile_fail` 2件（trybuildの10ケースと見出しの検査），`procedure` 5件，`runtime_check` 5件が成功した
2. 意図的な欠陥（`out/mutants.md`）: 8種すべてで終了コード101．M1〜M5（段階の `Copy`，設定済み・未設定での `handle`，`configure` の借用化，`Running` のフィールド公開）はtrybuildの該当ケースが失敗した．M6（`.stderr` の1行の変更．版の更新を模したもの）はtrybuildだけが失敗し，見出しの検査は成功した．M7（宣言と異なるエラーコード），M8（F2を対象とするケースがない）は見出しの検査が失敗した．欠陥を戻した後の実行は成功した
3. rustc 1.98.0: 9件の `.stderr` がすべて一致した（`logs/compile-fail-1.98.0.log`）
4. no_std: ビルド成功．通常・ビルド依存は `kd-lighting-domain` だけ
5. 比較（`out/compare.md`）: 順序の扱いはTypestate 74行，実行時検査 92行（空行・コメント除く）．TS-2のスケッチはTypestate 68行，通常の関数 35行．通知を省くとTypestateはE0599，通常の関数はコンパイルできた

## 制限

- 実行は1つのホスト（macOS，arm64）だけである．GitHub上のCIはランナーが割り当てられず未実行である．
- 版の更新の確認は1.98.0の1つだけである．1.93.0は `rust-version = "1.97"` のためtrybuildが内部で起動するビルドが拒否され，比べられなかった（`CARGO_TARGET_DIR=<scratch>/t193 cargo +1.93.0 test -p kd-lighting-app --test compile_fail --locked --ignore-rust-version`，commands.sh の実行前に手動で実行．終了コード101．`logs/compile-fail-1.93.0-attempt.log`）．
- 意図的な欠陥は実装担当が選んだ8種であり，網羅的ではない．
- 行数は `compare.py` の単純な規則（空行と `//` で始まる行を除く）による．計数方法の正式な定義はE07-05が行う．
