# kd-generate — 生成器フレームワーク

状態: 初版（2026-12-07）．Issue E13-01（#107）の成果物．要求ID: `GEN-01`，`EVD-01`．

全ての生成器が共有する枠組み（入力の読み方，生成物専用ディレクトリと手書きファイルの分離，来歴ヘッダ，`check` による陳腐化の検出，作業ディレクトリに依存しない出力，ゴールデン出力によるテスト，実行の証跡レコード）を実装する．設計と規則は [`docs/architecture/generation.md`](../../docs/architecture/generation.md) を正とする．個別の成果物の生成器は `src/generators/` に追加する．`inventory` は枠組みの例であり，`GEN-01` の成果物ではない．

| 生成器 | Issue | 内容 | 設計 |
|---|---|---|---|
| `inventory` | E13-01 | 枠組みの例（ノード・辺の数とノード一覧） | generation.md §7.2 |
| `state-diagram` | E13-02 | 状態遷移図（Mermaid・DOT．詳細と要約）．不明なガード・動的遷移を `?` で表示．生成物は `generated/lighting/` | [`docs/architecture/state-diagram.md`](../../docs/architecture/state-diagram.md) |

```sh
cargo run -p kd-generate -- list
cargo run -p kd-generate -- generate --no-evidence --out-dir testdata/generate/inventory/expected \
  --generator inventory --input testdata/generate/inventory/input/graph.json
cargo run -p kd-generate -- check --out-dir testdata/generate/inventory/expected \
  --generator inventory --input testdata/generate/inventory/input/graph.json
cargo run -p kd-generate -- provenance testdata/generate/inventory/expected/inventory/summary.md
cargo test -p kd-generate
scripts/generate/determinism.sh
scripts/generate/check_lighting_diagrams.sh   # generated/lighting の陳腐化と遷移表との突合（E13-02）
```

終了コード: 0 = 生成した／全て最新，1 = `check` で陳腐化，2 = 引数・入力の誤り・手書きファイルの上書きの拒否，3 = 証跡に必要なGitがない，5 = 書き込みの失敗（generation.md §10）．

依存: IR core の `kd-graph` だけ（ADR-0007 §5 C-04）．外部crateは追加していない．
