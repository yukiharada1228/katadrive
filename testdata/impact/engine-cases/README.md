# 影響分析エンジンの固定fixture（engine-cases）

Issue E12-03（#101）の成果物．要求ID: `IMP-01`，`EVD-01`．エンジンは [`tools/impact/`](../../../tools/impact/)（`kd-impact`），出力の形式は [`docs/schemas/impact-v0.schema.json`](../../../docs/schemas/impact-v0.schema.json)，規則は [`docs/architecture/semantic-diff.md`](../../../docs/architecture/semantic-diff.md)（E12-01）と [`docs/architecture/impact-propagation.md`](../../../docs/architecture/impact-propagation.md)（E12-02，0.1.1）である．

## 形式

| ファイル | 内容 |
|---|---|
| `cases.json` | ケースの一覧（名前，観点，base・headのグラフのパス，コミットID，期待出力のパス）．`tools/impact/scripts/make_engine_inputs.py` が生成する |
| `inputs/<case>/base.json`，`head.json` | 本Issueで追加した入力グラフ（graph-v0，正規シリアライズ）．同じ生成器が作り，graph-v0の検査に通ることを生成時に確かめる |
| `expected/<case>.json` | 期待出力（impact-v0）．`tools/impact/check.sh --update` でエンジンが書き，レビューした．手で編集しない |
| `expectations.json` | 手で書いた期待値（分類ごとの件数，ノードごとの分類，主経路の規則の列，条件F1〜F5，ABI・外部契約・再生成候補・FFI辺）．エンジンの出力から写していない．出典は各ケースの `source` |

- E12-01の差分fixture（`testdata/impact/diff-cases/` の27件）は，ファイルを複製せずにそのまま入力として使う．
- 本Issueで追加した入力グラフは，E12-01の生成器（`scripts/impact/make_diff_cases.py`）の基本グラフ（架空のcrate `kd-mini-domain`．実在のコードを表さない）と照明例題のサンプルの写し（`c90` のbase）を元にした手書きのグラフである．`s05p`・`s07`・`s08`・`s09` は impact-propagation.md §11.1 が記述する比較用・ABI・S9のグラフを，`t2-brightness-limit` は §11.1 のT2の作り方（`docs/requirements/changes/t2-brightness-limit.md` §2.5の `LGT-002.1`・`LGT-002.2` の本文・検証方法を反映し，本文が変わった `LGT-002.1` は版を2，フィンガープリントを本文のSHA-256にする）を再現したものである．E12-02が使った使い捨てのグラフとバイト列が同じかは確かめていない（同書はハッシュの先頭と末尾だけを記録している）．
- **コミットIDは仮の値である．** 入力グラフは手書きでありどのコミットからも抽出していないため，全ケースで base を `1111…1`，head を `2222…2`（各40桁）とした．出力にコミットの欄が記録されることを確かめるためだけの値で，実在のコミットを指さない．

## 検査

```sh
tools/impact/check.sh                                         # 期待出力とのバイト比較，2つの作業ディレクトリ・2つの実行順，スキーマと経路の検査
cargo test -p kd-impact                                       # 期待出力・expectations.json・経路・非縮小性のテスト
python3 tools/impact/scripts/make_engine_inputs.py --check    # 入力グラフが生成器の出力と一致するか
```

## ケース一覧

件数は `seed/direct/transitive/unknown`．条件は全検証推奨の条件（impact-propagation.md §6.5）．

