# ベースラインA（C実装）のローカル検証と初期実装工数

```text
record_format: katadrive-manual-evidence/v0
issue: E05-02
requirement_ids: EXP-01, LGT-001, LGT-002, LGT-003, LGT-004, LGT-005
kind: test-run
actor_type: ai
actor_role: 実装担当 AI-E0502（仮名）
ai_model: claude-opus-5-5（Claude Agent SDK のサブエージェントとして実行）
started_at: 2026-12-07T22:01:19+09:00
finished_at: 2026-12-07T22:23:46+09:00
source_commit: dd0754ff80d4d1ec4da344ae3e72527eb89721a8
base_commit: af6af746ebe77e206fd515c2f9f19b25207682c3
head_commit: dd0754ff80d4d1ec4da344ae3e72527eb89721a8
worktree_clean: true
config: benchmarks/c/Makefile
config_sha256: 見出し「入力」の表を参照
tools:
  - Apple clang version 21.0.0 (clang-2100.0.123.102)   # cc と clang
  - gcc-16 (Homebrew GCC 16.2.0) 16.2.0
  - Cppcheck 2.22.0 (Homebrew)
  - clang-tidy: LLVM version 23.1.6 (PyPI clang-tidy 23.1.6, uvx)
  - clang-format version 21.1.8 (PyPI clang-format 21.1.8, uvx)
  - Python 3.14.2
  - GNU Make 3.81
  - rustc 1.97.1 (8bab26f4f 2026-07-14)
  - cargo 1.97.1 (c980f4866 2026-06-30)
environment: macOS 26.5, arm64
inputs:
  - docs/requirements/lighting.md  sha256:17eefa51e3ca65a3c8d1f793f0bc750fd44185372dbe5b28c78cf657b7f46d4f
  - docs/requirements/lighting-transitions.csv  sha256:7666a5ca47de69f0df0975ab55cb0ffa98ca47900a41db608481111a1edb90b1
  - testdata/golden/*.jsonl（16ファイル）  SHA-256はtestdata/golden/README.md §7と一致（out/golden.json の inputs に実行器が記録）
commands:
  - cmd: make -C benchmarks/c clean ci GCC_ANALYZER=gcc-16 CLANG_TIDY="uvx --from clang-tidy@23.1.6 clang-tidy" CLANG_FORMAT="uvx clang-format@21.1.8"
    exit_code: 0
    result: passed
    log: logs/make-ci.log
  - cmd: make -C benchmarks/c OUT=../../target/baseline-c-gcc CC=gcc-16 clean test compile-fail no-heap-no-globals
    exit_code: 0
    result: passed
    log: logs/gcc16-build-test.log
  - cmd: env KD_PROP_SEED=12345 target/baseline-c/test_lighting
    exit_code: 0
    result: passed
    log: logs/property-seed-12345.log
  - cmd: python3 scripts/security/check_action_pins.py
    exit_code: 0
    result: passed
    log: logs/action-pins.log
  - cmd: python3 scripts/check_claims/check_claims.py
    exit_code: 0
    result: passed
    log: logs/claims.log
  - cmd: python3 scripts/evaluation/validate_effort_record.py --summary evidence/test/2026-12-07-e05-02-baseline-c/raw/effort-record.json
    exit_code: 0
    result: passed
    log: logs/effort-record-validate.log
  - cmd: GitHub Actions ci-baseline-c（.github/workflows/ci-baseline-c.yml）
    exit_code: none
    result: not_run
    log: none
outputs:
  - out/golden.json  sha256:SHA256SUMS を参照
  - raw/effort-record.json  sha256:SHA256SUMS を参照
result: not_run
supersedes: none
```

全体の `result` は，GitHub Actions上の検査が未実行（ランナー未割当）のため，`evidence/README.md` §4.2の規則により `not_run` とした．ローカルで実行したコマンドは全て `passed` である．

## 目的と前提

Issue E05-02の受入条件のうち，機械的に確かめられるもの（ゴールデン全シナリオの一致，警告ゼロと静的解析の指摘ゼロ，動的メモリとグローバル可変状態を使わないこと，テスト階層）を，コミット `dd0754ff80d4d1ec4da344ae3e72527eb89721a8` でローカルに実行して記録する．あわせて初期実装の工数をE06-05の形式で記録する（`raw/effort-record.json`）．

合否基準（実行前に設定）:

