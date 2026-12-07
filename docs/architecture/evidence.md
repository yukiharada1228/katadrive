# 証跡レコード形式（evidence-v0）

状態: 初版（2026-12-07）．Issue E23-03（#106）の成果物．要求ID: `EVD-01`，`OPS-01`．スキーマの正本は [`docs/schemas/evidence-v0.schema.json`](../schemas/evidence-v0.schema.json)（JSON Schema 2020-12）であり，本書はその項目の意味・規則・保存場所・版管理と，手作業の証跡規約（[`evidence/README.md`](../../evidence/README.md)，E00-04）との対応を定める．位置付けは [ADR-0007](../adr/0007-engineering-toolchain-architecture.md) 決定1・2・5と [`toolchain-dataflow.md`](toolchain-dataflow.md) §4（D-07，D-12，D-18）・§7 に従う．本書は形式の定義であり，証跡を書き出すツール（`trace`・`cli` 等）はまだ実装していない．

## 1. 範囲

- 対象: 生成・検証・計測・解析の各ツール（KataDriveの5機能と，`cli` が起動する既存ツールの取り込み）が共通に出力する証跡レコードの形式．人が手作業で書く証跡も，同じ形式に写せるように項目を選んだ（§9）．
- 決めること: 必須項目（ソースコミット・base/head・構成ID・ツール名と版・入力ハッシュ・実行コマンド・結果・開始/終了），結果の値域と未実行を `passed` にしない規則，絶対パス・ユーザー名・ホスト名を含めない規則，保存場所と命名，スキーマの版管理．
- 決めないこと（Non-goals・他Issue）: 証跡の署名・改ざん検知（§12で将来検討として記録），グラフの安定IDの形式（E11-01），JUnit XML等の取り込み方（E23-04），生成物の来歴ヘッダの最終形（E13-01．§10で部分集合の候補だけを示す），CLIの出力先・終了コード（E14-01），証跡を読み書きするRustの型（E11-03）．

## 2. 基本の考え方

1. **1回の実行に1レコード．** 1つのレコードは，1回のツール起動（例: `katadrive impact` の1回）または1回の手作業の手順を表し，その中で実行した1つ以上のコマンドを `commands` に持つ．
2. **結び付け（`EVD-01`）．** 各レコードは，ソースコミット（比較の場合はbase/head），作業ツリーの未コミット差分，構成，ツールの名前と版，入力のSHA-256，出力のSHA-256を持つ．結び付けられない値は推測で埋めず，該当なしは `null`（手作業規約の `none`）とする．
3. **未実行は成功ではない．** 実行していないコマンドは `not_run`，判定できなかったものは `error`・`timeout` とし，`passed` とも `failed` とも区別する（§4）．
4. **環境情報を残さない．** パスはリポジトリ相対（または実行ディレクトリ相対）で書き，ユーザー名・ホスト名・メールアドレス・認証情報を含めない（§6）．
5. **未知の項目を持たない．** スキーマの全てのオブジェクトは `additionalProperties: false` である．項目を足す場合は版を上げる（§8）．これにより，ホスト名などを入れる自由記述の欄ができず，全ての文字列が§6の検査を受ける．

## 3. 項目

「必須」は，キーを省略できないことを表す．値がない場合は `null` を書く（省略しない）．`null` を許す項目は「null可」と書く．

### 3.1 最上位

