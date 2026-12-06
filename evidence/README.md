# 証跡ディレクトリの規約

状態: 初版（2026-12-07）．Issue: E00-04（#31）．要求ID: `PRC-01`，`EVD-01`．

本書は，人が手作業で残す証跡（調査・実験・計測・レビュー・手動で実行したテスト）の保存場所・命名・必須メタデータを定める．ツールが自動生成する証跡レコードのスキーマは本書の範囲外であり，Issue E23-03（`docs/schemas/evidence-v0.schema.json`，`docs/architecture/evidence.md`）で定める．E23-03は本規約の項目を上位互換で取り込む前提である（§8）．

関連する様式:

- フェーズ報告（ゲートレビュー記録）: [`docs/templates/phase-report.md`](../docs/templates/phase-report.md)
- レビュー指摘: [`docs/templates/review-finding.md`](../docs/templates/review-finding.md)

## 1. 基本原則

1. **未実行を成功と記載しない．** 実行していない検証・テスト・計測の結果は `not_run` と書く．「成功するはず」「CIが緑だった別コミットと同じ」「前回成功した」は成功の根拠にならない．成功（`passed`）と書けるのは，記録したコミットと構成でコマンドを実際に実行し，終了コードと出力（ログ）を保存した場合だけである．
2. **部分的な実行を全体の成功と書かない．** 一部だけ実行した場合は，実行した範囲と実行しなかった範囲を分けて書く．タイムアウト・中断・環境エラーは `timeout`・`error` と書き，`failed` とも `passed` とも書かない．
3. **証跡は特定のコミット・構成・ツール版・入力に結び付ける（`EVD-01`）．** 結び付けられない証跡は「出所不明」と明記し，判定の根拠に使わない．
4. **事実・推測・未確認を書き分ける．** 解釈や推測は「推測」，確かめていない事項は「未確認」と明記する（`AGENTS.md` §5）．数値・結果・出典を捏造しない．
5. **一度コミットした実行記録は書き換えない．** 誤りを見つけた場合は新しい実行ディレクトリを作り，`supersedes` に古い方を書く．古い記録は削除しない．誤字の修正など結果に影響しない変更は可とし，コミットメッセージに理由を書く．
6. **絶対パス・ユーザー名・ホスト名などの個人・環境情報を含めない**（§5）．

## 2. ディレクトリの階層

```
evidence/
  README.md                      # 本書
  <領域>/                        # 例: experiments, impact-eval, verify, test, mvp
    [<主題>/]                    # 任意．例: experiments/change-tasks, impact-eval/manual
      <実行ID>/                  # 1回の実行・調査・レビューの単位（§3）
        record.md                # 必須．メタデータと結果（§4）
        SHA256SUMS               # 入力・出力ファイルのハッシュ（§4.3）．ファイルがない場合は省略可
        commands.sh              # 任意．実行したコマンドをそのまま再実行できる形で置く
        logs/                    # 任意．標準出力・標準エラーの保存先
        raw/                     # 任意．生データ（計測値・回答・集計前の表）
        out/                     # 任意．集計結果・図・生成物
```

- **領域** は証跡の種類を表す英小文字の名前である．計画マニフェスト（`docs/planning/issue-manifest.json`）は各Issueの証拠パスとして，2026-12-07時点で次の領域・主題を予定している（いずれも未作成．作成はそれぞれのIssueが行う）．

  | 領域 | マニフェスト上の主題の例 |
  |---|---|
  | `experiments/` | `change-tasks/`，`dev-tasks/`，`eval-tasks/`，`ablation/`，`artifacts/`，`cli/`，`defects/`，`pilot/`，`porting/` |
  | `impact-eval/` | `manual/`，`followup/` |
  | `mvp/` | `welcome-mode/`，`welcome-mode/abi/` |
  | `verify/`，`test/`，`mutation/`，`differential/` | なし（領域直下に実行IDを置く） |
  | `autosar/` | `l3/` |
  | `external/` | `usability/` |

  上の表にない領域を新しく作る場合は，担当IssueのDeliverablesまたはPRで領域名と用途を示し，本表への追記は E00 系のIssueで行う．既存の領域で足りる場合は新設しない．

