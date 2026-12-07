# 照明例題の判断関数 decide（kd-lighting-domain）のゴールデン・プロパティ・Lint負例・意図的欠陥の検出

```text
record_format: katadrive-manual-evidence/v0
issue: E08-02
requirement_ids: CORE-03, CORE-04, LGT-003, LGT-004, LGT-005, RT-01
kind: test-run
actor_type: ai
actor_role: 実装担当（E08-02）
ai_model: Claude Opus 5.5（Claude Agent SDK のワークフロー・サブエージェント）
started_at: 2026-12-08T03:15:08+09:00
finished_at: 2026-12-08T03:16:34+09:00
source_commit: fd4b4b87ed77728552960b24ded022138fc5f847
base_commit: 55686d89b0076565c9297892994ada0739921f29   # origin/develop（実行時点）
head_commit: none
worktree_clean: true        # 実行時点で追跡対象の変更なし．未追跡は本ディレクトリ（commands.sh，mutants.py，wildcard_negative.py）だけ
config: rust-toolchain.toml, Cargo.toml, Cargo.lock, examples/cabin-lighting/domain/Cargo.toml
config_sha256: rust-toolchain.toml 91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74, Cargo.toml 0041f332877eaaf0ca630b6a602faa35c1ced9b575e8a4bc0fa97f8ec9c1cc75, Cargo.lock 19fb62bc7c7a974bcd54291a0be722d8746b149006d5e7787a588a65c6ec5dbe, examples/cabin-lighting/domain/Cargo.toml 799a3ddcba150de6560b9123c92d8055de0db0452def8a22a04231ae79d010e0
tools:
  - rustc 1.97.1 (8bab26f4f 2026-07-14)
  - cargo 1.97.1 (c980f4866 2026-06-30)
  - clippy 0.1.97 (8bab26f4f6 2026-07-14)
  - proptest 1.12.0，serde_json 1.0.157，trybuild 1.0.126（dev-dependency，Cargo.lock で固定）
  - Python 3.14.2
environment: macOS 26.5, arm64
inputs:
  - docs/requirements/lighting.md  sha256:17eefa51e3ca65a3c8d1f793f0bc750fd44185372dbe5b28c78cf657b7f46d4f
  - docs/requirements/lighting-transitions.csv  sha256:7666a5ca47de69f0df0975ab55cb0ffa98ca47900a41db608481111a1edb90b1
  - docs/adr/0008-state-model.md  sha256:1cbd96d43059960f817ff1d15cfed592ce7962c03db1566c5dad6127cc31f2e9
  - testdata/golden/s01〜s13（13ファイル）: SHA-256 は testdata/golden/README.md §7 の表と一致（下記「結果」2）
commands:
  - cmd: scripts/ci/check.sh fmt clippy test no-std
    exit_code: 0
    result: passed            # 4検査すべて passed
    log: logs/check.out, logs/fmt.log, logs/clippy.log, logs/test.log, logs/no-std.log
  - cmd: cargo test -p kd-lighting-domain --locked --test golden -- --nocapture
    exit_code: 0
    result: passed            # 13シナリオ，180ステップが全項目一致
    log: logs/golden.log
  - cmd: cargo test -p kd-lighting-domain --locked --test properties
    exit_code: 0
    result: passed            # 11件（プロパティ10件×2048ケース，全照度の換算1件）
    log: logs/properties.log
  - cmd: cargo build -p kd-lighting-domain --target thumbv7em-none-eabihf --locked
    exit_code: 0
    result: passed
    log: logs/no-std-build.log
  - cmd: cargo tree -p kd-lighting-domain --target thumbv7em-none-eabihf -e normal,build --prefix none --locked
    exit_code: 0
    result: passed            # 出力は kd-lighting-domain 自身の1行
    log: logs/cargo-tree-normal-build.out
  - cmd: grep -nE '<ADR-0004 DR-05 の語句>' examples/cabin-lighting/domain/src/*.rs
    exit_code: 0
    result: passed            # 一致は lib.rs の #![forbid(unsafe_code)] と decide.rs のdocコメント1行（語句 unsafe）だけ
    log: logs/dr05-grep.out
  - cmd: grep -n '_ =>' examples/cabin-lighting/domain/src/*.rs
    exit_code: 1
    expected_exit_code: 1
    result: passed            # 一致なし（grep は一致なしで1を返す）
    log: logs/wildcard-grep.out
  - cmd: python3 evidence/test/2026-12-08-e08-02-decide/wildcard_negative.py
    exit_code: 0
    result: passed            # 負例3件すべてclippyが失敗（期待したLint名），対照は成功
    log: out/wildcard-negative.md, logs/wildcard-negative.stderr
  - cmd: python3 evidence/test/2026-12-08-e08-02-decide/mutants.py
    exit_code: 0
    result: passed            # 8種の欠陥がすべてゴールデンまたはプロパティテストで検出された
    log: out/mutants.md, logs/mutants.stderr
  - cmd: python3 scripts/security/audit.py
    exit_code: 0
    result: passed            # 52依存，アドバイザリ該当なし
    log: logs/audit.out
  - cmd: python3 scripts/check_claims/check_claims.py
    exit_code: 0
    result: passed            # 違反0件
    log: logs/check-claims.out
  - cmd: python3 scripts/evaluation/validate_effort_record.py --check-protocol --summary evidence/test/2026-12-08-e08-02-decide/raw/effort-record.json
    exit_code: 0
    result: passed            # 記録の作成後に実行（commands.sh の外）
    log: logs/effort-record-validate.out
outputs:
  - out/wildcard-negative.md
  - out/mutants.md
  - raw/effort-record.json
  - SHA256SUMS を参照
result: passed
supersedes: none
```

