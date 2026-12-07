# 照明例題のドメイン型（kd-lighting-domain）の検査・compile-fail・意図的欠陥の検出

```text
record_format: katadrive-manual-evidence/v0
issue: E07-02
requirement_ids: CORE-02, LGT-001, LGT-002 (hypothesis H2)
kind: test-run
actor_type: ai
actor_role: 実装担当（E07-02）
ai_model: Claude Opus 5.5（Claude Agent SDK のワークフロー・サブエージェント）
started_at: 2026-12-08T02:50:31+09:00
finished_at: 2026-12-08T02:51:20+09:00
source_commit: bcec809fdcfd1637b6030587d73be5dc9514498d
base_commit: none
head_commit: none
worktree_clean: true        # 実行時点で追跡対象の変更なし．未追跡は本ディレクトリ（commands.sh，mutants.py）だけ
config: rust-toolchain.toml, Cargo.toml, Cargo.lock, examples/cabin-lighting/domain/Cargo.toml
config_sha256: rust-toolchain.toml 91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74, Cargo.toml 3db83ea65fe39a9d753f20c7e8bc337021b1efb7d3a4b341485d9bb82fce9181, Cargo.lock 555f0baf0353447688484f10f4ea147233e51cce96d4c095fdd0406baba2cc3d, examples/cabin-lighting/domain/Cargo.toml 4227fb7afdfa88c99a5bd7eb8590e0d66ec75221f286a56df774030c0e0fa403
tools:
  - rustc 1.97.1 (8bab26f4f 2026-07-14)
  - cargo 1.97.1 (c980f4866 2026-06-30)
  - trybuild 1.0.126（dev-dependency，Cargo.lock で固定）
  - Python 3.14.2
environment: macOS 26.5, arm64
inputs:
  - docs/requirements/lighting.md  sha256:17eefa51e3ca65a3c8d1f793f0bc750fd44185372dbe5b28c78cf657b7f46d4f
  - docs/adr/0008-state-model.md  sha256:1cbd96d43059960f817ff1d15cfed592ce7962c03db1566c5dad6127cc31f2e9
commands:
  - cmd: scripts/ci/check.sh fmt clippy test
    exit_code: 0
    result: passed            # fmt, clippy (-D warnings), test (cargo test --workspace --locked) が passed
    log: logs/check.out, logs/fmt.log, logs/clippy.log, logs/test.log
  - cmd: cargo build -p kd-lighting-domain --target thumbv7em-none-eabihf --locked
    exit_code: 0
    result: passed
    log: logs/no-std-build.log
  - cmd: cargo tree -p kd-lighting-domain --target thumbv7em-none-eabihf -e normal,build --prefix none --locked
    exit_code: 0
    result: passed            # 出力は kd-lighting-domain 自身の1行
    log: logs/cargo-tree-normal-build.out
  - cmd: cargo tree -p kd-lighting-domain --target thumbv7em-none-eabihf -e features,normal,build --prefix none --locked
    exit_code: 0
    result: passed            # 出力は自身の1行．std・alloc の feature なし
    log: logs/cargo-tree-features-normal-build.out
  - cmd: cargo tree -p kd-lighting-domain --target thumbv7em-none-eabihf -e features --prefix none --locked
    exit_code: 0
    result: passed            # 参考（ADR-0005 HS-4 の記載どおりのコマンド）．dev-dependency の trybuild 経由で feature "std"・"alloc" が現れる（下記「所見」）
    log: logs/cargo-tree-features-hs4.out
  - cmd: grep -nE '<ADR-0004 DR-05 の語句>' examples/cabin-lighting/domain/src/*.rs
    exit_code: 0
    result: passed            # 一致は lib.rs の #![forbid(unsafe_code)] の1行だけ（語句 unsafe を含む属性）
    log: logs/dr05-grep.out
  - cmd: python3 evidence/test/2026-12-08-e07-02-domain-types/mutants.py
    exit_code: 0
    result: passed            # 8種の欠陥がすべて cargo test で検出された
    log: out/mutants.md, logs/mutants.stderr
  - cmd: python3 scripts/security/audit.py
    exit_code: 0
    result: passed            # 35依存，アドバイザリ該当なし
    log: logs/audit.out
  - cmd: python3 scripts/check_claims/check_claims.py
    exit_code: 0
    result: passed            # 違反0件
    log: logs/check-claims.out
  - cmd: python3 scripts/evaluation/validate_effort_record.py --check-protocol --summary evidence/test/2026-12-08-e07-02-domain-types/raw/effort-record.json
    exit_code: 0
    result: passed            # 記録の作成後に実行（commands.sh の外）
    log: logs/effort-record-validate.out
outputs:
  - out/mutants.md
  - raw/effort-record.json
  - SHA256SUMS を参照
result: passed
supersedes: none
```

