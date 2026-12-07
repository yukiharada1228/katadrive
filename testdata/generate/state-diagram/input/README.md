# state-diagram 生成器の入力 fixture

状態: 初版（2026-12-07）．Issue E13-02（#108）．要求ID: `GEN-01`．

`graph.json` は `state-diagram` 生成器のゴールデンテスト（[`docs/architecture/generation.md`](../../../../docs/architecture/generation.md) §7.1）と，不明なガード・動的遷移の表示（受入条件3）を確かめるための手書きのgraph-v0文書である．コードから抽出したものではない．各ノードの `location` はこのファイルを指す（下の行IDがアンカー）．期待する出力は `../expected/` にある．

| 行ID | 状態機械 | 遷移 | 意図 |
|---|---|---|---|
| D-01 | door | LOCKED --UNLOCK [CODE_OK]--> UNLOCKED | 全て宣言済み（`?` が付かないこと） |
| D-02 | door | UNLOCKED --LOCK [ALWAYS]--> LOCKED | 全て宣言済み |
| D-03 | door | LOCKED --UNLOCK--> LOCKED | `guard` 属性がない（不明なガード） |
| D-04 | door | LOCKED --TAMPER [ALWAYS]--> ALARM（宣言） | `target_state` 辺が `unknown`（`generated_code`）．動的遷移 |
| D-05 | door | ALARM --LOCK [ALWAYS]--> LOCKED（宣言） | `target_state` 辺がない．動的遷移 |
| D-06 | door | UNLOCKED --TIMER--> LOCKED | 遷移ノードが `unknown`（`macro_expansion`，`analysis_gaps` に記載），`guard` 属性なし，`triggered_by` 辺なし |
| H-01，H-02 | horn | OFF ⇄ ON（SOUND [ALWAYS]） | 2つ目の状態機械（状態機械ごとに別のファイルになること） |

作り方: 使い捨てのスクリプトでJSONを組み立て，`cargo run -p kd-graph -- normalize` で正規形にし，`cargo run -p kd-graph -- check` で検査した（OK，ノード19，辺22，解析範囲1）．変更したら同じ2つのコマンドで正規化・検査し，期待値を再生成して差分をレビューする．

```sh
cargo run -p kd-generate -- generate --no-evidence \
  --out-dir testdata/generate/state-diagram/expected \
  --generator state-diagram --input testdata/generate/state-diagram/input/graph.json
```
