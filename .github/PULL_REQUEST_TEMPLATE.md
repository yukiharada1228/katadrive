<!--
タイトル: [<Issueキー>] <要約>（例: [E00-01] リポジトリ基盤を整備する）
ベースブランチ: develop
未実行の検証を成功と書かない．該当しない欄は「なし」と書き，欄を消さない．
-->

## Goal

Closes #

<!-- このPRで達成すること（1〜3文） -->

## Requirements covered

<!-- 要求ID（docs/requirements.md）と研究仮説 -->
- 要求ID: 
- Issueキー: 

## Changes

<!-- 成果物（Deliverables）の一覧．Issueに記載のないファイルを変更した場合は理由も書く -->
- 

## Acceptance Criteria

<!-- Issueの受入条件を1項目ずつ転記し，判定と根拠を書く．判定は 満たした / 未達 / 未確認 のいずれか -->

| # | 受入条件 | 判定 | 根拠（コマンド・結果・証拠パス） |
|---|---|---|---|
| 1 |  |  |  |

## Commands executed

<!-- 実際に実行したコマンドと結果（終了コード・要約）．環境（OS・ツール版）も書く -->

```sh
# 例: python3 scripts/planning/plan.py validate
```

結果:

## Evidence paths

<!-- 証拠ファイルのパス（ログ・レポート・生データ）．ソースコミット・ツール版・構成・入力ハッシュが分かるもの -->
- 

## Review findings

<!-- 実装担当と別のレビュー担当の指摘: 重大度・再現方法・修正コミット・再検証結果 -->
- 

## Known limitations / Unverified

<!-- 既知の制限，未確認事項，仮定 -->
- 

## Blockers / Next gate

- 

## 規格資料の取扱い（`docs/legal/standards-usage-rules.md`）

- [ ] 規格・仕様書（ISO，AUTOSAR，Automotive SPICE等）の原文を転載していない．要約と出典（URL・確認日）のみである
- [ ] AUTOSAR由来のヘッダ・コード・XMLスキーマ（XSD）・スキーマ生成物・ツール生成ARXMLを含めていない
- [ ] 商用ツールの生成コード・ベンダー文書・NDA下の情報を含めていない
- [ ] 「AUTOSAR」等の名称を §3 の注意に従って使っている（準拠・対応・認定を主張していない）
- [ ] 新たに参照した資料があれば，同文書 §1 に利用条件を追記した（該当なしの場合はその旨）

## Checklist

- [ ] 要求IDとIssueキーを記載した
- [ ] 受入条件ごとに実行コマンド・結果・証拠パスを記載した（未実行を成功と書いていない）
- [ ] 事実・推測・未確認を区別し，出典にURLと確認日を付けた
- [ ] 禁止された主張（`docs/project-mission.md`「主張の範囲」）をしていない
- [ ] 生成文書・マニフェストを手で編集していない（担当Issueを除く）
- [ ] 並列作業の規約（`AGENTS.md` §6）に従った
