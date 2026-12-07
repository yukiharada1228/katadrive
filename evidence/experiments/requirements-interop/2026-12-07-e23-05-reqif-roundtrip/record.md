# E23-05 要求レジストリのReqIF往復PoC（StrictDoc 0.33.0と汎用XML処理）

```text
record_format: katadrive-manual-evidence/v0
issue: E23-05
requirement_ids: AG-05, AG-01, GOV-02
kind: experiment
actor_type: ai
actor_role: 実装担当
ai_model: Claude Opus 5.5 (claude-opus-5-5)
started_at: 2026-12-07T22:00:09+09:00
finished_at: 2026-12-07T22:00:14+09:00
source_commit: 05b8a45c7a0714860ae77978cc6ae612cee2212a
base_commit: none
head_commit: none
worktree_clean: true        # 追跡対象の差分は本ディレクトリ（出力先）の旧 out/・logs/・SHA256SUMS の削除だけ
config: spikes/e23-05-requirements-interop/requirements.in
config_sha256: 7a2e20ecae2e93100bb57316e5f031989c66c972082af3ace456b514af55966f
tools:
  - strictdoc 0.33.0 (strictdoc --version)
  - Python 3.12.12 (uv venv)
  - reqif 0.1.1, lxml 6.2.1, textX 4.4.0, PyYAML 6.0.4, jsonschema 4.26.0（全93件は out/pip-freeze.txt）
  - ReqIF XSD: https://www.omg.org/spec/ReqIF/20110401/reqif.xsd と依存XSD 23件（2026-12-07取得．リポジトリには置かない．ルートXSDのSHA-256は out/tools.txt）
environment: macOS (Darwin 25.5.0), arm64
inputs:
  - requirements/lighting.yaml  sha256:ef3a5258541092ebe7aba02e21a896ebac36e97d886ce1f6f21473cef69c1d21
  - docs/schemas/requirements-v0.schema.json  sha256:11407b82a65c819d99484e67bd735560562e1fb202241fe583d6d7b460a01b8a
  - spikes/e23-05-requirements-interop/fixtures/edge.yaml  sha256:d6c9b5f65970a4dd7275aa9924ce16b208fa4048dd23fb3d31ca89acba8673ec
  - spikes/e23-05-requirements-interop/scripts/interop.py  sha256:20b6c5b6905368a8918a34a9ae806e74363ca50d875976610391d8e4b6108abc
  - spikes/e23-05-requirements-interop/scripts/run-poc.sh  sha256:1485645d3486a98273477c3d81bcc63456b3c037be22e83c0f977e79f6e90642
  - spikes/e23-05-requirements-interop/scripts/mirror_reqif_xsd.py  sha256:1959298ba6e50e01af24113bfa8aa56865ff4de8795848777c9116e391e35da7
  - spikes/e23-05-requirements-interop/scripts/validate_reqif_xsd.py  sha256:35b3b9c0cd0572c585cfc64204931a7fd789cf625d710beda737e799bb7091f2
commands:
  - cmd: spikes/e23-05-requirements-interop/scripts/run-poc.sh evidence/experiments/requirements-interop/2026-12-07-e23-05-reqif-roundtrip （全文は commands.sh）
    exit_code: 0
    result: passed
    log: out/steps.tsv, logs/
  - cmd: (run-poc.sh内) 65手順（スキーマ検証，変換，StrictDocのexport/convert，比較，XSD検証）
    exit_code: 0           # xsd-validate-negative だけが意図した負例で exit=1（合否基準どおり）
    result: passed
    log: out/steps.tsv, logs/*.log
outputs:
  - out/summary.md  sha256:3cf209e60b06a47d51ee3d246b1429aeae5fc6e4df201bc059d7b1437364ee47
  - out/steps.tsv  sha256:ba602adb09eeb706936a229198336d970f5b9307c809337317fdafcffa1d670f
  - out/tools.txt  sha256:57104e7f6a4b524e50c5cf2bb46c0d4f7b0ce11dc98f0427e0072b56f9797539
  - out/pip-freeze.txt  sha256:fe486679b7903df9410be2da61f759630cd217135f77bd9bd752920eb629e3d1
  - SHA256SUMS（out/ 以下の全ファイル）  sha256:8ff3d5124ebeba4cc23ad2743d278b05457d92c2ae870bbe39d4a2e812748ab6
result: passed
supersedes: none        # 同じディレクトリの初回実行（source_commit 412df26，PR #230 の最初のコミット）を本実行で置き換えた．理由は「再実行の経緯」
```

## 再実行の経緯

初回実行（source_commit `412df26`，2026-12-07T21:50）では，`run-poc.sh` が `strictdoc convert` の出力を `*.sdoc` のglobで保存していた．照明例題では出力のファイル名が `.sdoc`（ドットファイル）になるためglobに一致せず，`out/lighting/` に `reimported-*.sdoc` と `generic-*-reimported.sdoc` が残らなかった（レビュー指摘F-2）．`find` で列挙して保存し，生成されたファイル名を `out/<case>/convert-filenames.tsv` に記録するよう修正（コミット `05b8a45`）して再実行した．`out/summary.md` と `out/steps.tsv` のSHA-256は初回と同一である（比較結果と各手順の終了コードは変わらない）．

## 目的と前提

