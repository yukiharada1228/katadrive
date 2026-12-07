# シナリオ実行器の自己テスト（C・Rustのダミー実装，誤り実装，全ゴールデン）

```text
record_format: katadrive-manual-evidence/v0
issue: E05-01
requirement_ids: EXP-01, VFY-01, LGT-006
kind: test-run
actor_type: ai
actor_role: 実装担当（E05-01）
ai_model: Claude Opus 5.5（Claude Code のサブエージェント）
started_at: 2026-12-07T12:54:50Z
finished_at: 2026-12-07T12:56:00Z
source_commit: 0c6b896910438667bcbe1b4cf4d6d8c9007d1e59
base_commit: none
head_commit: none
worktree_clean: true        # 手順1・2の時点．本ディレクトリはその後に追加した
config: rust-toolchain.toml, Cargo.toml, Cargo.lock
config_sha256: rust-toolchain.toml 91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74, Cargo.toml 3db83ea65fe39a9d753f20c7e8bc337021b1efb7d3a4b341485d9bb82fce9181, Cargo.lock c275252844a09ae632924eb19abf96f1d8efd31653076125d82ff089226db174
tools:
  - rustc 1.97.1 (8bab26f4f 2026-07-14)
  - cargo 1.97.1 (c980f4866 2026-06-30)
  - GNU Make 3.81
  - Apple clang version 21.0.0 (clang-2100.0.123.102)   # CC=gcc はmacOSではApple clangを指す
  - Python 3.14.2
environment: macOS 26.5, arm64
inputs:
  - testdata/golden/*.jsonl（16ファイル．各SHA-256は out/*-golden.json の inputs と testdata/golden/README.md §7 に一致）
  - tools/harness/tests/fixtures/toy/toy-m1-deadline.jsonl  sha256:e5c109b563d2fdfd68984a795b50d662d9cefdf5678f038bdfab4d26c1adf82c
  - tools/harness/tests/fixtures/toy/toy01-basic.jsonl  sha256:128e03788d63e115856f71887d6f1077bb4be379ac9d6855af9b26d84c6239d5
  - tools/harness/tests/fixtures/toy/toy02-id-wrap.jsonl  sha256:47f07f761290459aa72525aa08464d2fd98a206ec38338ca8bc3df3fbc4fc8c3
  - tools/harness/tests/fixtures/toy/toy03-wide.jsonl  sha256:60b5b7c0e850986df212568728638aabcc7d8dfff19a0bcbba40deabee87a462
commands:
  - cmd: cargo clean -p kd-harness && rm -rf target/c-harness && CC=gcc scripts/ci/check.sh all
    exit_code: 0
    result: passed            # fmt, clippy, test, c-harness, harness がすべて passed
    log: logs/check-all.out（検査ごとは logs/<検査名>.log）
  - cmd: sh evidence/test/2026-12-07-e05-01-harness-selftest/commands.sh 0c6b896910438667bcbe1b4cf4d6d8c9007d1e59
    exit_code: 0
    result: passed            # 下の4種の実行がすべて期待どおりの終了コード
    log: none（各実行のログは次の行）
  - cmd: kd-harness run --golden tools/harness/tests/fixtures/toy -- <C/Rustのダミー> --bug wrap
    exit_code: 1
    result: passed            # 期待どおり TOY-02 の差分を報告して非0終了（C・Rustとも）
    log: logs/c-bug-wrap.txt, logs/rust-bug-wrap.txt
  - cmd: kd-harness run --golden testdata/golden --max-diffs 3 -- <C/Rustのダミー>
    exit_code: 1
    result: passed            # 期待どおり16シナリオを報告（15 failed，1 passed）し非0終了（C・Rustとも）
    log: logs/c-golden.txt, logs/rust-golden.txt
  - cmd: CC=no-such-cc scripts/ci/check.sh harness   # 負例: Cコンパイラなし
    exit_code: 1
    result: passed            # 期待どおり not_run で非0終了
    log: logs/negative-no-cc.out
  - cmd: python3 tools/harness/check_selftest.py <改ざんした報告> testdata/golden   # 負例
    exit_code: 1
    result: passed            # 期待どおり改ざん（TOY-02の実測値を1に変更）を検出
    log: logs/negative-tampered-report.out
outputs:
  - out/{c,rust}-{correct,bug-wrap,bug-ack,bug-tick,bug-crash,golden}.json（手順1の harness 検査が書いたJSON報告．SHA256SUMS を参照）
result: passed
supersedes: none
```