| キー | 必須 | 型・値域 | 内容 |
|---|---|---|---|
| `schema` | 必須 | `"katadrive.evidence"` | 形式の識別子（ADR-0007 決定5-1） |
| `schema_version` | 必須 | `0.1.z` | 形式の版（§8） |
| `run_id` | 必須 | `<YYYY-MM-DD>-<…>`（英小文字・数字・ハイフン，80文字以内） | 実行ID．保存場所のディレクトリ名と同じ（§7） |
| `issue` | 必須（null可） | `E00-00` 形式 | 対応するIssueキー．Issueに属さない実行（開発者のローカル実行等）は `null` |
| `requirement_ids` | 必須 | 要求IDの配列（空可） | `docs/requirements.md` の要求ID |
| `kind` | 必須 | `research`，`experiment`，`measurement`，`test-run`，`review`，`check`，`build`，`analysis`，`generation`，`verification`，`other` | 証跡の種類．手作業規約の6種に，ツールの5種を足した上位集合 |
| `producer` | 必須（null可） | `{name, version, command}` | レコードを書いたプログラムの名前・版・サブコマンド．人が手で書いた場合だけ `null`．`actor.type` が `tool` なら必ず値を持つ |
| `actor` | 必須 | `{type: human｜ai｜tool, role, ai_model}` | 実施者の種別と役割．`ai` なら `ai_model` にモデル名と版．実名・アカウント名は書かない |
| `site` | 必須 | `local`，`ci`，`target`，`other` | 実行した場所．`ci` の場合は `ci` を必須とする |
| `ci` | `site: ci` のとき | `{provider, run_url, job, run_attempt}` | CIの実行の識別（`run_url` は `https://` のみ） |
| `started_at` / `finished_at` | 必須 | RFC 3339（時差つき） | 実行全体の開始・終了 |
| `source` | 必須 | §3.2 | コミットと作業ツリー |
| `config` | 必須 | `{id, path, sha256}` | 構成ID（ターゲット・feature・ツール設定等の名前），構成ファイルのパス（null可）とSHA-256（パスがあれば必須） |
| `tools` | 必須（1件以上） | `[{name, version, version_output}]` | 使ったツールの名前・版と，`--version` 等の出力そのまま（null可） |
| `environment` | 必須 | `{os, arch, target}` | OSと版，CPUアーキテクチャ，ターゲット（MCU等．null可）．ホスト名の欄は持たない |
| `inputs` | 必須（空可） | ファイル `{path, sha256, schema, schema_version}` または外部資料 `{url, retrieved_on, sha256}` | 入力とハッシュ．IR族の文書なら `schema`・`schema_version` も書く（ADR-0007 決定5-5） |
| `commands` | 必須（1件以上） | §3.3 | 実行したコマンドと結果 |
| `outputs` | 必須（空可） | `{path, sha256, schema, schema_version}` | 出力とハッシュ |
| `result` | 必須 | §4 | 実行全体の結果 |
| `result_reason` | 必須（null可） | 文字列 | `result` が `passed` 以外のときは必須．`passed` の範囲と，そうでない理由 |
| `links` | 任意 | `[{id, graph_sha256}]` | この証跡が根拠となるグラフのノード（Test・Proof等）の安定IDと，そのグラフ文書のSHA-256（ADR-0007 決定2(a)）．IDの形式はE11-01で決まる |
| `supersedes` | 必須（null可） | 相対パス | 置き換える古いレコードのパス |
| `redactions` | 任意 | `absolute-path`，`username`，`hostname`，`email`，`ip-address`，`credential`，`personal-name`，`other` の配列 | 保存前に置き換えた値の種類（置き換え前の値は書かない） |
| `notes` | 任意 | 文字列 | 補足 |

### 3.2 `source`

| キー | 必須 | 内容 |
|---|---|---|
| `commit` | 必須 | 実行したソースのコミットID（短縮しない40桁．SHA-256のリポジトリでは64桁） |
| `base_commit` / `head_commit` | 必須（null可） | 変更前後を比べる実行（`impact`，変更タスク等）のbase/head．片方だけを書くことはできない |
| `worktree_clean` | 必須 | 未コミットの変更がない状態で実行したか |
| `worktree_patch` | 必須（null可） | `worktree_clean: false` のときは未コミット差分を保存したパッチの `{path, sha256}`（必須）．`true` のときは `null` |

### 3.3 `commands` の各要素

| キー | 必須 | 内容 |
|---|---|---|
| `id` | 必須 | レコード内で一意の名前（英小文字・数字・`_`・`-`） |
| `execution` | 必須 | `process`（プロセスを起動し終了コードを得た）または `manual`（読解・インタビュー・目視確認などの手作業．`exit_code` は `null`） |
| `cmd` | 必須 | 実行したコマンド．リポジトリのルートからの相対パスで書く．手作業は手順の要約 |
| `cwd` | 必須 | 作業ディレクトリ（リポジトリ相対．ルートは `.`） |
| `started_at` / `finished_at` | 必須（null可） | コマンドの開始・終了．`process` で `passed` の場合は必須 |
| `exit_code` | 必須（null可） | 終了コード．`not_run` と `manual` は `null` |
| `expected_exit_code` | 任意（既定0） | 合格とする終了コード．負例の確認（検査器が拒否することを確かめる）では1等を書く |
| `timeout_s` | `timeout` のとき | 制限時間（秒） |
| `result` | 必須 | §4 |
| `reason` | 必須（null可） | `not_run`・`error`・`timeout` のときは必須．実行しなかった・判定できなかった理由 |
| `log` | 必須（null可） | ログの `{path, sha256}`（実行ディレクトリ相対） |