- 目的: 要求レジストリ `requirements-v0`（ADR-0012）をReqIFへ出し，取り込み直したときに失われる属性を属性ごとに数える．Issue E23-05の受入条件「1形式のPoC結果」「往復で失われる属性の列挙」の根拠とする．
- 合否基準（本記録の作成前，探索の試行（記録外）の後に定めた）: (a) `out/steps.tsv` の全手順が実行され，終了コードが記録されている．(b) 負例 `xsd-validate-negative` は終了コード1，それ以外は0．(c) 往復の一致・不一致は測定値であり合否に使わない（欠落を見つけることが目的のため）．
- 「他のツール」はPythonの標準ライブラリによる汎用ReqIFリーダ・ライタで代用した．商用ALMでは試していない（Issueの Non-goal）．

## 手順

`commands.sh` のとおり．経路（0）〜（5）の意味は [`spikes/e23-05-requirements-interop/README.md`](../../../../spikes/e23-05-requirements-interop/README.md) にある．入力は照明例題のレジストリ22件と境界例5件（`edge.yaml`，架空の親ID）．

## 結果

属性ごとの集計は `out/summary.md`，経路ごとの差分は `out/<case>/*.diff`，比較の生データは `out/<case>/*.report.json` にある．要点（すべて本実行で観測した事実）:

| 経路 | 照明例題22件 | 境界例5件 |
|---|---|---|
| (0) SDoc → StrictDoc JSON | 要求の全14属性が一致 | 全属性一致 |
| (1) StrictDoc ReqIF（STRING） → StrictDoc取込 | 全属性一致．本文指紋22/22 | 末尾空白のある本文1件だけ空白が消えた（指紋4/5） |
| (1) StrictDoc ReqIF（XHTML） → StrictDoc取込 | 全属性一致．22/22 | 同上（4/5） |
| (2) StrictDoc ReqIF（STRING） → 汎用リーダ | 本文・検証方法の22件すべてが `\uXXXX` のエスケープ文字列として読まれた（指紋0/22） | 非ASCIIを含む4件が同様．改行は `\n` の2文字になった（1/5） |
| (2) StrictDoc ReqIF（XHTML） → 汎用リーダ | 全属性一致（22/22） | 段落内の改行の後にインデントの空白が入った1件，末尾空白の1件が不一致（3/5） |
| (3) 汎用ライタ（UTF-8） → StrictDoc取込 | 本文・検証方法22件すべてが文字化け（UTF-8をLatin-1として解釈した形．0/22）．版の整数型（`ATTRIBUTE-VALUE-INTEGER`）は取込後のSDoc文法で `String` になった（`out/lighting/generic-integer-reimported.sdoc`） | 非ASCIIの4件が文字化け．ASCII本文中の `\u0041` が `A` に変わった |
| (4) 汎用ライタ → 汎用リーダ（対照） | 全属性一致 | 全属性一致 |
| 全経路共通 | 文書の属性のうち `title` 以外（`document.id`・`source`・`source_version`・`issue`，`schema`・`schema_version`）とYAMLのコメントは，写像に置き場所がなく失われた | 同左 |
| 取込後のSDocのファイル名（(1)(3)の4通り） | 表題が日本語だけのため `.sdoc`（ドットファイル） | 表題から英数字以外を除いた `E23_05.sdoc` |
| (5) XSD検証 | 出力した8件のReqIFはすべてXSDに適合．負例は不適合（終了コード1） | — |

StrictDocの実装（`strictdoc/helpers/string.py` の `escape`/`unescape`，`sdoc_to_reqif_converter.py`）を読んだところ，STRING型の値の出力で `str.encode("unicode_escape")`，取込で `decode("unicode_escape")` を使い，出力前に値の末尾の空白を `rstrip()` で除いていた（確認: ソース，StrictDoc 0.33.0のインストール済みパッケージ）．上の(2)(3)と末尾空白の結果はこの実装と整合する．取込後のSDocのファイル名は `create_safe_document_file_name`（同 `helpers/string.py`．英数字以外の並びを `_` に置き換え，末尾の `_` を除く）で文書の表題から作られていた．ReqIFには元のSDocのファイル名を運ぶ置き場所がなく，ファイル名は往復で失われる．

## 解釈（推測を含む場合はその旨）

- StrictDoc同士の往復では，写像した要求の属性は末尾空白を除いて保たれる（事実）．末尾空白の欠落は本文指紋（S6）の不一致として検出できた（事実: 指紋4/5）．
- StrictDocの既定（STRING）のReqIFは，日本語の本文を他のツールが正しく読めない可能性が高い（推測．汎用XMLリーダで確認した事実からの推論．商用ALMでは未確認）．XHTMLの出力（`--reqif-multiline-is-xhtml`）は汎用リーダで読めた．
- 他のツールが出したUTF-8のReqIFをStrictDoc 0.33.0で取り込むと，非ASCIIの値が文字化けする（事実: 汎用ライタで代用した入力で観測）．実在のALMの出力でも同じになるかは未確認．

## 未確認事項・既知の制限

- 商用ALM（Polarion，DOORS Next，codebeamer等）での読み込み・出力は試していない．
- 汎用リーダはXHTMLの段落を `\n\n` で連結し，空白を畳まない．XHTMLの空白の解釈は実際のツールで異なり得る．
- StrictDocのReqIF出力はUUIDと時刻を含むため，再実行するとReqIFファイルのハッシュは変わる．比較結果（`summary.md`）は事前の試行（記録外）と同一だった．
- `*.diff` は Python の `str.splitlines` で行を分けているため，文字化けした文字列に含まれる U+0085 等で行が途中で折れて見える．JSON本体（`*.json`）は影響を受けない．
- `pip-freeze.txt` は uv の venv に pip がないため `importlib.metadata` で列挙した．
