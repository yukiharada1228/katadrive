# generated/ — 生成物

状態: 初版（2026-12-07）．Issue E13-02（#108）．要求ID: `GEN-01`．

このディレクトリの下の `generated/<例題>/` は `kd-generate`（[`docs/architecture/generation.md`](../docs/architecture/generation.md)）だけが書く生成物専用のディレクトリである．中のファイルを手で編集しない．手で編集したファイルや手書きのファイルを置くと，生成は拒否され，CIの陳腐化検査が失敗する（generation.md §3）．この README は出力先（`generated/lighting`）の外にあるため手書きでよい．

| 出力先 | 生成器 | 入力 | 内容 | 設計 |
|---|---|---|---|---|
| `generated/lighting/state-diagram/` | `state-diagram` | `testdata/graph/lighting-sample.json`（E11-01の手書きサンプルグラフ） | 照明例題の状態遷移図（Mermaid・DOT．詳細と要約） | [`docs/architecture/state-diagram.md`](../docs/architecture/state-diagram.md) |

再生成（遷移・グラフ・生成器を変えたら実行し，差分をレビューしてコミットする）:

```sh
cargo run -p kd-generate -- generate --no-evidence --out-dir generated/lighting \
  --generator state-diagram --input testdata/graph/lighting-sample.json
```

陳腐化と遷移表との突合（CIの `.github/workflows/generated-lighting.yml` と同じコマンド）:

```sh
scripts/generate/check_lighting_diagrams.sh
```

注意: 入力は抽出したグラフではなく手書きのサンプルグラフである．抽出器（E11-04）ができたら，入力を抽出したグラフに替える（state-diagram.md §9）．
