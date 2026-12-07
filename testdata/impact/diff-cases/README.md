# 意味的差分の期待差分つきfixture（diff-cases）

Issue E12-01（#93）の成果物．要求ID: `IMP-01`．規則は [`docs/architecture/semantic-diff.md`](../../../docs/architecture/semantic-diff.md) にある．

## 形式

各ケースは1つのディレクトリで，次の3ファイルを持つ．

| ファイル | 内容 |
|---|---|
| `base.json` | 変更前のグラフ（graph-v0，正規シリアライズ） |
| `head.json` | 変更後のグラフ（graph-v0，正規シリアライズ） |
| `expected.json` | 期待する差分（`katadrive.semantic-diff` 0.1.0．semantic-diff.md §8）．入力エラーのケースは `error` だけを持つ |

- `c19-invalid-head-graph/head.json` だけは，入力エラーを確かめるため graph-v0 の検査に通らない（`E-DANGLING`）．他のグラフは全て `scripts/graph/check_graph.py` の検査に通る．
- `c01`〜`c26` は合成の小さなグラフ（`kd-mini-domain` という架空のcrate．実在のコードを表さない）である．`c90` のbaseは照明例題の手書きサンプル（`testdata/graph/lighting-sample.json`，E11-01）の写しで，サンプルが後で変わってもこのケースが変わらないよう固定した．
- 全ファイルは `scripts/impact/make_diff_cases.py` が生成する．期待差分は生成器の中でケースごとに手で書いており，参照実装 `scripts/impact/semantic_diff.py` を呼ばずに作る．手で編集せず，生成器を直して再生成する（自己テストが生成器の出力とのバイト一致を確かめる）．
- E12-03（`impact` エンジン）は全ケースで `expected.json` と同じ差分を出すことを目標にする．`impact-v0` に取り込む際にフィールドを変える場合は，semantic-diff.md と生成器を改訂して再生成する．

## ケース一覧

| ケース | 受入条件の観点 | 内容 | `comparability`／エラー |
|---|---|---|---|
| `c01-identical` | 追加・削除・変更（なし） | 同一のグラフ．全ノードのフィンガープリントが計算済みで解析済みのため，差分は空 | comparable |
| `c02-node-added` | 追加 | Mode に Dim バリアントを追加（contains 辺も追加） | comparable |
| `c03-node-removed` | 削除，削除ノードは旧グラフの辺 | テスト S01 を削除．削除ノードの辺は base のグラフから取る | comparable |
| `c04-function-body-changed` | 変更（関数本体） | decide の本体だけを変更（フィンガープリントだけが変わる） | comparable |
| `c05-function-signature-changed` | 変更（関数シグネチャ） | decide のシグネチャを変更（属性 signature とフィンガープリントが変わる） | comparable |
| `c06-requirement-text-changed` | 変更（要求） | 要求 MIN-001.1 の本文を変更（版も上がる） | comparable |
| `c07-attributes-only-changed` | 変更（属性のみ） | 要求 MIN-001.1 の検証方法（フィンガープリントの入力外の属性）だけを変更 | comparable |
| `c08-rename-without-migration` | 改名（移行情報なし→削除＋追加） | decide を step に改名．移行情報なし．中身が同じでも削除＋追加 | comparable |
| `c09-rename-with-supersedes` | 改名（移行情報あり） | decide を step に改名し，supersedes（rename-annotation）で旧IDを宣言．改名として確定し，辺は旧IDを新IDに読み替えて比較する | comparable |
| `c10-move-file-same-module-path` | 移動（モジュールのパスが同じ） | Mode の定義ファイルを移動（#[path] 等でモジュールのパスは同じ）．IDは同じで位置だけが変わる | comparable |
| `c11-move-path-changed-without-migration` | 移動（パス変更・移行情報なし→削除＋追加） | decide を logic モジュールへ移動（モジュールのパスが変わる）．移行情報なし→削除＋追加 | comparable |
| `c12-move-with-supersedes` | 移動（移行情報あり） | decide を logic モジュールへ移動し supersedes を宣言．改名（id_change=path）として確定 | comparable |
| `c13-fingerprint-unavailable` | 未解析（fingerprint null） | Port のフィンガープリントが両方で null（未計算）．他に変化がなくても unchanged にしない | comparable |
| `c14-analysis-became-unknown` | 変更（解析状態）・解析範囲の差分 | head で decide が解析範囲外（not_analyzed）になり，解析範囲 analysis_gaps が追加された | comparable |
| `c15-configuration-changed` | 構成差分（構成の中身） | 同じ構成ID（config:mini-host）で feature を追加．構成差分として comparability=configuration_changed | configuration_changed |
| `c16-toolchain-changed` | 構成差分（依存ツール） | 同じ構成IDでツールチェーンの版だけを変更．種は toolchain（依存ツール） | configuration_changed |
| `c17-configuration-id-mismatch` | 構成差分（構成ID不一致→入力エラー） | base と head の構成IDが異なる（別の構成の比較）．差分を作らず入力エラー | D-CONFIG-MISMATCH |
| `c18-extractor-version-mismatch` | 前提条件（抽出器の版） | head の抽出器の版が異なる．フィンガープリントを比較できないため入力エラー | D-EXTRACTOR-MISMATCH |
| `c19-invalid-head-graph` | 前提条件（壊れたグラフ） | head が graph-v0 の整合性検査に通らない（存在しないノードへの辺）．差分を作らず入力エラー | D-INVALID-GRAPH |
| `c20-edge-removed-only` | 変更（辺のみ） | Mode → MIN-001.1 の implements 辺だけを削除（ノードは変わらない） | comparable |
| `c21-edge-analysis-changed` | 変更（辺の解析状態） | decide → Event の depends_on 辺が head で unknown（path_unresolved）になった | comparable |
| `c22-supersedes-unmatched` | 改名（移行情報の照合失敗） | head の新ノードの supersedes が base にないIDを指す．改名は確定せず追加として扱い，警告を出す | comparable |
| `c23-supersedes-merge` | 改名（統合は確定しない） | on_enter と on_exit を on_change に統合し，両方を supersedes で宣言．1対1でないため改名は確定せず，削除2件＋追加1件と警告 | comparable |
| `c24-supersedes-target-existed` | 改名（新IDが既存） | 既存の decide が on_enter を吸収したと宣言（decide は base にも存在）．改名は確定せず on_enter は削除，decide は通常どおり比較 | comparable |
| `c25-id-reused` | 変更（ID再利用の限界） | Mode::On を削除し，別の意味の要素に同じID Mode::On を再利用（コードの名前の再利用は防げない）．同一IDのため変更として報告される（限界の記録） | comparable |
| `c26-schema-patch-differs` | 前提条件（スキーマ版のPATCH差） | head の schema_version が 0.1.1（PATCHだけが異なる）．比較できる | comparable |
| `c90-t1-welcome-lighting` | 検証計画（Welcome追加の机上分類） | 照明例題の手書きサンプル（E11-01）を base とし，T1 Welcomeモード追加の要求差分（docs/requirements/changes/t1-welcome-mode.md）を反映した head を手で作った机上の差分分類（Issue E12-01のVerification Plan） | comparable |

`make_diff_cases.py --index` がこの表の行を出力する．

## 検査

```sh
python3 scripts/impact/semantic_diff.py --check-cases
python3 -m unittest discover -s scripts/impact -p 'test_*.py' -v
```