## 4. 結果の値域と判定規則

値域は手作業規約（`evidence/README.md` §4.2）と同じ5値である．

| 値 | 使う場面 |
|---|---|
| `passed` | 記録したコミット・構成でコマンドを実行し，終了コード等の合否基準で成功を確認した |
| `failed` | 実行し，合否基準を満たさなかった |
| `not_run` | 実行していない（環境・権限・時間・依存の未完了・ランナー未割当など）．理由を `reason` に書く |
| `error` | 実行を試みたが，環境・ツール・手順の問題で判定できる結果を得られなかった |
| `timeout` | 制限時間内に終わらず判定できなかった |

規則（「検査」はどこで機械的に確かめるか．§5）:

| ID | 規則 | 検査 |
|---|---|---|
| R-RES-1 | `result` は上の5値のどれかで，それ以外の値（`skipped`，`ok` 等）を書かない | スキーマ |
| R-RES-2 | 全体の `result` が `passed` なら，全ての `commands[].result` が `passed` である．`not_run`・`error`・`timeout` が1つでもあれば全体を `passed` にしない | スキーマ |
| R-RES-3 | 全体の `result` は `commands` から一意に決まる: `failed` > `error` > `timeout` > `not_run` > `passed` の順で，最も優先度の高い値とする | 検査器 S-1 |
| R-RES-4 | `not_run` のコマンドは `exit_code: null` とし，`reason` を書く（実行したかのような終了コードを書かない） | スキーマ |
| R-RES-5 | `process` の `passed` は終了コードと開始・終了時刻を持ち，終了コードが `expected_exit_code`（既定0）と一致する | スキーマ（有無），検査器 S-2（一致） |
| R-RES-6 | `error`・`timeout` は `reason` を，`timeout` は `timeout_s` を持つ | スキーマ |
| R-RES-7 | 全体が `passed` でないときは `result_reason` に `passed` の範囲と理由を書く | スキーマ |
| R-RES-8 | CIのジョブが実行されていない（キュー待ち・ランナー未割当）場合は `not_run` である．ローカルで同じコマンドを実行した結果は `site: local` の別のレコードとし，CIの結果と混同しない | レビュー（`site` と `ci` の有無はスキーマ） |

## 5. 検査の方法

- **スキーマ検査**: `docs/schemas/evidence-v0.schema.json` による検証．必須項目・型・値域・R-RES-1，2，4〜7・§6の R-PRIV-1，3・§3.2 の組合せ規則（base/headの対，未コミット差分の記録）を含む．
- **意味検査**: JSON Schemaで書けない規則は `scripts/evidence/check_evidence.py` が検査する．スキーマ検査に通った後に実行する（絶対パスの検査 S-6 はスキーマ違反があっても実行する）．

| ID | 内容 |
|---|---|
| S-1 | R-RES-3（全体の結果の優先順位） |
| S-2 | R-RES-5（終了コードと `expected_exit_code` の一致） |
| S-3 | 開始 ≦ 終了．コマンドの時刻がレコードの開始〜終了の範囲内 |
| S-4 | `run_id` の日付が `started_at` の日付と一致する．`issue` があれば `run_id` が `<日付>-<小文字のキー>-` で始まる（`evidence/README.md` §3.1） |
| S-5 | `commands[].id` が一意 |
| S-6 | キーを含む全ての文字列に絶対パスがない（R-PRIV-1をオブジェクトのキーにも適用する） |
| S-7 | `--local-identity` 指定時，実行環境のユーザー名・ホスト名（3文字以上）が語として現れない（R-PRIV-2） |

```sh
# 検査（終了コード 0 = 合格，1 = 不合格，2 = 入力・スキーマの読み込み失敗）
python3 scripts/evidence/check_evidence.py <record.json>...
# 手元で書いたレコードは，ユーザー名・ホスト名も検査する
python3 scripts/evidence/check_evidence.py --local-identity <record.json>...
# 自己テスト（正例・負例）
python3 -m unittest discover -s scripts/evidence/tests -v
```

検査器は `jsonschema` パッケージを使う．版は `scripts/evidence/requirements.txt` に固定する（`OPS-01`）．CIは `.github/workflows/evidence-schema.yml` が同じコマンドを実行する．将来，Rustの実装（IR core，E11-03）がレコードを書き出すときも，同じスキーマと本節の規則で検査する．本検査器を置き換えるかはその時点で判断する．