## 目的と合否基準

Issue E07-02の受入条件のうち機械的に確かめられるもの（全u8の輝度構築，compile-fail，no_std）を，CIと同じコマンドで実行して記録する．合否基準（実行前に決めた）:

1. `scripts/ci/check.sh fmt clippy test` がすべて `passed`．`test` の中で，`tests/values.rs` の全u8検査と，trybuildの14件（`should fail to compile ... ok`）と対照1件（`should pass ... ok`）が成功する
2. `thumbv7em-none-eabihf`（stdのないターゲット）向けにライブラリがビルドできる．通常・ビルド依存がない
3. 意図的な欠陥（8種）がそれぞれ `cargo test -p kd-lighting-domain` を失敗させる

## 手順

`bash evidence/test/2026-12-08-e07-02-domain-types/commands.sh` をリポジトリのルートで実行した．保存したログの絶対パスは `<repo>`，`<home>` に置き換えた．続いて工数記録を書き，検査した．

## 結果

1. `check`: fmt・clippy・testがすべて `passed`（`logs/check.out`）．`logs/test.log` で `kd-lighting-domain` のテストは `values` 7件，`types` 6件，`compile_fail` 1件（trybuildの15ケース: compile-fail 14件と対照1件がすべて `ok`）が成功した
2. no_std: `thumbv7em-none-eabihf` 向けのビルドが成功した（`logs/no-std-build.log`）．`cargo tree -e normal,build` と `-e features,normal,build` の出力はどちらも自身の1行だけだった
3. 意図的な欠陥（`out/mutants.md`）: 8種すべてで `cargo test` が終了コード101で失敗した．内訳は，値の範囲の欠陥4種（101の受理，256での切り詰め，自動輝度81の受理，指令IDの65536での切り詰め）が全値・境界値テストで，フィールドの公開2種がtrybuild（期待したコンパイルエラーが出ない）で，型の差し替え2種（AUTO・SETの輝度をベースラインBと同じ `Brightness` にする）がテストのコンパイルエラーとtrybuild（`--test compile_fail` だけの実行でも失敗）で検出された．欠陥を戻した後の実行は成功した
4. 依存のアドバイザリ: 35依存を検査し，該当なし（`logs/audit.out`）．trybuildの追加で `Cargo.lock` のパッケージは8から35に増えた（すべてdev-dependency経由）

## 所見（推測を含む）

- **ADR-0005 HS-4のコマンドとdev-dependency．** HS-4の記載どおりの `cargo tree -p <crate> --target thumbv7em-none-eabihf -e features` は，dev-dependency（trybuild→serde・memchr等）の辺もたどり，`feature "std"`・`feature "alloc"` を出力した（`logs/cargo-tree-features-hs4.out`）．`-e features,normal,build` にすると自身の1行だけになった．HS-4の検査を実装するE09-03で，dev-dependencyを除く辺の指定が必要と考える（推測．E09-03の範囲であり，本Issueでは検査を実装していない）．
- 型の差し替え2種がテストのコンパイルエラーでも検出されたのは，`tests/types.rs` と対照の `pass/valid_construction.rs` が `AutoBrightness`・`OnBrightness` を使っているためである．trybuildの該当ケース（`mode_auto_with_unchecked_brightness`，`command_set_with_zero_brightness`）も単独で失敗することを `--test compile_fail` で確かめた．

## 変更したファイル（E06-05の記録項目）

`git diff --stat 0ade787 bcec809`（分岐元のdevelopからの差分）による（42ファイル，1468行追加・6行削除）:

- `Cargo.lock`（trybuildとその依存の追加）
- `docs/domain/lighting-ubiquitous-language.md`（UL-009，UL-039，UL-122，UL-177の「Rust（提案）」列）
- `examples/cabin-lighting/domain/Cargo.toml`，`README.md`
- `examples/cabin-lighting/domain/src/`: `lib.rs`，`value.rs`，`mode.rs`，`event.rs`，`command.rs`，`state.rs`
- `examples/cabin-lighting/domain/tests/`: `values.rs`，`types.rs`，`compile_fail.rs`，`compile_fail/*.rs`（14件），`compile_fail/*.stderr`（14件），`compile_fail/pass/valid_construction.rs`

本ディレクトリ（`evidence/test/2026-12-08-e07-02-domain-types/`）は上の後に追加した．

## 制限

- 実行は1つのホスト（macOS，arm64）だけである．GitHub上のCIはランナーが割り当てられず未実行である．`.stderr` が他のホストで一致するかは未確認．
- 意図的な欠陥は作成者（実装担当）が選んだ8種であり，網羅的ではない．別担当による公開APIからの不正値の探索は未実施である．