## 目的と合否基準

Issue E08-02の受入条件のうち機械的に確かめられるもの（ゴールデン全シナリオの一致，ワイルドカード腕の禁止，I/O・時刻・大域状態を参照しないこと，同一入力で同一結果のプロパティテスト）を，CIと同じコマンドで実行して記録する．合否基準（実行前に決めた）:

1. `scripts/ci/check.sh fmt clippy test no-std` がすべて `passed`
2. ゴールデンの判断オラクル `testdata/golden/s*.jsonl` の全13シナリオ・全ステップで，判断種別・理由コード・指令・次状態が `expect` と一致する
3. ワイルドカード腕を挿入した負例がclippy（CIと同じ `-D warnings`）で失敗し，元のファイルでは成功する．`src/` に `_ =>` がない
4. プロパティテスト（同一入力で同一結果を含む）が成功する
5. 遷移規則の意図的な欠陥（8種）がそれぞれテストで検出される
6. ターゲット向けの通常・ビルド依存が自身だけである（追加したdev-dependencyがターゲットに入らない）

## 手順

`bash evidence/test/2026-12-08-e08-02-decide/commands.sh` をリポジトリのルートで実行した．保存したログの絶対パスは `<repo>`，`<home>` に置き換えた．続いて工数記録を書き，検査した．

同じスクリプトを，rebase前のコミット `468fe43`（1つ目のコミットのみ）・`2dac8a4` と，developへの1回目のrebase後の `f8234ae`（いずれもブランチには残っていない）でも実行し，いずれも全項目が合格した．developが作業中に2回進んだ（E10-01，E08-03のマージ）ため，最終のrebase後のコミット `fd4b4b8` での実行結果だけを本ディレクトリに保存した．

## 結果