## 目的と前提

Issue E05-01の受入条件を，ローカルで同じコマンドを実行して確かめる．合否基準（実行前に設定）:

1. 意図的に誤らせたダミー実装（`--bug wrap|ack|tick|crash`）に対して，C・Rustの両方で終了コード1となり，誤りごとに定めたシナリオ・ステップ・項目・期待値・実測値の差分（`crash` は `error`）が報告される．正しいダミーは終了コード0．
2. `testdata/golden/` の全16シナリオの結果が，1つのJSON報告に，シナリオごとの `status` と全ステップを伴って出力される．
3. C実装とRust実装を同じ `kd-harness run` コマンド（`--` の後ろのアダプタだけが異なる）で実行でき，CとRustの報告がシナリオごとに一致する．

GitHub Actions上のCIは，このアカウントのジョブにランナーが割り当てられないため（2026-12-07時点）実行していない（`not_run`）．

## 手順

1. ブランチ `issue/e05-01` のコミット `0c6b896`（作業ツリーはクリーン）で，`kd-harness` とCダミーのビルド成果物を消してから `CC=gcc scripts/ci/check.sh all` を実行した．検査 `harness` は `tools/harness/selftest.sh` を実行し，その中で `kd-harness run` を言語ごとに6回（正しい挙動，誤り4種，全ゴールデン）実行し，`check_selftest.py` で報告を照合する．
2. `commands.sh` で，テキスト報告の保存，Cコンパイラがない場合の負例，改ざんした報告に対する照合器の負例を実行した．

ログの中の作業領域の絶対パスは `<worktree>` に置き換えた（`evidence/README.md` §5）．

## 結果

- 手順1: 5検査すべて `passed`（`logs/check-all.out`）．`cargo test` で `kd-harness` の単体テスト10件と結合テスト11件が成功した（`logs/test.log`）．`selftest.sh` の12回の実行はすべて期待した終了コードで，`check_selftest.py` は問題0件（`logs/harness.log`）．
- 受入条件1: `wrap` は TOY-02 ステップ1 `state.next_command_id` 期待1・実測0，`ack` は TOY-01 ステップ3 `decision` 期待IGNORED・実測ACCEPTED，`tick` は TOY-M1 ステップ1 `generated` 期待 `[]`・実測 `[INPUT_TIMEOUT]`，`crash` は TOY-01〜03 が `error`（終了コード3）．C・Rustとも同じ（`out/*-bug-*.json`，`logs/*-bug-wrap.txt`）．
- 受入条件2: `out/c-golden.json`・`out/rust-golden.json` は16シナリオ（M01〜M03，S01〜S13）を含み，各シナリオの全ステップ（計215ステップ）と `status` を持つ．結果は15 `failed`，1 `passed`（S12）．ダミーは照明の実装ではないため，不一致は期待どおりである．
- 受入条件3: `logs/c-golden.txt` と `logs/rust-golden.txt` は同じ形式のコマンドの出力であり，`check_selftest.py` はCとRustの報告がシナリオごとに一致する（アダプタ名と標準エラー出力を除く）ことを確かめた．
- 負例: Cコンパイラがない場合は `not_run`・終了コード1．改ざんした報告は照合器が2件の問題として検出し終了コード1．

## 解釈（推測を含む場合はその旨）

- 実行器は，期待値と実測値の不一致を項目単位で検出し，未実行・異常終了を成功として扱わないことを，2言語のダミーで確かめた．
- 推測: ダミーとフィクスチャは実行器と同じ作成者が書いたため，実行器の比較の誤りとダミー側の同じ誤りが打ち消し合う可能性は残る．照明のオラクル（別Issueで作成）に対する実行で多数の不一致が出ることと，SHA-256がオラクルの記録（`testdata/golden/README.md` §7）と一致することは，その可能性を下げるが排除しない．

## 未確認事項・既知の制限

- GitHub Actions上での `ci-harness.yml` の実行（ランナー未割当．`not_run`）．
- Ubuntu 24.04の `gcc` でのCダミーのビルド（macOSの `gcc` はApple clang）．
- 実装担当と別の担当によるレビューは未実施．
- 照明の実装（ベースラインA・B・D，KataDrive，C ABI）のアダプタは本Issueの範囲外であり，それらに対する実行は行っていない．