## 6. 絶対パス・ユーザー名・ホスト名を含めない規則

| ID | 規則 | 検査 |
|---|---|---|
| R-PRIV-1 | 文字列に絶対パスを含めない．対象: 先頭・空白・`=`・引用符・括弧・`,`・`;`・`<`・`>`・`|` の直後の `/…`（`/dev/null` は除く），`~/`・`~user/`，Windowsのドライブ（`C:\`，`C:/`），UNC（`\\server`），`file:` URI．パスの項目（`path`・`cwd`・`supersedes`）はさらに，`..` を含まないリポジトリ相対パスに限る | スキーマ（全ての文字列の項目），検査器 S-6（キー） |
| R-PRIV-2 | OSのユーザー名・ホスト名を含めない．スキーマには `hostname`・`user` 等の欄がなく，未知の項目は拒否される．自由記述（`cmd`・`notes`・`version_output` 等）に現れる値はスキーマでは検出できない | 検査器 S-7（書き手の環境で `--local-identity`）．CI上では無効（ランナーの名前が一般語のことがあり誤検出するため） |
| R-PRIV-3 | メールアドレス，GitHubのトークン（`ghp_` 等，`github_pat_`），PEMの秘密鍵の見出しを含めない | スキーマ |
| R-PRIV-4 | ツールの出力（ログ・`version_output`）に上記が含まれる場合は保存前に `<repo>`・`<home>`・`<tmp>` 等へ置き換え，`redactions` に置き換えた種類を書く．置き換えで再現に必要な情報が失われる場合は `notes` に書く | レビュー |

- `log` が指すログファイル本体はJSONではないため，スキーマの検査対象ではない．ログの点検は `evidence/README.md` §5 の補助コマンドに従う．ツールが書き出すログの置き換えは，書き出す側（E14-01以降）の実装で行う．
- R-PRIV-1は字句の規則であり，全ての絶対パスの書き方を検出できる保証はない（例: 環境変数を展開した結果をそのまま書いた場合の `$HOME` は検出しない）．検出例・非検出例は `scripts/evidence/tests/cases.json` にある．
- 規則の文字列に絶対パスの例を含めるコマンド（例: `evidence/README.md` §5 の `grep '/Users/'`）は，そのまま `cmd` に書くと拒否される．その場合はコマンドを実行ディレクトリの `commands.sh` に置き，`cmd` を `sh commands.sh` とし，`inputs` に `commands.sh` のハッシュを書く．

## 7. 保存場所と命名

| 用途 | 場所 | ファイル名 |
|---|---|---|
| リポジトリに残す証跡（フェーズ報告・PRの根拠） | `evidence/<領域>/[<主題>/]<run_id>/`（`evidence/README.md` §2の階層） | `evidence.json`（1ディレクトリ1レコード） |
| ツールが実行のたびに書く証跡（コミットしない） | `cli` の出力先（E14-01で決める．例: `target/katadrive/evidence/`） | `<run_id>.evidence.json` |
| CIの成果物 | CIのアーティファクトとして保存（保存期間はE14-01・CIの各Issue） | `<run_id>.evidence.json` |

- `run_id` は `evidence/README.md` §3.1 と同じ `<YYYY-MM-DD>-<issueキーの小文字>-<短い説明>` とする．Issueに属さないツールの実行では，Issueキーの代わりにサブコマンド名を置く（例: `2026-12-07-impact-<短い説明>`）．同じ日に同じ内容を繰り返す場合は `-r2` 等を付ける．日付は `started_at` の日付（記録した時差での日付）とする（S-4）．
- レコード内のパスは，`inputs`・`outputs` のうちリポジトリのファイルはリポジトリ相対，実行ディレクトリ内のファイル（`logs/`・`raw/`・`out/`）はその実行ディレクトリ相対で書く．どちらの基準かは先頭のディレクトリで区別する（`logs/`・`raw/`・`out/` は実行ディレクトリ相対）．
- `evidence/` に置く実行ディレクトリは，手作業規約の `record.md` を必須とする（`evidence/README.md` §2）．ツールの実行ディレクトリでは，`record.md` には目的・手順・解釈など人が書く本文を置き，メタデータは `evidence.json` に置いて本文から参照する形を推奨する（§9.2）．`evidence/README.md` §2の記述を「`record.md` のメタデータブロックの代わりに `evidence.json` を置いてよい」に改める提案は，E00系のIssueで扱う（本Issueでは同書を変更しない）．
- 一度コミットしたレコードは書き換えない．誤りは新しい `run_id` のレコードを作り，`supersedes` で古いレコードを指す（手作業規約§1-5と同じ）．
- 10 MB を超えるログ・生データの扱いは手作業規約§6.1の仮定に従う．

## 8. スキーマの版管理

ADR-0007 決定5に従う．本形式に固有の取り決めは次のとおり．

1. 識別子は `schema: "katadrive.evidence"`，版は `schema_version`．初版は `0.1.0`．スキーマファイルは `docs/schemas/evidence-v0.schema.json`．`$id` は `urn:katadrive:schema:evidence:v0`．
2. 版0の間は `0.y` の変更を互換性のない変更として扱う．`evidence-v0.schema.json` は受け付ける版を `0.1.z` に固定しており，`0.2.0` のレコードを拒否する（負例 `unknown-schema-minor`）．
3. 互換性のない変更（`y` を上げる）: 必須項目の追加・削除・改名，値域の変更（結果の値を足す・減らす等），`null` 可から不可への変更，検査を厳しくする変更．このとき，同じファイル名（`-v0`）を更新し，`schema_version` の受け付ける版を新しい `0.y` に変える．版0の間は古い `0.y` を読む互換を持たない（読み手は拒否する．決定5-3）．`1.0.0` 以降は互換性のない変更で `evidence-v1.schema.json` を別名で追加し，古いファイルは削除しない．
4. 互換性のある変更（`z` を上げる）: 説明文の修正，検出漏れだった絶対パスの書き方の追加のうち既存の正しいレコードを拒否しないもの．任意項目の追加は，`additionalProperties: false` のため古い読み手が拒否するので，版0では互換性のない変更として扱う．
5. 変更は本Issueの後継（`evidence-v0` の所有者は `trace`．ADR-0007 決定1）が行い，本書の末尾に変更履歴（版・日付・理由・Issue）を書く．
6. レコードが参照する他の文書の版は，`inputs[].schema`・`schema_version` と `outputs[]` の同名項目に書く（決定5-5）．

### 変更履歴

| 版 | 日付 | Issue | 内容 |
|---|---|---|---|
| 0.1.0 | 2026-12-07 | E23-03 | 初版 |

## 9. 手作業の証跡規約（E00-04）との対応

### 9.1 項目の対応表

`evidence/README.md` §4 の `record.md` メタデータ（`record_format: katadrive-manual-evidence/v0`）の各キーと，`evidence-v0` の項目の対応．値域（結果の5値，`kind` の6種，`actor_type` の2種）は `evidence-v0` が上位集合であり，手作業の記録はそのまま写せる．

| `record.md` のキー | `evidence-v0` | 写し方・違い |
|---|---|---|
| `record_format` | `schema`，`schema_version` | `katadrive-manual-evidence/v0` → `katadrive.evidence` / `0.1.0` |
| （ディレクトリ名＝実行ID） | `run_id` | 同じ値．`record.md` にはキーがなく，ディレクトリ名が実行ID |
| `issue` | `issue` | 同じ．手作業規約では必須，`evidence-v0` では `null` 可（Issueに属さないツール実行のため） |
| `requirement_ids` | `requirement_ids` | カンマ区切り → 配列 |
| `kind` | `kind` | 同じ値（`evidence-v0` は5種を追加） |
| `actor_type` | `actor.type` | `human`・`ai` は同じ．`evidence-v0` は `tool` を追加 |
| `actor_role` | `actor.role` | 同じ（仮名） |
| `ai_model` | `actor.ai_model` | `none` → `null` |
| — | `producer` | 手作業は `null`．ツールが書いた場合だけ値を持つ |
| — | `site` | 手作業は `other`（手元のコマンド実行なら `local`）．CIの結果を引用する場合は `ci` と `ci`（手作業規約§4.2のURL・コミット・ジョブ名） |
| `started_at` / `finished_at` | `started_at` / `finished_at` | 同じ（時差つきISO 8601．`evidence-v0` は秒まで必須） |
| `source_commit` | `source.commit` | 同じ（40桁） |
| `base_commit` / `head_commit` | `source.base_commit` / `source.head_commit` | `none` → `null`．`evidence-v0` は片方だけを拒否する |
| `worktree_clean` | `source.worktree_clean` | 同じ．`false` の場合の patch のハッシュは，手作業規約では `inputs` に書き，`evidence-v0` では `source.worktree_patch` に書く |
| `config` | `config.id`，`config.path` | 構成ID または構成ファイルのパス（1つの値）→ IDとパスを分ける |
| `config_sha256` | `config.sha256` | `none` → `null`．`evidence-v0` はパスがあればハッシュを必須にする |
| `tools`（`--version` の出力の列） | `tools[].name`，`version`，`version_output` | 出力そのままは `version_output` へ．名前と版を分けて書く |
| `environment`（`<OS名と版>, <CPUアーキテクチャ>`） | `environment.os`，`arch`，`target` | 1行 → 3項目 |
| `inputs`（`<パス>  sha256:<64桁>`） | `inputs[]` の `{path, sha256}` | 外部資料（URL・確認日）は `{url, retrieved_on, sha256}`．手作業規約§4.3と同じ |
| `commands[].cmd` | `commands[].cmd` | 同じ．`evidence-v0` は `id`・`execution`・`cwd`・時刻を追加 |
| `commands[].exit_code` | `commands[].exit_code` | `none` → `null`．手作業の手順は `execution: manual` |
| `commands[].result` | `commands[].result` | 同じ5値 |
| `commands[].log` | `commands[].log` | パス → `{path, sha256}` |
| — | `commands[].reason`，`timeout_s`，`expected_exit_code` | 手作業規約では本文（「目的と前提」「結果」）に書く内容を項目にした |
| `outputs` | `outputs[]` | 同じ |
| `result` | `result` | 同じ値域と優先順位（手作業規約§4.2の `failed` > `error` > `timeout` > `not_run`） |
| （本文の「結果」） | `result_reason` | `passed` 以外のときの理由は `evidence-v0` では必須の項目 |
| `supersedes` | `supersedes` | 古い実行ディレクトリのパス → 古いレコードのファイルのパス．`none` → `null` |
| `notes` | `notes`，`redactions` | 置き換えた項目の種類（手作業規約§5）は `redactions` に書く |
| §5 絶対パス・個人情報の規則 | §6 R-PRIV-1〜4 | 同じ規則．`evidence-v0` では絶対パス・メール・トークンをスキーマで拒否する |
| §3 命名規則 | §7 | 同じ実行IDの規則．ツール実行ではIssueキーの代わりにサブコマンド名を許す |

写せない・写さない内容: `record.md` の本文（目的と前提・手順・結果・解釈・未確認事項）は `evidence-v0` に入れない．人の判断や推測を構造化された項目に押し込まず，`record.md` の本文として残す．

対応表の写しの例として，手作業の評価の記録を写したサンプルを `scripts/evidence/tests/fixtures/valid/v04-manual-review.json` に置いた（サンプルであり実際の記録ではない）．

### 9.2 二重管理の解消方針

`evidence/README.md` §8 は，手作業の `record.md` を残すかスキーマへ移行するかを本Issueで判断するとしている．判断:

1. **手作業の証跡は当面 `record.md` のまま残す．** 人が書く記録にJSONを強いると記入の負担が増え，本文（解釈・未確認事項）と分かれるため．項目と値域は §9.1 のとおり `evidence-v0` に写せるように揃えてあり，ずれは本表で管理する．
2. **ツールが出力する証跡は `evidence-v0` に限る．** ツールが `record.md` 形式を書き出すことはしない．
3. **正の定義**: 結果の値域と判定規則（§4），絶対パス等の規則（§6）は，本書と `evidence/README.md` で同じ内容である．食い違いを見つけた場合は，ツールの証跡には本書，手作業の証跡には `evidence/README.md` を適用し，E00系のIssueでどちらかを直す．
4. **今後の候補（未決）**: `record.md` のメタデータブロックを `evidence-v0` へ機械的に変換する検査器を作り，手作業の記録もスキーマで検査する．作るかは手作業の証跡が実際に増えた時点（M1以降）で判断する．

## 10. 生成物の来歴（E13-01）との関係

ADR-0007 決定1は，生成物の来歴を `evidence-v0` の部分集合とする．その候補（E13-01で確定する）:

- 使う項目: `schema`・`schema_version`，`producer`（生成器の名前・版），`source.commit`，`config`，`inputs`（グラフ文書のパス・SHA-256・`schema_version`），`outputs`（生成物のSHA-256）．
- 使わない項目: `started_at`・`finished_at`・`commands[].started_at` 等の時刻，`environment`，`actor`．生成物はバイト一致（`GEN-01`）が求められるため，実行ごとに変わる値を来歴ヘッダに入れない．時刻を含む完全なレコードは，別に `evidence-v0` として残す．
- この部分集合で来歴を表しきれるかは未確認である（`toolchain-dataflow.md` §11.2）．

## 11. 既存の形式との比較

ADR-0002 のF-24（来歴記録）は「形式は既存形式で表せるかを先に比較する」としている．代表的な2形式を確認した（確認日: 2026-12-07．いずれも仕様のページを読んで要点を確かめた）．

| 形式 | 確認した事実 | 本形式に採らなかった理由（判断） |
|---|---|---|
| SLSA Provenance v1（in-toto Statementの述語 `https://slsa.dev/provenance/v1`） | 述語は `buildDefinition`（`buildType`，`externalParameters`，`internalParameters`，`resolvedDependencies`）と `runDetails`（`builder`，`metadata` の `invocationId`・`startedOn`・`finishedOn`，`byproducts`）を持つ．テストの合否を表す専用の項目はない | ビルドの来歴を表す形式であり，テスト・検証・計測の結果と未実行の区別を表す項目がない．入力とビルダーの表し方は参考にした（`inputs` のハッシュ，`producer`） |
| in-toto attestation の test-result 述語（`https://in-toto.io/attestation/test-result/v0.1`） | `result` は `PASSED`・`WARNED`・`FAILED` の3値．`configuration`（必須），`url`，`passedTests`・`warnedTests`・`failedTests` を持つ | `not_run`・`error`・`timeout` を表す値がなく，未実行を成功・失敗と区別する規則（§4）を表せない |

