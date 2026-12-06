# KataDrive 主張ガイドライン

状態: 初版（2026-12-07）．対応Issue: E25-02（#70）．対象要求: `SAF-02`，`AUT-01`，`NG-06`．

本書は，KataDriveの公開文書で使ってよい表現と使ってはいけない表現を定める．根拠は仕様書 `docs/katadrive_agent_spec_v0.2.md` の§1（非目標），§6（互換性の証拠レベル），§7（機能安全），§8・§20.2（評価と工数目標の扱い），§20.3（最終的な採用判断）と，`docs/project-mission.md`「主張の範囲」である．規格の原文は引用しない．

機械的な検査は `scripts/check_claims/` が行う（第5章）．検査は語句の照合であり，文脈は理解しない．検査を通ったことは表現が正しいことを意味しない．最終的な判断はレビューで行う．

## 1. 適用範囲

対象は，KataDriveについて第三者が読む全ての文書である．

| 対象 | 例 | 機械的な検査 |
|---|---|---|
| README・リポジトリ直下の文書 | `README*`，`CHANGELOG*`，`RELEASE*`，`CONTRIBUTING*`，`SECURITY*` | CI（`claims-docs`） |
| `docs/` 配下の文書 | 仕様書，計画，調査，レビュー，ADR，安全文書 | CI（`claims-docs`） |
| リリースノート | `release-notes/**/*.md`，GitHub Releaseの本文 | CI（`claims-docs`，`claims-release`） |
| Issue・PRのテンプレートと本文 | `.github/ISSUE_TEMPLATE/**`，Issueのタイトルと本文 | CI（`claims-docs`，`claims-issues`） |
| 発表資料・論文・外部への回答 | スライド，ブログ | 対象外（レビューで本書を適用） |

コード中のコメントとコミットメッセージは検査の対象外とする．ただし本書の原則は適用する．

## 2. 基本原則

1. 証拠のない主張をしない．主張には，到達した証拠のレベル，条件，未検証事項を同じ文か直後に書く．
2. 「しない」「呼ばない」「範囲外」のような否定・禁止の文脈では，禁止表現を使ってよい（例: 「L0/L1をAUTOSAR準拠と呼ばない」）．
3. 第三者製品の事実（コンパイラの適格性評価など）は，製品名・範囲・出典URL・確認日を書き，本OSSの性質と混同しない．検査では例外マーカーで理由を残す（第6章）．
4. 目標と実績を区別する．目標・仮説には「探索目標」「仮説」と書き，実績には事前登録した実験の条件を書く．
5. 量産車への投入，実車の制御，安全認証は初期範囲外である（`NG-06`）．これらの達成を示唆する表現を使わない．
6. 迷ったら，弱い表現を選び，未確認と書く．

## 3. 分野別の基準

各分野で，禁止表現（証拠の有無にかかわらず本OSSについて使わない），条件つきで許される表現（条件を同じ文に書けば使える），推奨される表現を示す．右端は対応する検査規則のIDである．

### 3.1 AUTOSAR

仕様書§6は互換性の証拠レベルを次のように定める（要約）．

| レベル | 内容 |
|---|---|
| L0 | ホスト上のCハーネス |
| L1 | 自作のmock RTE |
| L2 | 実際のベンダーRTE生成コードとのビルド |
| L3 | 仮想ECUまたは対象ECUでの実行 |
| L4 | 利用企業による独立レビュー |

<!-- claims-allow-begin: 禁止表現と条件つき表現の一覧表であり，主張ではない -->
| 区分 | 表現 | 規則 |
|---|---|---|
| 禁止 | AUTOSAR準拠，AUTOSARに適合，AUTOSAR対応，AUTOSAR認証 | CLM-AUT-01 |
| 禁止 | AUTOSAR-compliant，AUTOSAR conformant，certified to AUTOSAR | CLM-AUT-02 |
| 条件つき | AUTOSAR互換，AUTOSAR-compatible（同じ文にL2〜L4の証拠レベルを併記した場合のみ） | CLM-AUT-03 |
<!-- claims-allow-end -->

- L0/L1の成果を「互換」と書かない．L0/L1で確認した範囲を具体的に書く．
- ライセンスやツールがなくL2以降に到達できない場合は「BLOCKED」と書き，入手条件を残す（`AUT-01`）．
- 「AUTOSAR互換性の証拠レベル」「AUTOSARへの対応付け」のように，主張でない名詞句は検査の対象外である．

推奨される表現:

