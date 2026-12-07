# 抽出器v0(b)（cargo metadata＋syn）の受入条件の検査

```text
record_format: katadrive-manual-evidence/v0
issue: E11-07
requirement_ids: GRF-01, GRF-02
kind: test-run
actor_type: ai
actor_role: 実装担当（E11-07）
ai_model: Claude Opus 5.5（Claude Agent SDK のワークフロー・サブエージェント）
started_at: 2026-12-07T18:06:38Z
finished_at: 2026-12-07T18:07:10Z
source_commit: b141124d755af5223c4e082d93d296eda0a2802b
base_commit: none
head_commit: none
worktree_clean: true        # 実行時点で追跡対象の変更なし．未追跡は本ディレクトリだけ．手順7・8は追跡対象のファイルを一時的に変えて元に戻した（git diff で確認）
config: rust-toolchain.toml, Cargo.lock, tools/graph/Cargo.toml
config_sha256: rust-toolchain.toml 91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74, Cargo.lock 37c80caf2ae855510b5038d63548593f4308272d47e8a1af87668504bfcacc46, tools/graph/Cargo.toml 8969bd5126bc4543c2a13761e8de4c3e29fbde2174b47184cb387ca075170a4f
tools:
  - rustc 1.97.1 (8bab26f4f 2026-07-14)
  - cargo 1.97.1 (c980f4866 2026-06-30)
  - syn 3.0.10, proc-macro2 1.0.107, quote 1.0.47 (Cargo.lock)
  - kd-graph extract 0.1.0-syn.3.0.10
  - Python 3.14.2
  - cargo-audit-audit 0.22.2   # `cargo audit --version` の出力どおり
environment: macOS 26.5, arm64
inputs:
  - testdata/graph/lighting-sample.json  sha256:f3c2732c2e1735493b1cd5619151ea993f3f4e0591872d46e1b2400025b74fa5
  - testdata/extract/code/lighting-domain/src/lib.rs  sha256:d73b29f8d5e1ffb4d439e80eb1b389011b53b07b88190b879f6502feb6866e81
  - testdata/extract/code/feature-switch/src/lib.rs  sha256:23a75dcce45211662fe4f22730be0982ce7329731662a80c0628b4acb2a010d0
  - testdata/extract/code/limits/src/lib.rs  sha256:90eef29c6a169220089cbd4c943712189c00aebf05ca57eefbab769a5937bcb3
  - benchmarks/rust/Cargo.toml  sha256:19eefc1db5deebba56a0c5f603de20a563bd669244c8ecb752fb39baab27a547
commands:
  - cmd: bash evidence/test/2026-12-08-e11-07-extractor/commands.sh
    exit_code: 0
    result: passed            # 各手順の終了コードは logs/summary.txt．負例2件は期待どおり非0
    log: logs/
outputs:
  - out/lighting-run1.graph.json, out/lighting-run2.graph.json（手順5）
  - out/fs-default.graph.json, out/fs-extra.graph.json, out/fs-nodefault.graph.json（手順6）
  - out/baseline-b.graph.json（手順9）
  - SHA256SUMS を参照
result: passed
supersedes: none
```

## 目的と合否基準（実行前に決めた）

Issue E11-07の受入条件4項目を，コマンドを実行して判定する．

1. 照明例題のドメイン型・バリアント・関数が手書きサンプル（E11-01）のノードと一致する: テスト `lighting_code_nodes_match_hand_written_sample` が成功し，過不足0件．負例（代役のバリアント名を1つ変える）でテストが失敗する．
2. 同一コミット・同一構成で2回抽出した結果がバイト一致する: CLIの2回の出力が `cmp` で一致．テスト `same_commit_and_configuration_give_identical_bytes`（4つのfixture，2回の実行，別の絶対パスへのコピー）が成功．
3. featureを切り替えたfixtureで構成IDと抽出結果が変わる: 3つのfeature設定で構成IDが互いに異なり，ノードの集合が異なる．
4. 解析できなかった要素が黙って捨てられない: テスト `unanalysable_elements_are_reported` が `limits/` の全要素（L1〜L17，`#[path]`）の報告を確かめて成功．期待出力から解析範囲を1件消すと比較が失敗する．