| ケース | 観点 | 内容 | 件数 | 条件 |
|---|---|---|---|---|
| `c01-identical` | 差分なし | E12-01の差分fixture | 0/0/0/0 | なし |
| `c02-node-added` | 追加 | 同上（S1） | 2/3/3/0 | なし |
| `c03-node-removed` | 削除 | 同上（S4） | 1/2/0/0 | なし |
| `c04-function-body-changed` | 変更 | 同上（S2） | 1/3/2/0 | なし |
| `c05-function-signature-changed` | 変更 | 同上 | 1/3/2/0 | なし |
| `c06-requirement-text-changed` | 変更 | 同上 | 1/4/2/0 | なし |
| `c07-attributes-only-changed` | 変更 | 同上 | 1/4/2/0 | なし |
| `c08-rename-without-migration` | 改名（削除＋追加） | 同上 | 2/3/2/0 | なし |
| `c09-rename-with-supersedes` | 改名 | 同上 | 1/3/2/0 | なし |
| `c10-move-file-same-module-path` | 位置だけの変化 | 同上 | 0/0/0/0 | なし |
| `c11-move-path-changed-without-migration` | 移動（削除＋追加） | 同上 | 2/3/2/0 | なし |
| `c12-move-with-supersedes` | 移動 | 同上 | 1/3/2/0 | なし |
| `c13-fingerprint-unavailable` | 未解析 | 同上 | 0/0/0/7 | F4 |
| `c14-analysis-became-unknown` | 未解析・解析範囲 | 同上 | 0/0/0/6 | F4 |
| `c15-configuration-changed` | 構成差分 | 同上（S6） | 1/0/0/12 | F2，F3，F4 |
| `c16-toolchain-changed` | 構成差分（依存ツール） | 同上 | 1/0/0/12 | F2，F3，F4 |
| `c17-configuration-id-mismatch` | 入力エラー | 同上 | 入力エラー | F1 |
| `c18-extractor-version-mismatch` | 入力エラー | 同上 | 入力エラー | F1 |
| `c19-invalid-head-graph` | 入力エラー（壊れたグラフ） | 同上 | 入力エラー | F1 |
| `c20-edge-removed-only` | 辺の削除 | 同上（S3） | 0/2/5/0 | なし |
| `c21-edge-analysis-changed` | unknown辺 | 同上（S5） | 0/0/0/7 | F4 |
| `c22-supersedes-unmatched` | 改名（警告） | 同上 | 1/1/0/0 | なし |
| `c23-supersedes-merge` | 改名（警告） | 同上 | 3/1/0/0 | なし |
| `c24-supersedes-target-existed` | 改名（警告） | 同上 | 2/3/2/0 | なし |
| `c25-id-reused` | 変更（IDの再利用） | 同上 | 1/2/5/0 | なし |
| `c26-schema-patch-differs` | 前提条件 | 同上 | 0/0/0/0 | なし |
| `c90-t1-welcome-lighting` | 開発用タスクT1 | 同上（§11.3） | 27/35/17/119 | F4，F5 |
| `e01-port-changed` | 外部契約・再生成・証明 | Portの変更．Adapter（E-BND-R），利用する関数（E-DEP-R3），生成物（E-GEN-R），証明（E-VER-R）に届く | 1/2/7/0 | なし |
| `e02-requirement-relocated` | 位置だけの変化 | 要求の位置だけが変わる．生成物だけを再生成候補にし，要求自体は影響集合に入れない | 0/1/0/0 | なし |
| `e03-inferred-edge` | 推定辺 | `inferred` の辺（decide→helper）の先の変更．辿るが分類は `unknown`（C4） | 1/1/0/5 | F4 |
| `e04-ffi-unknown-edge` | ABI影響・unknown辺 | ABIからdecideへの `binds` が `unknown`（`ffi`）．decideの変更でABIに `unknown` として届き，FFI辺を挙げる | 1/3/2/2 | F4，F5 |
| `e05-function-removed` | 削除 | 呼ばれていた関数helperの削除．呼出し元はbaseの辺でだけ届く | 1/2/4/0 | なし |
| `s05p-resolved-callee-type-changed` | 変更・伝播 | §11.2 S5'．c21と同じ辺が解決済みのまま，Eventの中身だけが変わる | 1/2/4/0 | なし |
| `s07-abi-changed` | ABI影響（FFI変更の負例） | §11.2 S7 | 1/3/4/0 | F5 |
| `s08-abi-bound-function-changed` | ABI影響 | §11.2 S8 | 1/4/3/0 | F5 |
| `s09-callee-function-changed` | 変更・伝播 | §11.2 S9（偽陰性の回帰テスト） | 1/2/4/0 | なし |
| `t2-brightness-limit` | 開発用タスクT2 | §11.4 | 2/12/13/144 | F4，F5 |

- S1〜S9，T1，T2の件数と種別ごとの内訳は impact-propagation.md §11.2〜§11.4 の値（E12-02が規則を書いた使い捨てのスクリプトで数え，代表経路を手で確かめたもの）と一致する（`expectations.json` で検査する）．
- 評価用タスク（T3・T4・T6・T7）は使っていない（`docs/evaluation/change-tasks.md` §2）．