- 「C shimは証拠レベルL1（自作mock RTE）でRunnable呼び出しと異常系を確認した．L2以降はベンダーRTEが未入手のためBLOCKED」
- 「対象Classic環境への導入要件としてRTE連携を扱う．産業用の互換性は未実証」

### 3.2 ASIL・機能安全・認証

<!-- claims-allow-begin: 禁止表現の一覧表であり，主張ではない -->
| 区分 | 表現 | 規則 |
|---|---|---|
| 禁止 | ASIL対応，ASIL D準拠，ASIL適合，ASIL取得，ASIL ready | CLM-ASIL-01 |
| 禁止 | ISO 26262準拠，IEC 61508認証，Automotive SPICE準拠，compliant with ISO 26262 | CLM-ASIL-02 |
| 禁止 | 安全性を保証，安全を担保，guarantees safety，is functionally safe | CLM-ASIL-03 |
| 禁止 | 認証取得済み，ツール認定済み，適格性評価済み，safety-certified，tool-qualified | CLM-ASIL-04 |
<!-- claims-allow-end -->

- ISO 26262等は「参照して適用範囲・前提を整理した」という事実の形で書く．準拠の判断は利用組織と審査の責任であり，本OSSはそれを代替しない（仕様書§7）．
- 独立した安全専門家の評価なしに，安全関連の用途に使えると示唆しない（`SAF-02`）．
- 第三者のツールチェーンが適格性評価を受けていても，本OSSや生成コードが認証されることにはならない（仕様書§7）．第三者製品について書くときは原則3に従う．
- ツール信頼性評価（tool qualification）の要否は，ライブラリや生成器の使い方に依存する（仕様書§7）．要否の整理は安全スコープの文書（E25-01）で行い，本書では「評価済み」と書かないことだけを定める．

推奨される表現:

- 「Kaniで有限イベント範囲（N=8）の遷移について不変条件の成立を確認した．範囲外は未検証．形式証明ではない部分はテストの成功として記録する」
- 「ISO 26262を参照し，適用範囲・前提・既知の制限を `safety/scope.md` に整理した．独立した安全専門家の評価は受けていない」

### 3.3 WCET・リアルタイム性

<!-- claims-allow-begin: 禁止表現と条件つき表現の一覧表であり，主張ではない -->
| 区分 | 表現 | 規則 |
|---|---|---|
| 禁止 | WCET保証，最悪実行時間を保証，リアルタイム性を保証，guaranteed WCET | CLM-WCET-01 |
| 条件つき | 「WCETは12µs」のような数値（同じ文に観測値・測定条件・上界のいずれかを明記した場合のみ） | CLM-WCET-02 |
<!-- claims-allow-end -->

- 観測最大値をWCETの上界と呼ばない（仕様書§8）．上界が得られない場合は「未取得」と書く．
- 測定条件として，ターゲット，クロック，コンパイラ，フラグ，入力集合，反復回数を記録する（仕様書§8）．

推奨される表現:

- 「ステップ関数の観測最大値は12.3µs（測定条件は `bench/conditions.md`）．WCETの上界は未取得」

### 3.4 量産利用

<!-- claims-allow-begin: 禁止表現の一覧表であり，主張ではない -->
| 区分 | 表現 | 規則 |
|---|---|---|
| 禁止 | 量産利用可，量産品質，量産レベル，production-ready，production-grade | CLM-PRD-01 |
| 禁止 | 実車で検証済み，量産車に搭載済み，OEMで採用済み，deployed in production vehicles | CLM-PRD-02 |
<!-- claims-allow-end -->

- 対象は研究開発・仮想ECU・非安全クリティカルな機能である（`docs/project-mission.md`）．
- 企業での試用や共同検証があっても，相手の承認と範囲の記述なしに書かない．

推奨される表現:

- 「研究開発・仮想ECU向けの研究用MVPである．量産車への投入と実車の制御は範囲外」

### 3.5 工数削減率

<!-- claims-allow-begin: 禁止表現と条件つき表現の一覧表であり，主張ではない -->
| 区分 | 表現 | 規則 |
|---|---|---|
| 条件つき | 「工数を30%削減」「50%短縮」「reduces effort by 35%」（同じ文に探索目標・仮説，または事前登録・ケーススタディを明記した場合のみ） | CLM-EFF-01 |
| 条件つき | 「3倍速」「工数を大幅に削減」「dramatically reduces」（同上） | CLM-EFF-02 |
<!-- claims-allow-end -->