## 結果

| 手順 | コマンド（`commands.sh` の番号） | 終了コード | 判定 | 証拠 |
|---|---|---|---|---|
| 1 | `scripts/ci/check.sh fmt clippy test` | 0 | passed（fmt・clippy・test） | `logs/check.out` |
| 2 | `cargo test --locked -p kd-graph --test extract -- --nocapture` | 0 | passed（10件）．「sample: 37 DomainType/Variant/Function nodes; extracted: 37; missing: 0; extra: 0」 | `logs/extract-tests.out` |
| 3 | `testdata/extract/code/regenerate.sh --check` | 0 | passed（5件 same） | `logs/regenerate-check.out` |
| 4 | `python3 scripts/graph/check_graph.py --digest <期待出力5件>` | 0 | passed（参照実装でも全件OK） | `logs/reference-check.out` |
| 5 | CLIで照明例題の代役を2回抽出し `cmp` | 0 | passed（SHA-256 `0b073767…9055d` で一致） | `out/lighting-run{1,2}.graph.json`，`logs/cmp-runs.out` |
| 6 | feature設定3通りの抽出と比較 | 0 | passed．構成ID `config:fixture/7ff729cfae37`（既定），`config:fixture/7d075b19f5db`（`extra`），`config:fixture/348669782734`（既定なし）．ノード数10・15・9（Configを除く）．`extra` だけにある要素6件，既定だけにある `fallback`，既定なしにない `base_mod::base_only` | `logs/fs-compare.out` |
| 7（負例） | 代役の `FaultReason::ActuatorNoResponse` を `ActuatorTimeout` に変えて比較テストを実行 | 101 | 期待どおり失敗（「missing from extraction: variant:…::ActuatorNoResponse」「not in sample: …::ActuatorTimeout」）．実行後に元に戻した | `logs/negative-sample.out` |
| 8（負例） | `limits.graph.json` から `macro_expansion` の解析範囲を消して `regenerate.sh --check` | 1 | 期待どおり失敗（`DIFFERENT: limits.graph.json`）．実行後に元に戻した | `logs/negative-gap-dropped.out` |
| 9 | ベースラインB（`benchmarks/rust`）とワークスペース全体の抽出 | 0 | 受入条件ではない確認．ベースラインB: DomainType 25，Variant 62，Field 44，Function 66，BuildTarget 7，辺316．解析範囲は `not_analyzed` 7件と `path_unresolved` 3件（`Self::Error`）．`extractor_error`・`macro_expansion`・`generated_code` は0件．ワークスペースの出力（862KB）はコミットせず，終了コードだけを記録した | `out/baseline-b.graph.json`，`logs/baseline-b.out`，`logs/workspace.out` |
| 10 | `python3 scripts/security/audit.py` | 0 | passed（advisory-db `3fb8d8a3…`，1627件，依存12件，検出なし） | `logs/audit.out` |

## 判定

| 受入条件 | 判定 | 根拠 |
|---|---|---|
| 1 | 満たす（代役で判定．下の未確認を参照） | 手順2・7 |
| 2 | 満たす | 手順2（別の絶対パスを含む）・3・5 |
| 3 | 満たす | 手順2・6 |
| 4 | 満たす | 手順2・8 |

## 未確認・制約

- 事実: 照明例題の実際のドメインcrate（`examples/cabin-lighting/domain`）は骨格で型・関数がない（手順9のワークスペースの抽出でも0件．テスト `real_lighting_domain_crate_is_still_a_skeleton`）．受入条件1は，手書きサンプルと同じADR-0008から書いた代役 `testdata/extract/code/lighting-domain/` で判定した．実際のcrateでの一致はE07-02の後に確かめる必要がある（未確認）．
- 未確認: Linux（x86_64）での実行．GitHub Actionsはランナーが割り当てられず未実行（2026-12-07時点）．
- 手順7・8は追跡対象のファイルを一時的に書き換えた．実行後に `git diff --exit-code` で元に戻ったことを確かめた（`logs/summary.txt` の `restored`・`restored-expected`）．
- ログ中の絶対パスは `<repo>`，`<home>` に置き換えた．