- 推測: 署名・配布（§12）が必要になった場合は，`evidence-v0` の文書をin-toto Statementの述語として包む方法が候補になる（Statement は `subject` に対象のダイジェスト，`predicateType` にURIを持つ）．この方法は試していない．
- 本節は2形式だけの確認であり，他の形式（JUnit XML，CycloneDX等）との比較は行っていない．JUnit XMLは取り込み元として扱う（E23-04）．

## 12. 将来検討（Non-goal）: 署名・改ざん検知

本Issueでは証跡の署名・改ざん検知を扱わない．記録だけ残す:

- 現状の改ざんへの対策は，Gitの履歴（コミットしたレコードを書き換えない規則，§7）とハッシュによる入力・出力の結び付けに限られる．レコード自体の真正性（誰がどの環境で作ったか）は保証しない．
- 候補: in-toto Statement／DSSEによる署名（§11の推測），Gitの署名付きコミット，CIの来歴（SLSA）の併用．採否は，外部に証跡を渡す必要が生じた段階で別Issueで判断する．

## 13. 実装負担への対処（リスク: 項目が多すぎる）

- ツールが書き出す必須項目のうち，ほとんど（コミット，作業ツリーの状態，ツール版，入力・出力のハッシュ，時刻，終了コード）は実行時に機械的に取得できる．人が判断して書く必要があるのは `issue`・`requirement_ids`・`kind`・`result_reason`・`reason` である．
- 共通の取得処理（Gitの状態，ハッシュ，時刻，結果の集約 R-RES-3）はIR core（E11-03）に1か所だけ実装し，各機能が別々に実装しないことを想定する（仮定．E11-03で確かめる）．
- 項目が実際の利用で過剰と分かった場合は，版を上げて削る（§8）．