- 仕様書§8の20%は探索目標であり，実績ではない（仕様書§20.2）．未実測の値を宣伝しない．
- 小規模なケーススタディの結果を業界全体へ一般化しない（仕様書§20.2）．実施者の数と課題数を書く．
- 条件の語を書けば検査は通るが，内容が事実と合っているかはレビューで確かめる．

推奨される表現:

- 「Bに対する変更・検証工数の中央値で20%以上の削減を探索目標とする」
- 「事前登録した小規模ケーススタディ（実施者3名，課題6件）で，変更工数の中央値が18%減少した．一般化はしない」（数値は書式の例であり，実測値ではない）

## 4. 推奨される表現の要約

| 書きたいこと | 書き方 |
|---|---|
| AUTOSAR環境との関係 | 到達した証拠レベル（L0〜L4）と未到達のレベル，BLOCKEDの理由 |
| 安全性 | 適用範囲，前提，確認した性質と手段，既知の制限，未検証事項 |
| 実行時間 | 観測最大値と測定条件．上界は手法とともに，なければ未取得 |
| 用途 | 研究開発・仮想ECU・非安全クリティカルな機能．量産は範囲外 |
| 効果 | 目標なら探索目標・仮説．実測なら事前登録の条件と規模，一般化しない旨 |

## 5. 機械的な検査

### 5.1 使い方

```sh
python3 scripts/check_claims/check_claims.py                  # 既定の対象（第1章の表）を検査
python3 scripts/check_claims/check_claims.py docs/foo.md      # 指定したファイルを検査
gh issue view 70 --json body -q .body | python3 scripts/check_claims/check_claims.py - --label '#70'
python3 scripts/check_claims/check_claims.py --gh-issues OWNER/REPO   # 全Issueのタイトルと本文
python3 scripts/check_claims/check_claims.py --show-exempt    # 免除した検出も表示
python3 scripts/check_claims/check_claims.py --list-rules     # 規則一覧
python3 -m unittest discover -s scripts/check_claims/tests -v # 自己テスト（負例・正例）
```

終了コードは，0 = 違反なし，1 = 違反あり，2 = 規則ファイル・例外マーカー・引数の誤りである．Python 3.9以降の標準ライブラリだけを使う．

### 5.2 判定の方法

1. 各行を `rules.json` の正規表現で照合する（大文字小文字を区別しない）．AUTOSARの規則（`CLM-AUT-01`〜`03`）は，「AUTOSAR Classic準拠」「AUTOSAR R22-11に準拠」のように，AUTOSARと述語の間にプラットフォーム名・版・英数字の語・「の規格」「の仕様」「の標準」（合わせて4語まで）を挟む書き方にも一致する．<!-- claims-allow: CLM-AUT-01 理由: 検査器が一致する書き方の例であり，主張ではない -->
2. 一致した箇所を含む文（句点「．」「。」，終止符，改行で区切る）を取り出す．
3. 次のいずれかに当たれば免除し，当たらなければ違反とする．
   - 例外ブロックの中，または一致した規則IDの行マーカーがある（第6章）
   - `exceptions.json` の例外に一致する
   - 条件つきの規則で，同じ文に条件の語がある
   - 同じ文の一致箇所より後に否定・禁止の語（「しない」「呼ばない」「せず」「ではない」「誤り」「未達」「範囲外」等，`rules.json` の `negation_cues_after`）がある．日本語の否定は述語の後に来るため，一致箇所より前にある語では免除しない（例: 「設定せずにAUTOSAR準拠を実現する．」は違反）<!-- claims-allow: CLM-AUT-01 理由: 検査器が違反とする文の例であり，主張ではない -->
   - 同じ文のどこかに，位置を問わない否定・禁止の語（「非目標」「NG例」，表の区分「| 禁止 |」「禁止:」，英語の「not」「never」「without」等，`rules.json` の `negation_cues`）がある
   - 見出しが否定・禁止を表す節（「Non-goals」「非目標」「禁止」等，`rules.json` の `negation_headings`）の中にある．節は同じか上位の見出しで終わる．コードブロック中の `#` は見出しとみなさない

### 5.3 規則の一覧