- 1つの実行IDのディレクトリは1つのIssueに属する．複数のIssueが同じ実行ディレクトリに書き込まない（`AGENTS.md` §6）．
- フェーズ報告（ゲートレビュー記録）は `evidence/` ではなく，各ゲートIssueのDeliverablesにあるパス（例: `docs/reviews/m0-gate-review.md`）に置き，そこから `evidence/` の実行ディレクトリを参照する．
- 調査文書の本文は `docs/research/` に置く．`evidence/` には，その調査で保存した検索条件・取得日・集計表など再確認に必要な資料だけを置く（規格原文は置かない．§6）．

## 3. 命名規則

### 3.1 実行ID

```
<YYYY-MM-DD>-<issueキーの小文字>-<短い説明>
```

- `YYYY-MM-DD` は実行（または調査・レビュー）を開始した日付．時差は `record.md` の `started_at` に書く．
- `issueキーの小文字` は `e12-08` の形式．
- `短い説明` は英小文字・数字・ハイフンだけで，3〜40文字程度にする．対象・条件・参加者の仮名などを入れる．
- 同じ日に同じ内容を複数回実行した場合は末尾に `-r2`，`-r3` を付ける．

例:

- `evidence/impact-eval/manual/2027-03-02-e12-08-t2-p01/`（評価者P01による手作業の影響調査）
- `evidence/verify/2027-04-10-e15-02-kani-lighting-invariants/`
- `evidence/experiments/change-tasks/2027-05-01-e12-09-t4-katadrive-r2/`

### 3.2 ファイル・ディレクトリ名の共通規則

- 英小文字・数字・ハイフン（`-`）・ドット（`.`）・アンダースコア（`_`）だけを使う．空白・日本語・大文字は使わない（`README.md`，`SHA256SUMS` は例外）．
- 人の実名・アカウント名を名前に入れない．評価者・参加者は `p01` のような仮名を使い，仮名と実名の対応表はリポジトリに置かない．
- 日付は ISO 8601（`YYYY-MM-DD`），時刻は `record.md` の中で ISO 8601 の時差つき（例: `2026-12-07T14:05:00+09:00`）で書く．

## 4. 必須メタデータ（`record.md`）

各実行ディレクトリの `record.md` は，先頭に次のメタデータブロックを持つ．キー名は英語で固定し，値がない項目は削除せず `none`（該当なし）または `unknown`（不明．理由を `notes` に書く）と書く．

````markdown
# <実行の題>

```text
record_format: katadrive-manual-evidence/v0
issue: E12-08
requirement_ids: EVD-01, IMP-02
kind: experiment            # research | experiment | measurement | test-run | review | other
actor_type: human           # human | ai
actor_role: 評価者P01        # 役割と仮名．実名・アカウント名は書かない
ai_model: none              # actor_type: ai の場合はモデル名・版（例: エージェントの名称と版）
started_at: 2027-03-02T10:00:00+09:00
finished_at: 2027-03-02T11:30:00+09:00
source_commit: <40桁のコミットSHA>
base_commit: none           # 変更の比較を扱う場合は base の40桁SHA
head_commit: none           # 同 head の40桁SHA
worktree_clean: true        # false の場合は未コミットの差分を patch として保存し，そのハッシュを inputs に書く
config: <構成ID または構成ファイルのリポジトリ相対パス>
config_sha256: <構成ファイルのSHA-256 または none>
tools:
  - rustc 1.xx.y (<コミットハッシュ> <日付>)   # `--version` の出力をそのまま
  - cargo 1.xx.y
environment: <OS名と版>, <CPUアーキテクチャ>   # ホスト名・ユーザー名は書かない
inputs:
  - <リポジトリ相対パス>  sha256:<64桁>
commands:
  - cmd: <実行したコマンド．リポジトリのルートからの相対パスで書く>
    exit_code: 0
    result: passed          # passed | failed | not_run | error | timeout
    log: logs/<ファイル名>
outputs:
  - out/<ファイル名>  sha256:<64桁>
result: passed              # 実行全体の結果．値域は commands と同じ
supersedes: none            # 置き換える古い実行ディレクトリのパス
```

## 目的と前提
## 手順
## 結果
## 解釈（推測を含む場合はその旨）
## 未確認事項・既知の制限
````

### 4.1 項目の意味