1. `check`: fmt・clippy・test・no-stdがすべて `passed`（`logs/check.out`）．`logs/test.log` で `kd-lighting-domain` のテストは `golden` 1件，`properties` 11件，`purity` 4件，`decision` 3件，既存の `values` 7件，`types` 6件，`compile_fail` 1件（trybuildの15ケース）が成功した．no-std（E10-01の検査）はNS-1〜NS-5がすべて `passed`（`logs/no-std.log`）
2. ゴールデン: 13シナリオ（S01〜S13），180ステップがすべて一致した（`logs/golden.log`）．ステップ数は `cat testdata/golden/s*.jsonl | grep -c '"kind":"step"'` の180と一致する．入力ファイルのSHA-256は `testdata/golden/README.md` §7の表と同じ値である（本記録の作成時に `shasum -a 256 testdata/golden/s*.jsonl` で照合した）．S12は状態の注入を要するため，初期状態から `decide` だけで到達するイベント列（REQ_MANUAL 1／ACK_OK／REQ_OFF／ACK_OK を32767回）を再生し，到達した状態が `initial_state` と一致することを確かめてから実行した
3. ワイルドカード腕（`out/wildcard-negative.md`）: 3つの負例（3バリアントを覆う `_`，1バリアントを覆う `_` を要求モードとイベントの `match` に1つずつ）でclippyが終了コード101で失敗し，それぞれ期待したLint（`clippy::wildcard-enum-match-arm`，`clippy::match-wildcard-for-single-variants`）が出力された．元のファイルでは成功した．`src/` に `_ =>` の一致はない（`logs/wildcard-grep.out` は空）
4. プロパティ: 11件が成功した（`logs/properties.log`）．同一入力で同一結果（`core_04_same_input_same_decision`，`core_04_same_sequence_same_decisions`）を含む
5. 意図的な欠陥（`out/mutants.md`）: 8種すべてで `cargo test` が終了コード101で失敗した．8種すべてをゴールデンが，7種をプロパティテストも検出した（M2「CMD(t)の規則2の除去」はゴールデンだけが検出）．欠陥を戻した後の実行（`check`）は成功した
6. 依存: `cargo tree -e normal,build` の出力は自身の1行だけである（`logs/cargo-tree-normal-build.out`）．アドバイザリは52依存を検査し該当なし（`logs/audit.out`）．proptestの追加で `Cargo.lock` に16パッケージ（`rand`・`getrandom`・`libc` 等）が増えた．すべてdev-dependency経由である

## 所見（推測を含む）

- **Lintの範囲．** `clippy::wildcard_enum_match_arm` は，`src/value.rs`（E07-02）の `match NonZeroU8::new(raw) { Some(n) if … => …, _ => … }` の `_` を検出しなかった．ガード付きの腕があると `_` を具体的なバリアントの列で置き換えられないためと考える（推測．clippyのソースは読んでいない）．このため `tests/purity.rs` に語句検査を加え，当該行を `Some(_) | None` に書き換えた．
- **M2がプロパティテストで検出されなかったこと．** 規則2（確認済み出力が目標と等しければNO_CHANGE）は仕様上の最適化であり，除いても今回のプロパティ（保留中は発行しない，SETの輝度は目標と一致する等）に反しない．規則2をプロパティとして書く（「保留なし・確認済み＝目標ならNO_CHANGE」）ことはできるが，実装の写しになるため加えなかった（判断）．ゴールデンのS01#3等が検出する．
- **到達可能な状態だけの検査．** プロパティテストの状態は初期状態からのイベント列で生成した．状態の注入関数（ADR-0008 A-3）がないため，到達不能な状態（例: FAULTで保留中のSET）での振る舞いは検査していない．

## 変更したファイル（E06-05の記録項目）

`git diff --stat 55686d8 fd4b4b8`（developからの差分．14ファイル，1827行追加・19行削除）:

- `Cargo.lock`（proptestとその依存の追加）
- `examples/cabin-lighting/domain/Cargo.toml`（dev-dependency 2件，`[lints.clippy]`），`README.md`（§10）
- `examples/cabin-lighting/domain/src/`: `decide.rs`（新規），`decision.rs`（新規），`lib.rs`，`command.rs`（`Command::id`），`state.rs`（crate内の `with_*`），`value.rs`（`AutoBrightness::from_lux`，`_ =>` の書き換え）
- `examples/cabin-lighting/domain/tests/`: `golden.rs`，`properties.rs`，`purity.rs`，`decision.rs`（新規），`compile_fail/auto_brightness_literal_out_of_range.stderr`（rustcのhelp行の追加による再生成）

本ディレクトリ（`evidence/test/2026-12-08-e08-02-decide/`）は上の後に追加した．

## 制限

- 実行は1つのホスト（macOS，arm64）だけである．GitHub上のCIはランナーが割り当てられず未実行である．
- 意図的な欠陥とLintの負例は作成者（実装担当）が選んだものであり，網羅的ではない．別担当によるレビュー（IssueのVerification Plan）は未実施である．
- 禁止依存の検査（E09-03）は未実装であり，I/O・時刻・大域状態を参照しないことは，no_std・依存なし・`forbid(unsafe_code)` と `tests/purity.rs` の語句検査で確かめた．
