# E11-02 抽出方式スパイク（使い捨て）

Issue E11-02（#90）のスパイクのコードである．プロダクトコードではなく，ワークスペースにも入れない（各ディレクトリの `Cargo.toml` は独立の `[workspace]` を持つ）．本番の抽出器はE11-04・E11-07が `tools/graph/` に作る．結果と判断は次を参照．

- 調査: [`docs/research/graph-extraction-spike.md`](../../docs/research/graph-extraction-spike.md)
- 判断: [`docs/adr/0011-graph-extraction.md`](../../docs/adr/0011-graph-extraction.md)
- 証跡: [`evidence/experiments/graph-extraction/2026-12-07-e11-02-extraction-spike/`](../../evidence/experiments/graph-extraction/2026-12-07-e11-02-extraction-spike/record.md)

## 構成

| パス | 内容 |
|---|---|
| `fixture/` | 照明例題（仕様書§5）を模したスタンドインのcrate．マクロ，cfg/features，trait dispatch，FFI，`build.rs` の生成コード，テストを含む．ベースラインB（E05-03）ではない |
| `fixture/katadrive-meta.toml` | 手書きメタデータの例（使い捨ての書式．正式な書式はE11-06・E23-01） |
| `fixture/katadrive-meta.negative.toml` | 負例（存在しない参照と重複ID） |
| `probes/syn-probe/` | `syn` による構文だけの抽出 |
| `probes/scip-probe/` | `rust-analyzer scip` の出力（`index.scip`）をJSONにする |
| `scripts/spike_tools.py` | 各方式の出力の正規化・要約，手書きメタデータの突き合わせ |
| `scripts/run-spike.sh` | 全方式を2つの場所×2回実行し，出力のハッシュを比べる |

## 再現手順

リポジトリのルートで実行する．

```sh
rustup component add rust-analyzer --toolchain 1.97.1   # 初回のみ
spikes/e11-02-graph-extraction/scripts/run-spike.sh <出力ディレクトリ>
```

前提: rustupと `rust-toolchain.toml` の版，Python 3.11以上，`shasum`．crates.ioからprobeの依存を取得するため初回はネットワークが要る（版は `probes/Cargo.lock` で固定）．

出力ディレクトリの `out/determinism.tsv` が決定性の比較，`out/*.json` が各方式の正規化出力，`logs/` が各実行のログである．ログ中の絶対パスは `<tmp>`・`<repo>`・`<home>` に置き換える．

## 削除の条件

E11-07の抽出器がベースラインBで同等の結果を出し，ADR-0011の仮定の確認（ベースラインBでの再実行）が済んだら，このディレクトリは削除してよい．