| 規則 | 分野 | 種類 | 内容 |
|---|---|---|---|
| CLM-AUT-01 | AUTOSAR | 禁止 | AUTOSARへの準拠・適合・対応・認証 |
| CLM-AUT-02 | AUTOSAR | 禁止 | 英語での準拠・適合の主張 |
| CLM-AUT-03 | AUTOSAR | 条件つき | 互換（L2〜L4の併記が必要） |
| CLM-ASIL-01 | ASIL・機能安全・認証 | 禁止 | ASILへの対応・適合・適格・取得 |
| CLM-ASIL-02 | ASIL・機能安全・認証 | 禁止 | 機能安全・セキュリティ・プロセス規格への準拠・認証 |
| CLM-ASIL-03 | ASIL・機能安全・認証 | 禁止 | 安全性の保証 |
| CLM-ASIL-04 | ASIL・機能安全・認証 | 禁止 | 認証・ツール適格性評価の取得 |
| CLM-WCET-01 | WCET・リアルタイム性 | 禁止 | WCET・リアルタイム性の保証 |
| CLM-WCET-02 | WCET・リアルタイム性 | 条件つき | WCETの数値（観測値・条件・上界の明記が必要） |
| CLM-PRD-01 | 量産利用 | 禁止 | 量産での利用可能性・品質 |
| CLM-PRD-02 | 量産利用 | 禁止 | 実車・量産車・企業での採用実績 |
| CLM-EFF-01 | 工数削減率 | 条件つき | 削減率（目標・仮説・事前登録の明記が必要） |
| CLM-EFF-02 | 工数削減率 | 条件つき | 倍率・「大幅削減」 |

規則を追加・変更するときは，`scripts/check_claims/tests/cases.json` に負例と正例を加え，本表を更新する．自己テストは，全規則に負例があること，本書に全規則IDがあること，5分野の節があることを確かめる．

### 5.4 CI

ジョブごとに別のワークフローとする．外部アクションはコミットSHAで固定する．

| ワークフロー | 契機 | 内容 |
|---|---|---|
| `.github/workflows/claims-docs.yml` | push（main，develop），pull_request | 既定の対象を検査し，違反があれば失敗する |
| `.github/workflows/claims-selftest.yml` | push（main，develop），pull_request | 自己テストを実行し，負例の文書で検査器が失敗することを確かめる |
| `.github/workflows/claims-issues.yml` | Issueの作成・編集 | Issueのタイトルと本文を検査する |
| `.github/workflows/claims-release.yml` | Releaseの作成・編集 | リリースノートの本文を検査する |

## 6. 例外の申請方法

禁止表現を主張でない目的で書く必要がある場合は，次の順に方法を選ぶ．どの方法も理由を必須とし，追加はPRのレビューで承認を得る．レビュー担当は理由が妥当か，本OSSの主張になっていないかを確かめる．

| 場面 | 方法 |
|---|---|
| 否定文・禁止の文脈 | 申請不要．同じ文の一致箇所より後に否定・禁止の語があるか（位置を問わない語は§5.2），「Non-goals」「非目標」等の節の中にあれば自動で免除される．語が別の文にある場合は文を書き換えるか行マーカーを使う |
| 第三者製品の事実，批判的な引用 | 行マーカー `<!-- claims-allow: 規則ID[,規則ID] 理由: … -->` を該当行に書く．単独の行に書いた場合は次の空でない行に適用される．指定した規則IDだけを免除する |
| 禁止表現の一覧表（本書など） | ブロック `<!-- claims-allow-begin: 理由 -->` 〜 `<!-- claims-allow-end -->` で囲む．中の全規則を免除する．範囲は最小にする |
| マーカーを書き込めない文書（仕様書の正本，`plan.py` の生成文書，マニフェストから生成されるIssue本文） | `scripts/check_claims/exceptions.json` に path（Issueは `OWNER/REPO#番号`），規則ID，該当行に含まれる文字列，理由を登録する |

- 表の行に行マーカーを書くときは，表が崩れないよう最後のセルの中（閉じる `|` の前）に書く．
- 理由のないマーカー，未知の規則ID，閉じていないブロックは検査の誤り（終了コード2）になる．
- 使われなくなった `exceptions.json` の例外は警告として表示される．削除する．
- Issueの本文は `docs/planning/issue-manifest.json` から生成される．Issue本文の違反は，マニフェスト側で文を直すか，否定・条件の語を同じ文に入れて直す．

## 7. 限界

