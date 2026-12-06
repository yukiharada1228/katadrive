# 計画管理スクリプト

GitHub上のMilestone・Issue・Sub-issue・依存関係は，次の2つのファイルを正本として管理する．

- `docs/planning/issue-manifest.json`: Milestone，Label，Epic，Sub-issue，依存関係，Issue本文の各項目
- `docs/planning/requirements.json`: 要求ID（仕様書v0.2のIDと，本計画が付与した派生ID）

`docs/planning/github-registration.json` は登録結果（安定キー→Issue番号・ID・URL）で，`sync` が書き出す．

## 使い方

```sh
python3 scripts/planning/plan.py validate      # 静的検査
python3 scripts/planning/plan.py docs          # docs/{roadmap,requirements,issue-map,dependency-graph}.md を再生成
python3 scripts/planning/plan.py docs --check  # 生成文書の陳腐化を検査（書き込みなし）
python3 scripts/planning/plan.py sync          # GitHubへ登録・更新（要 gh 認証）
python3 scripts/planning/plan.py verify        # GitHubから再取得してマニフェストと比較
```

Python 3.9以降と，`sync`・`verify` には認証済みの `gh` CLIが必要．外部パッケージは使わない．

## validate が検査すること

- キーとタイトルの重複，必須項目（Background〜Verification）の空欄
- 未知の要求ID・Label・Milestone・依存キー
- 親がEpicであること，EpicのMilestoneが配下の最も遅いSub-issueと一致すること
- 依存がSub-issue同士であること，後のMilestoneのIssueへの依存がないこと
- 依存グラフに循環がないこと（Kahnのアルゴリズム）
- 全ての要求IDが1件以上のSub-issueに対応すること
- H1〜H8が評価Issue（type: benchmark / review）に結び付くこと
- 仕様書§15.3が求めるEpic間の依存が，Sub-issueの依存で実現されていること

## sync の動作

再実行しても重複を作らない．既存Issueは本文中のマーカー `<!-- katadrive-key: E11-03 -->`（なければタイトルの `[E11-03]`）で照合する．

1. Labelを作成・更新する（既存のLabelは削除しない）
2. Milestoneをタイトルで照合し，なければ作成する
3. 未登録のIssueを作成する（Epic，次いでSub-issueを依存順に）
4. 本文・タイトル・Label・Milestoneがマニフェストと異なるIssueを更新する
5. ネイティブのSub-issueとして親子関係を登録する
6. ネイティブのIssue dependencies（blocked by）を登録する

マニフェストにないIssue・Label・依存は削除しない．余分な依存は `verify` が報告する．

Issue本文は直接編集しない．マニフェストを変更して `sync` を実行する．

## 変更の手順

1. `issue-manifest.json` または `requirements.json` を編集する
2. `plan.py validate` を通す
3. `plan.py docs` で生成文書を更新する
4. `plan.py sync` で登録し，`plan.py verify` で一致を確認する
5. 新規Issueがあれば `plan.py docs` をもう一度実行する（Issue番号を文書に反映するため）

キーは安定IDである．廃止したキーを別のIssueに再利用しない．