## 14. 未確認事項・仮定

- 未確認: 本形式で全てのツール（`graph`・`impact`・`generate`・`trace`，cargo test，Kani，MCU計測）の証跡を表しきれるか．ツールの実装（M3以降）で確かめる．特にMCU計測（E17系）の計測条件（クロック等）は `environment.target` と `config` だけで足りるか未確認である．
- 未確認: `links` の `id` の形式（E11-01で決まる）．
- 仮定: 検査器を `jsonschema`（Python）で実装することは当面の検査手段であり，Rustの実装（E11-03）と同じ結果になることは未確認．
- 仮定: R-PRIV-1の字句規則の誤検出（正当な文字列の拒否）は少ない．誤検出の例は `cases.json` の `positive_variants` で確かめた範囲に限る．
- 既知の制限: `scripts/evidence/requirements.txt` は版だけを固定し，配布物のハッシュ（`--require-hashes`）は固定していない．`rpds-py` は環境ごとのバイナリ配布物があり，ハッシュの一覧の作り方を決めていないため．
- 未確認: GitHub Actions上での検査の実行（2026-12-07時点でランナーが割り当てられず，ワークフローは実行されていない）．同じコマンドをローカルで実行した結果をPRに記録した．

## 15. 例

ツールが書き出すレコードの例（サンプル．実際の実行の記録ではなく，時刻とログのハッシュは仮の値）．この例は自己テスト（`test_example_in_architecture_doc_passes`）でスキーマと意味検査に通ることを確かめている．