- 誤検知: 否定・条件の語が別の文にある場合，表の行のように文の区切りがない場合，第三者製品を説明する場合に違反と判定される．例外の申請で対応する．
- すり抜け: 語句を変えた主張（言い換え，表記ゆれ，画像内の文字），否定の語が同じ文にあるだけで実際には主張している文，規則にない新しい表現は検出できない．文脈の理解は行わない（本Issueの非目標）．否定の語の扱いによるすり抜けの例を次に示す．
  - 一致箇所より後の否定の語が別の述語にかかる文．例: 「AUTOSAR準拠を実現し，追加の設定はしない．」（「しない」で免除される）
  - 二重否定．例: 「…に準拠しない部分はない」
  - 位置を問わない語（`negation_cues`）が別の意味で使われる文．英語の「not」「without」が主張と無関係に現れる文（例: 「Works without configuration and is AUTOSAR-compliant.」），「禁止:」の形で始まる行の後半に書いた主張
  - 「せず」「誤り」「未達」のように意味の広い語は，一致箇所より後にあるときだけ免除する．「設定せずにAUTOSAR準拠を実現する．」「既存の誤りを修正し，AUTOSAR準拠を達成した．」「未達だった課題を解決し，ISO 26262に準拠した．」は違反として検出する（自己テストの負例）<!-- claims-allow: CLM-AUT-01,CLM-ASIL-02 理由: 検査器が違反とする文の例であり，主張ではない -->
- AUTOSARと述語の間に「規格」「仕様」「標準」以外の日本語を挟む書き方（例: 「AUTOSARが定めるインタフェースに準拠」）や，5語以上の英数字を挟む書き方は一致しない．
- したがって，公開前のレビューでは本書を直接適用する．検出漏れを見つけたら，負例を `cases.json` に加えて規則を改める．

## 8. 既存文書への適用結果（2026-12-07）

本書の初版と同時に，既存の公開文書（README・`docs/`）に検査を適用した．リポジトリにREADMEはまだない．結果と対応は次のとおり．

<!-- claims-allow-begin: 検出した表現の記録であり，主張ではない -->
| 文書 | 検出 | 対応 |
|---|---|---|
| `docs/katadrive_agent_spec_v0.2.md` | 「AUTOSAR対応は…という意味ではなく」，否定文の禁止表現多数 | 否定の語（「ではなく」等）で免除．Ferroceneの参照行は第三者製品の記述として `exceptions.json` に登録（仕様書の正本は編集しない） |
| `docs/project-mission.md` | 「使わない表現」の表 | 例外ブロックで囲み，本書への参照を追記 |
| `docs/research/competitive-landscape.md` | 第三者製品の「ASIL D適格」「適格性評価済み」 | 行マーカー（第三者製品の公開情報） |
| `docs/research/industrial-requirements.md` | 第三者製品の「適格性評価済み」「認証済み」「ASIL D適格」，「AUTOSAR対応」の定義文 | 行マーカー（第三者製品），定義文は否定の語で免除 |
| `docs/reviews/spec-v0.2-critical-review.md` | 仕様書の探索目標「20%削減」の批判的な引用 | 行マーカー（批判的な引用） |
| `docs/evaluation-plan.md`，`docs/risk-register.md`，`docs/requirements.md` | 否定文・探索目標の文 | 否定・条件の語で免除 |
<!-- claims-allow-end -->

数え方: 本PRの検査器（`rules.json`・`check_claims.py`）を，例外マーカーを追加する前の `docs/`（develop の 3d6cf71，12文書．本書は含まない）に既定の対象として適用すると，違反は12件（`exceptions.json` を無効にした場合）である．`exceptions.json` を有効にすると，仕様書のFerrocene参照行の1件が免除され11件になる．内訳は `docs/project-mission.md` 4件，`docs/research/industrial-requirements.md` 4件，`docs/research/competitive-landscape.md` 2件，`docs/reviews/spec-v0.2-critical-review.md` 1件，`docs/katadrive_agent_spec_v0.2.md` 1件である．

適用後の結果は違反0件である．

GitHub Issue（186件，2026-12-07時点）のタイトルと本文にも `--gh-issues` で適用した．Non-goals節の箇条書き（禁止表現を「〜の主張」の形で挙げたもの）は見出しの文脈で免除される．E18-01（#137）のBackgroundにある「AUTOSAR対応」の引用は，避けるべき表現の説明であるため `exceptions.json` に登録した．適用後の違反は0件である．実行したコマンドと出力はPR（E25-02）に記録する．

`claims-issues` と `claims-release` は既定ブランチ（develop）にあるワークフローとして動作するため，本書を含む変更がdevelopへ取り込まれるまでは動作しない．

## 9. 参照

- `docs/katadrive_agent_spec_v0.2.md` §1，§6，§7，§8，§20.2，§20.3
- `docs/project-mission.md`「主張の範囲」
- `docs/requirements.md`（`SAF-02`，`AUT-01`，`NG-06`）
- `docs/risk-register.md`（R-06 安全性の過大な主張）