| キー | 必須 | 内容 |
|---|---|---|
| `record_format` | 必須 | 本規約の版．`katadrive-manual-evidence/v0` |
| `issue` / `requirement_ids` | 必須 | Issueキーと要求ID（`docs/requirements.md`） |
| `kind` | 必須 | 証跡の種類 |
| `actor_type` | 必須 | 実施者の種別．人間なら `human`，AIエージェントなら `ai`．人とAIが共同で行った場合は主に操作した側を書き，`notes` に分担を書く |
| `actor_role` / `ai_model` | 必須 | 役割（実装担当・レビュー担当・評価者など）と仮名．AIの場合はモデル名と版を `ai_model` に書く |
| `started_at` / `finished_at` | 必須 | 日時（時差つき） |
| `source_commit` | 必須 | 実行したソースのコミットSHA（短縮しない40桁） |
| `base_commit` / `head_commit` | 該当時 | 変更前後を比較する証跡（影響分析，変更タスク等）で必須 |
| `worktree_clean` | 必須 | 未コミットの変更がない状態で実行したか |
| `config` / `config_sha256` | 必須 | 構成（ターゲット，feature，車種設定，ツール設定など）とそのハッシュ |
| `tools` | 必須 | 使用したツールの名前と版．`--version` 等の出力をそのまま貼る．取得できない場合は取得できない旨 |
| `environment` | 必須 | OSと版，CPUアーキテクチャ．計測の場合はターゲット・クロック等も |
| `inputs` | 必須 | 入力ファイル（データ・要求文書・設定・質問票など）とSHA-256 |
| `commands` | 必須 | 実行したコマンド・終了コード・結果・ログ．手作業の手順（読解・インタビュー・目視確認など）の場合は `cmd` に手順の要約を書き，`exit_code: none` とする |
| `outputs` | 該当時 | 出力ファイルとSHA-256 |
| `result` | 必須 | 全体の結果．1つでも `not_run` が残る場合は全体を `passed` にしない（§4.2） |
| `supersedes` | 必須 | 置き換える古い記録．なければ `none` |

### 4.2 結果の値域と判定規則

| 値 | 使う場面 |
|---|---|
| `passed` | 記録したコミット・構成でコマンドを実行し，終了コード・出力・合否基準で成功を確認した |
| `failed` | 実行し，合否基準を満たさなかった |
| `not_run` | 実行していない（環境・権限・時間がない，依存が未完了，対象外など）．理由を書く |
| `error` | 実行を試みたが，環境・ツール・手順の問題で判定できる結果を得られなかった |
| `timeout` | 制限時間内に終わらず判定できなかった |

- 全体の `result` は，全ての `commands` が `passed` のときだけ `passed` とする．`not_run`・`error`・`timeout` が1つでもあれば，全体をその値（複数ある場合は `failed` > `error` > `timeout` > `not_run` の順で優先）とし，`passed` の範囲を本文に書く．
- CI上の結果を引用する場合は，ワークフロー実行のURL・コミットSHA・ジョブ名を書く．ジョブが実行されていない（キュー待ち・ランナー未割当を含む）場合は `not_run` である．ローカルで同じコマンドを実行した場合は，ローカルの実行として別に記録し，CIの結果と混同しない．
- 合否基準は実行前に `目的と前提` に書く．実行後に基準を変えた場合は，変えた理由と変更前の基準での判定も書く．

### 4.3 ハッシュの取り方

- アルゴリズムは SHA-256 とする．リポジトリのルートで実行し，パスはリポジトリ相対で記録する．

  ```sh
  # macOS
  shasum -a 256 docs/requirements/lighting-transitions.csv
  # Linux (GNU coreutils)
  sha256sum docs/requirements/lighting-transitions.csv
  ```

- 実行ディレクトリ内のファイルは，そのディレクトリで `shasum -a 256 <ファイル> > SHA256SUMS` のように一覧を作る．ディレクトリ全体を入力とする場合は，その一覧ファイル自体のハッシュを `inputs` に書く．
- リポジトリにコミットされた入力は `source_commit` とパスで特定できるが，その場合も入力ハッシュを書く（作業ツリーの未コミット変更を見落とさないため）．
- 外部の資料（Web上の文書・データ）は URL・確認日を書く．ダウンロードして使った場合はそのハッシュも書く．ただし利用条件上再配布できないものはリポジトリに置かない（§6）．

## 5. 絶対パス・ユーザー名・環境情報を含めない規則

証跡（`record.md`，ログ，生データ，図）とフェーズ報告に，次を含めない．

- 絶対パス（`/Users/…`，`/home/…`，`C:\Users\…`，`/private/tmp/…` など）．パスはリポジトリ相対で書き，必要なら `<repo>`，`<home>`，`<tmp>` で置き換える
- OSのユーザー名，ホスト名，メールアドレス，IPアドレス，MACアドレス
- APIトークン・パスワード・Cookie・秘密鍵などの認証情報
- 評価者・インタビュー対象者の実名や所属を特定できる情報（仮名を使う）

