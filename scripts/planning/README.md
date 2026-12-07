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

## CIによる自動検査（Issue E00-02，要求 `PLN-01` / `OPS-01`）

計画とGitHub登録状態の乖離を手動実行に頼らず見つけるため，次の2つのワークフローを置く．CIは目的ごとに別ファイルにする規約（`AGENTS.md` §6）に従い，PR時の静的検査と定期的なGitHub照合を分けた．

| ワークフロー | 契機 | 実行するコマンド | 権限 |
|---|---|---|---|
| `.github/workflows/planning.yml` | `docs/planning/**`，`scripts/planning/**`，生成文書4件，ワークフロー自身を変更するPR，および `develop`/`main` へのpush，`workflow_dispatch` | `plan.py validate`，`plan.py docs --check`，`python3 -m unittest discover -s scripts/planning -p 'test_*.py' -v` | `contents: read` |
| `.github/workflows/planning-verify.yml` | 毎週月曜 00:00 UTC（`schedule`．既定ブランチで動く）と `workflow_dispatch` | `plan.py verify` | `contents: read`，`issues: read` |

外部アクションは `actions/checkout`（v4.2.2）だけで，コミットSHAで固定している．Pythonはランナー既定の `python3` を使い，外部パッケージは使わない．

### PR時に失敗する例

`plan.py validate` は1件でも誤りがあれば終了コード1で終わり，ジョブが失敗する．代表的な負例は `scripts/planning/test_plan.py` が一時ディレクトリにリポジトリの一部を複製して再現している．

| 負例 | 出力される誤り |
|---|---|
| 依存（`depends_on`）にマニフェストにないキーを入れる | `ERROR: <キー>: unknown dependency <キー>` |
| 依存に循環を入れる | `ERROR: dependency cycle among: [...]` |
| ある要求IDをどのSub-issueからも参照しない | `ERROR: requirement <ID> is not covered by any sub-issue` |
| マニフェストを変えたのに生成文書を再生成しない | `STALE: <ファイル名>` （`docs --check`） |

### verifyが失敗する例

`plan.py verify` はGitHubから全Issueを読み直し，タイトル・本文・Milestone・Label・ネイティブの親子関係・ネイティブの依存（blocked by）・Milestone/Labelの存在をマニフェストと比べる．1件でも違えば `MISMATCH:` を出して終了コード1で終わる．親子関係を1件外した場合は `MISMATCH: <キー>: native parent is None, expected #<番号>` となる．Issueの作成・編集・クローズは行わない（Non-goal）．

verifyは厳密一致を検査するため，マニフェストにないLabel（例: 作業管理用に後から付けたLabel）がIssueに付いていても `labels differ` として報告する．報告された差分の扱い（マニフェストへの追加，Labelの除去，または検査対象からの除外）はE00系のIssueで判断する．

### 権限とトークン（未確認事項を含む）

- 確認した事実: GitHub Docsの権限表によれば，REST APIのsub-issue一覧とblocked-by一覧の取得はIssuesのread権限で足り，追加・削除はwrite権限を要する（https://docs.github.com/en/rest/authentication/permissions-required-for-fine-grained-personal-access-tokens ，https://docs.github.com/en/rest/issues/sub-issues ，確認日 2026-12-07．検索結果の要約に基づく）．
- 未確認: `plan.py verify` はGraphQL（`parent`，`blockedBy`）で読む．ワークフローの `GITHUB_TOKEN`（`issues: read`）でこれらのフィールドが読めるかは，GitHub Actionsのランナーが割り当てられず実行できていないため未確認である（2026-12-07時点）．ローカルではプロジェクトオーナーの `gh` 認証で読めることを確認した．
- 読めなかった場合の代替: リポジトリのSecret `PLANNING_VERIFY_TOKEN` にIssues: readだけを持つfine-grained PATを登録すると，ワークフローはそちらを使う（未登録なら `GITHUB_TOKEN`）．それでも不十分な場合は，REST（`GET /repos/{owner}/{repo}/issues/{n}/sub_issues`，`.../dependencies/blocked_by`）へのfallbackを `plan.py` に追加する．Secretの登録はプロジェクトオーナーが行う．

### ローカルでの再現

CIと同じコマンドをローカルで実行できる．

```sh
python3 scripts/planning/plan.py validate
python3 scripts/planning/plan.py docs --check
python3 -m unittest discover -s scripts/planning -p 'test_*.py' -v
python3 scripts/planning/plan.py verify   # 要 gh 認証
```

## 変更の手順

1. `issue-manifest.json` または `requirements.json` を編集する
2. `plan.py validate` を通す
3. `plan.py docs` で生成文書を更新する
4. `plan.py sync` で登録し，`plan.py verify` で一致を確認する
5. 新規Issueがあれば `plan.py docs` をもう一度実行する（Issue番号を文書に反映するため）

キーは安定IDである．廃止したキーを別のIssueに再利用しない．