```json
{
  "schema": "katadrive.evidence",
  "schema_version": "0.1.0",
  "run_id": "2026-12-07-e06-02-golden-oracle-doc-example",
  "issue": "E06-02",
  "requirement_ids": ["GEN-02", "EVD-01"],
  "kind": "test-run",
  "producer": {"name": "katadrive", "version": "0.0.0-sample", "command": "test"},
  "actor": {"type": "tool", "role": "katadrive test (sample)", "ai_model": null},
  "site": "local",
  "started_at": "2026-12-07T10:00:00+09:00",
  "finished_at": "2026-12-07T10:00:05+09:00",
  "source": {
    "commit": "2669ec4194515a79bc434e3d585273c56f2b208f",
    "base_commit": null,
    "head_commit": null,
    "worktree_clean": true,
    "worktree_patch": null
  },
  "config": {"id": "host-default", "path": "rust-toolchain.toml", "sha256": "91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74"},
  "tools": [{"name": "python3", "version": "3.14.2", "version_output": "Python 3.14.2"}],
  "environment": {"os": "macOS 26.5", "arch": "aarch64", "target": null},
  "inputs": [
    {"path": "docs/requirements/lighting-transitions.csv", "sha256": "7666a5ca47de69f0df0975ab55cb0ffa98ca47900a41db608481111a1edb90b1", "schema": null, "schema_version": null}
  ],
  "commands": [
    {
      "id": "golden-oracle",
      "execution": "process",
      "cmd": "python3 scripts/golden/check_golden.py",
      "cwd": ".",
      "started_at": "2026-12-07T10:00:00+09:00",
      "finished_at": "2026-12-07T10:00:05+09:00",
      "exit_code": 0,
      "result": "passed",
      "reason": null,
      "log": {"path": "logs/golden-oracle.txt", "sha256": "0000000000000000000000000000000000000000000000000000000000000001"}
    },
    {
      "id": "cargo-test",
      "execution": "process",
      "cmd": "cargo test --workspace",
      "cwd": ".",
      "started_at": null,
      "finished_at": null,
      "exit_code": null,
      "result": "not_run",
      "reason": "No Rust crate exists at this commit.",
      "log": null
    }
  ],
  "outputs": [],
  "result": "not_run",
  "result_reason": "golden-oracle passed; cargo-test was not run.",
  "supersedes": null
}
```