ツールのログに上記が含まれる場合は，保存前に置き換える．置き換えた場合は `record.md` の `notes` に「置き換えた項目の種類」を書く（置き換え前の値は書かない）．置き換えると結果の再現に必要な情報が失われる場合は，その旨を「未確認事項・既知の制限」に書く．

コミット前の点検（補助．該当行は人が読んで判断する）:

```sh
# 絶対パス・ホームディレクトリの痕跡（本書は規則の説明として例示を含むため除外）
grep -rnE '/Users/|/home/|[A-Za-z]:\\Users\\|/private/(tmp|var)/' evidence docs/reviews --exclude=README.md
# メールアドレス・トークンらしき文字列
grep -rnE '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}|gh[pousr]_[A-Za-z0-9]{20,}' evidence --exclude=README.md
```

この点検は網羅的ではない．ツールによる検査（絶対パスを含むレコードの拒否）は E23-03 の受入条件で扱う．

## 6. 置いてはいけないもの

- 規格・仕様書（ISO，AUTOSAR，Automotive SPICE等）の原文，AUTOSAR由来のヘッダ・XMLスキーマ・ツール生成ARXML，商用ツールの生成コード・ベンダー文書・NDA下の情報．詳細は [`docs/legal/standards-usage-rules.md`](../docs/legal/standards-usage-rules.md) §2 に従う
- 利用条件上，再配布できない外部データ（ハッシュ・URL・確認日だけを記録する）
- 個人情報（§5）

### 6.1 大きなファイル（仮定）

10 MB を超える生データは，リポジトリに直接コミットする前にPRで扱いを相談する（Git LFS・外部保管・抜粋など）．この閾値は運用経験のない段階での仮定であり，E23-03 または実データが発生したIssueで見直す．外部に保管する場合も，`record.md` に保管場所・取得方法・SHA-256 を書く．

## 7. フェーズ報告・レビュー指摘との関係

- 各フェーズ（Milestone）のゲートレビューは [`docs/templates/phase-report.md`](../docs/templates/phase-report.md) の11項目（仕様書§10: Goal / Commit / Requirements covered / Commands executed / Results / Evidence paths / Benchmark raw data / Review findings / Known limitations / Blockers / Next gate）で書き，`Evidence paths` に本規約の実行ディレクトリを列挙する．
- 独立レビュー担当が新規クローンから再現した結果（`PRC-01`）も，1つの実行ディレクトリ（`kind: review`，`actor_role: レビュー担当`）として記録する．
- レビュー指摘は [`docs/templates/review-finding.md`](../docs/templates/review-finding.md) の様式で，重大度・再現方法・修正コミット・再検証結果を記録する．
- PR本文（`.github/PULL_REQUEST_TEMPLATE.md`）の「Evidence paths」には，本規約の実行ディレクトリのパスを書く．証拠ファイルを伴わない軽微な検査（文書の語句検索など）は，従来どおりPR本文にコマンドと結果を記録してよい．

## 8. E23-03（自動証跡スキーマ）との対応

本規約の `record.md` メタデータは，E23-03 が定める予定の必須項目（マニフェスト記載: ソースコミット・base/head・構成ID・ツール名と版・入力ハッシュ・実行コマンド・結果・開始/終了）と同じ内容を持つように選んだ．結果の値域（`passed`/`failed`/`not_run`/`error`/`timeout`）も同マニフェストの記載に合わせた．

- E23-03 は本規約の項目を取り込み，対応表を `docs/architecture/evidence.md` に記載する前提である（マニフェストのE23-03受入条件）．
- E23-03 のスキーマが確定した後は，ツールが出力する証跡はそのスキーマに従う．本規約の `record.md` は手作業の証跡の様式として残すか，スキーマへ移行するかを E23-03 で判断する．
- 二重管理のリスク（項目名や値域の食い違い）は E23-03 で解消する．それまでは本規約を手作業の証跡の正とする．

## 9. 未確認事項・既知の制限

- 本規約は運用前の初版である．実際の証跡（M1以降の実験・計測）で使った結果，項目の過不足を見直す必要がある（未確認）．
- §5 の点検コマンドは補助であり，全ての個人・環境情報を検出できる保証はない．
- `record.md` の書式を機械的に検査するツールはまだない（E23-03 以降）．
