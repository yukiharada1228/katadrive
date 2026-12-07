# E23-05 要求レジストリとReqIFの往復スパイク（使い捨て）

Issue E23-05（#114）のPoCのコードである．プロダクトコードではなく，CIからも他のコードからも使わない．要求ID: `AG-05`，`AG-01`，`GOV-02`．結果と判断は次を参照．

- 調査: [`docs/research/requirements-interop.md`](../../docs/research/requirements-interop.md)
- 証跡: [`evidence/experiments/requirements-interop/2026-12-07-e23-05-reqif-roundtrip/`](../../evidence/experiments/requirements-interop/2026-12-07-e23-05-reqif-roundtrip/record.md)

## 構成

| パス | 内容 |
|---|---|
| `scripts/interop.py` | `requirements-v0`（ADR-0012）とSDoc・StrictDoc JSON・ReqIFの相互変換，比較．写像（kd-p0）はファイル先頭のコメント |
| `scripts/run-poc.sh` | 全経路を実行し，経路ごとの比較レポート・差分・終了コードを出力する |
| `scripts/mirror_reqif_xsd.py` | OMGのReqIF XSDと依存XSDを一時ディレクトリへ取得する（**リポジトリには置かない**） |
| `scripts/validate_reqif_xsd.py` | 取得したXSDでReqIFファイルを検証する |
| `fixtures/edge.yaml` | 照明例題にない境界例（廃止・後継・XML特殊文字・バックスラッシュ・複数行・末尾空白）．親IDは架空（`ZZZ-01`）であり，`requirements/` には置かない |
| `requirements.in` | StrictDoc 0.33.0 と jsonschema の版 |

## 試した経路

| 記号 | 経路 | 何を確かめるか |
|---|---|---|
| (0) | レジストリ → SDoc → StrictDoc JSON → レジストリ | SDocへの写像そのものの欠落 |
| (1) | レジストリ → SDoc → StrictDocのReqIF出力（STRING／XHTML） → StrictDocのReqIF取込 → レジストリ | StrictDoc同士の往復 |
| (2) | (1)のReqIF → 汎用XMLリーダ（標準ライブラリ） → レジストリ | 他のツールがStrictDocのReqIFを読んだ場合の見え方（代用） |
| (3) | レジストリ → 汎用ReqIFライタ（標準ライブラリ，UTF-8） → StrictDocの取込 → レジストリ | 他のツールが出力したReqIFをStrictDocで取り込んだ場合（代用） |
| (4) | 汎用ライタ → 汎用リーダ | 写像の対照 |
| (5) | 全ReqIFのXSD検証と負例 | 出力がReqIFのスキーマに合うか |

「他のツール」は汎用のXML処理で代用しており，商用ALMでは試していない（Non-goal）．

## 再現手順

リポジトリのルートで実行する．

```sh
uv venv --python 3.12 /tmp/e2305-venv
uv pip install --python /tmp/e2305-venv/bin/python -r spikes/e23-05-requirements-interop/requirements.in
/tmp/e2305-venv/bin/python spikes/e23-05-requirements-interop/scripts/mirror_reqif_xsd.py /tmp/e2305-xsd   # 任意
STRICTDOC=/tmp/e2305-venv/bin/strictdoc PYTHON=/tmp/e2305-venv/bin/python \
  REQIF_XSD=/tmp/e2305-xsd/www.omg.org_spec_ReqIF_20110401_reqif.xsd \
  spikes/e23-05-requirements-interop/scripts/run-poc.sh <出力ディレクトリ>
```

出力の `out/steps.tsv` が各手順の終了コード，`out/summary.md` が経路ごとの属性別の比較，`out/<case>/*.diff` が正規化JSONの差分，`out/<case>/convert-filenames.tsv` が `strictdoc convert` の生成したSDocのファイル名（表題が日本語だけだと `.sdoc` というドットファイルになる）である．StrictDocのReqIF出力はUUIDと時刻を含むため，実行のたびにハッシュが変わる．

## 削除の条件

ReqIFの入出力を正式に扱うIssue（調査文書§8の条件を満たした後続Issue）が変換器を `tools/` 等に作り直した時点で，このディレクトリは削除してよい．