- `make -C benchmarks/c ci` が終了コード0で終わる．この中で，`kd-harness` の報告が16シナリオ全て `passed`（`not_run`・`not_compared` なし），テスト19件が全て成功，compile-failの4件が全て拒否され対照が通る，オブジェクト検査で指摘なし・負例で指摘あり，4種の静的解析で指摘なし・負例でNULL参照の指摘あり，ミューテーション10件が全て検出される．
- GCC 16をCCにしても同じフラグで警告なくビルドでき，テストが通る．

## 手順

`commands.sh` を作業ツリーのルートで実行した（`bash evidence/test/2026-12-07-e05-02-baseline-c/commands.sh`）．ログはリポジトリのパス・ホームディレクトリ・SDKのパスを `<repo>`・`<home>`・`<sdk>` に置き換えて保存した．`logs/exit-codes.txt` に各コマンドの終了コードがある．実行時の作業ツリーは，ソースに未コミットの変更がなく，未追跡のファイルは本ディレクトリ（`commands.sh` とログ）だけであった（`logs/tool-versions.log` 末尾の `git status --porcelain | wc -l` が1）．

## 結果

| 項目 | 結果 | 根拠 |
|---|---|---|
| ゴールデン全シナリオ | 16シナリオ・215ステップ全て一致（`overall: passed`，`not_run` 0，比較しなかった項目なし．能力 `decision deadline state inject wide`） | `out/golden.json`，`logs/make-ci.log` |
| 警告 | Apple clang 21・GCC 16で§4.1の指定フラグ（`-Werror`）のビルドが成功 | `logs/make-ci.log`，`logs/gcc16-build-test.log` |
| 静的解析 | Clang Static Analyzer，GCC `-fanalyzer`，cppcheck，clang-tidy の4種で指摘なし．負例ではそれぞれNULL参照を報告して失敗 | `logs/make-ci.log`（`analyze`，`analyze-negative`） |
| 動的メモリ・グローバル可変状態 | `kd_lighting.o`・`kd_deadline.o`・`kdh_adapter.o` に malloc族の参照・書込み可能なデータ記号なし．負例で6件の指摘 | `logs/make-ci.log`（`no-heap-no-globals`），GCC版は `logs/gcc16-build-test.log` |
| テスト | 19件（unit 7，境界値 9，property 3）成功．compile-fail 4件拒否・対照は成功．seed 12345でも成功 | `logs/make-ci.log`，`logs/property-seed-12345.log` |
| ミューテーション | 10件全て検出 | `logs/make-ci.log`（`mutation-smoke`） |
| 整形 | clang-formatの差分なし | `logs/make-ci.log`（`format-check`） |

最初の `make ci` の実行（コミット `170c009`）は clang-tidy の `readability-trailing-comma` 1件で失敗した（`logs/make-ci-first-run-170c009.log`）．ミューテーション検査の後に追加したテストの登録行に末尾のカンマがなかった．コミット `dd0754f` で直し，上の表はその後の実行である．

## 解釈（推測を含む）

- 推測: 受入条件のうち「ゴールデン全シナリオで期待値と一致」「警告ゼロ・静的解析の指摘が解決または理由つきで抑制」「動的メモリ・グローバル可変状態を使っていない」「要求ごとの単体テストと境界値テスト（propertyを含む）」は，上の実行で満たしたと判断する．抑制の理由は `benchmarks/c/README.md` §4.2にある．
- 静的解析の指摘がないことは欠陥がないことを意味しない．

## 未確認事項・既知の制限

- GitHub Actions上の `ci-baseline-c` は未実行（2026-12-07時点でランナーが割り当てられない）．Ubuntu 24.04のGCC 13，clang 18，cppcheck 2.13（Ubuntuの版），ELFでの `check_objects.py` の判定は確かめていない．
- 実装担当と別の担当によるレビューは未実施．
- 工数記録（`raw/effort-record.json`）の区間は，作業中に `date` で取った時刻の区切りから後で区分を付けた（`recorded: reconstructed`）．最初の時刻（22:01:19）より前の資料の読解（Issue本文，仕様，ハーネスの文書など）は記録に含まれていない．トークン数とツール呼出し数は取得できなかった．
- 置き換えた項目の種類: リポジトリのルートの絶対パス，ホームディレクトリ，macOSのSDKのパス（`logs/` の全ファイル）．