その他の正例は `scripts/evidence/tests/fixtures/valid/`，負例は `scripts/evidence/tests/cases.json` と `scripts/evidence/tests/fixtures/invalid/` にある．

## 参考

- 仕様書 `docs/katadrive_agent_spec_v0.2.md` §4（`EVD-01`，`OPS-01`），§10，§18.2
- [ADR-0007](../adr/0007-engineering-toolchain-architecture.md) 決定1・2・5，[`toolchain-dataflow.md`](toolchain-dataflow.md) §4，§7，§11.2
- [ADR-0002](../adr/0002-differentiation-and-reuse.md)（F-24）
- [`evidence/README.md`](../../evidence/README.md)（E00-04）
- JSON Schema Draft 2020-12 — https://json-schema.org/draft/2020-12/schema （スキーマの `$schema` に指定した識別子．メタスキーマへの適合は `jsonschema` 4.26.0 の `Draft202012Validator.check_schema` で確かめた．本Issueではこのページを開いていない）
- SLSA Provenance v1 — https://slsa.dev/spec/v1.0/provenance （確認日2026-12-07）
- in-toto attestation Statement v1 — https://github.com/in-toto/attestation/blob/main/spec/v1/statement.md （確認日2026-12-07）
- in-toto attestation test-result predicate — https://github.com/in-toto/attestation/blob/main/spec/predicates/test-result.md （確認日2026-12-07）
