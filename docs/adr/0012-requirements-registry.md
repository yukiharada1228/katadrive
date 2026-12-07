# ADR-0012: 要求レジストリの形式と安定IDの運用

## ステータス

提案

- 日付: 2026-12-07
- Issue: E23-01（#98）
- 要求ID: VFY-02，AG-05，ABS-01

## 文脈

- 事実: 仕様書v0.2§7は要求→設計→実装→テスト/証明→結果のリンクを機械可読な形で保存することを，`VFY-02` は要求IDとテスト・検証結果の紐付けをCIで検査し孤立したリンクを検出することを求める．採用ゲート `AG-05` は要求・テスト・成果物の追跡可能性を条件にする．
- 事実: 照明例題の要求は [`docs/requirements/lighting.md`](../requirements/lighting.md) §8の表（`<!-- requirements:begin -->`〜`<!-- requirements:end -->`）に22件あり，安定IDは「親要求ID（`docs/planning/requirements.json`）＋枝番．枝番は削除しても再利用しない」と定められている（E06-01）．表は人が読む文書の一部で，版・状態・変更の検出の仕組みは持たない．
- 事実: [ADR-0002](0002-differentiation-and-reuse.md)（E02-05）は「要求の記述形式・安定ID・コード内リンク記法・追跡レポートはStrictDoc（第一候補）またはSphinx-Needs（第二候補）を再利用する．最終決定はE23-01」とし，「StrictDocの形式・記法を採用できる」かの確認を本Issueに割り当てた．[ADR-0007](0007-engineering-toolchain-architecture.md)（E04-06）は要求文書を `requirements-v0` と呼び，`graph`（E11-04）がそれを読み，`trace` がリンク検査を行うと決めた．KataDriveが新しく定める形式は先頭に `schema`・`schema_version` を持つ（ADR-0007 決定4の1）．
- 事実（確認: 本Issueでの試用，2026-12-07）: StrictDoc 0.33.0（PyPI，Apache-2.0，Requires-Python >=3.10）を隔離したvenvに入れると，依存を含め90パッケージ（直接の依存34．fastapi，uvicorn，pandas，plotly，openpyxl，tree-sitterの各言語文法，robotframework，spdx-tools等）が入った．本ADRのレジストリ（22件）を独自文法（`[GRAMMAR]` で UID・STATUS・VERSION・PARENT_ID・STATEMENT・VERIFICATION・VERIFICATION_METHODS・SOURCE を定義）のSDocへ機械的に変換すると，`strictdoc export --formats json`，`--formats reqif-sdoc`，`--formats html` がいずれも成功し，JSON出力の22件のUID・本文・検証方法・版がレジストリと一致した（本文末尾の改行を除く）．UIDを重複させたSDocでは `strictdoc export` が「two nodes with the same UID exist in the same document」を出して終了コード1になった．手順と結果は本ADR末尾の「試用の記録」にある．
- 事実（確認: crates.io API，2026-12-07）: RustのYAMLライブラリとして広く使われた `serde_yaml` の最新版は `0.9.34+deprecated`（2024-03-25）であり，保守終了を版名で示している．
- 事実（確認: [`traceability-impact.md`](../research/landscape/traceability-impact.md) §3.1，§4，§8，確認日2026-12-07）: Sphinx-NeedsはMIT，OpenFastTrace（OFT）はGPL-3.0（Java），TRLCはGPL-3.0．OFTの仕様項目IDは「種別~名前~リビジョン」で，リビジョンを上げると既存のカバレッジリンクが無効になる．StrictDocのGit差分機能は実験的と記載されている．
- 事実（確認: TRLCのREADME，https://github.com/bmw-software-engineering/trlc ，2026-12-07．WebFetchの要約による）: TRLCは型宣言（`.rsl`）と要求レコードを書く独自の言語で，Pythonの参照実装とAPIを持つ．
- 未確認: SDoc文法の後方互換の方針．StrictDocのリリースノートで文法の非互換変更を明示した記載は，検索の要約からは見つからなかった（https://strictdoc.readthedocs.io/en/stable/strictdoc_04_release_notes.html ，2026-12-07．本文は取得できず検索要約のみ）．
- 推測: 要求の本文がレジストリと人向け文書の2か所にあると，片方だけが更新されて食い違う．食い違いを機械的に検出しない限り，「要求本文の変更をレビュー対象にする」ことはできない．

## 決定

### 決定1: 正本の形式は最小のYAML（`requirements-v0`）とし，StrictDocはレポート・ReqIFの経路として再利用する

- 要求レジストリの正本は `requirements/<文書ID>.yaml` に置く，KataDrive独自の最小のYAML形式 `requirements-v0` とする．スキーマは [`docs/schemas/requirements-v0.schema.json`](../schemas/requirements-v0.schema.json)（JSON Schema 2020-12）である．文書の先頭に `schema: katadrive.requirements` と `schema_version`（現在 `0.1.0`）を持つ．
- YAMLはJSONと同じデータモデルの範囲だけを使う．重複キー・アンカー・エイリアス・明示タグを禁じ，検査器が入力エラーにする．これによりJSONへの変換が一意に決まり，Rust側（E11-04の抽出器）はYAMLライブラリでもJSONへの変換結果でも読める．YAMLを選んだのは，コメントを書けることと，1要求が複数行に分かれて差分が読みやすいことによる．
- 各フィールドはStrictDocの独自文法の1フィールドへ1対1に写せるように定める（上の試用で確認）．要求追跡レポート（F-17）とReqIFの入出力（F-21）はStrictDocを再利用し，レジストリから変換したSDocを入力にする．変換器の作成と商用ALMとの往復の確認はE23-05で行う．
- コード内のリンク記法（F-20のうち実装・テストからのリンク）は本ADRでは決めない．StrictDocの `@relation` 記法を第一候補として残し，E23-02（実装リンクの検査）で決める．
- ADR-0002は要求の記述形式もStrictDocの再利用としていた．本ADRはそのうち「正本の保存形式」だけを独自の最小形式に変え，レポート・ReqIF・（候補として）リンク記法は再利用のまま残す．理由は下の表のとおりである．

候補ごとの採否:

| 候補 | 採否 | 理由 |
|---|---|---|
| 最小YAML/JSON（`requirements-v0`） | **採用**（正本） | (1) Rust側の抽出器・Pythonの検査器が既存の汎用ライブラリで読める．SDocの正本をRustで読むには独自パーサを書くか，パイプラインでStrictDocを毎回実行する必要があり，前者は独自言語処理系を作らない方針（ADR-0002のNG-05），後者は依存の増加に当たる．(2) CIの依存が小さい．検査に要るのはPyYAMLとjsonschema（推移的依存を含め7パッケージ，ハッシュ固定）で，StrictDocの90パッケージに比べて供給網の対象が小さい（`ABS-01` の「価値が確認できるまで足さない」をツール依存にも適用する）．(3) 版・本文ハッシュ・廃止の扱い・親IDの存在など，KataDrive固有の規則をスキーマと検査器で直接表せる．欠点: 既存ツールとの相互運用には変換が要る（E23-05のリスクとして残る） |
| StrictDoc（SDoc形式） | **正本としては不採用．レポート・ReqIFの経路として再利用** | 独自文法で必要な属性を全て表せ，JSON・ReqIF・HTMLへの出力とUID重複の検出を試用で確認した．正本にしない理由は上の(1)(2)と，SDoc文法の後方互換の方針を確認できなかったこと（未確認）．フィールドを1対1に写せるため，正本をSDocへ移す判断は後から取り消せる（仮定A-2） |
| Sphinx-Needs（rst/Markdownのneed，`needs.json`） | **不採用**（E23-05の相互運用先の候補） | 要求はSphinx文書の中に書かれ，機械可読な一覧（`needs.json`）を得るにはSphinxのビルドが要る．例題の要求は既にMarkdownの表にあり，Sphinx文書へ移す利点が本Issueの範囲では見当たらない（推測）．S-CORE等の採用企業向けの入力経路としてはE23-05で扱う |
| OpenFastTrace（タグ記法とリビジョン） | **ツールは不採用．リビジョンの考え方を採用** | ツールはGPL-3.0のJava実装で，`traceability-impact.md` §8の結論4により組み込まない．一方「意味が変わったらリビジョンを上げ，既存のリンクを要確認にする」方式は，本ADRの `version` と決定3の規則として取り入れる．リンク側で版を指定するかはE23-02で決める |
| TRLC（型付きの要求レコード言語） | **不採用** | GPL-3.0であり，同じ結論4により組み込まない．型付きのレコードという考え方はJSON Schemaで代替する．独自言語（`.rsl`）を正本の形式にすることは，独自言語処理系を持たない方針とも合わない |

### 決定2: 要求の属性

| 属性 | YAMLのキー | 内容 | StrictDocへの写像 |
|---|---|---|---|
| ID | `id` | 安定ID．`<親ID>.<枝番>`（例: `LGT-001.1`）．枝番は1から | `UID` |
| 親 | `parent` | `docs/planning/requirements.json` にある親要求ID | 独自フィールド `PARENT_ID` |
| 版 | `version` | 1から始まる整数．本文を変えるたびに1上げる | 独自フィールド `VERSION` |
| 状態 | `status` | `draft`（検討中）・`active`（有効）・`deprecated`（廃止） | `STATUS` |
| 本文 | `statement` | 要求文．人向け文書の表と同じ文字列 | `STATEMENT` |
| 本文の指紋 | `statement_sha256` | 本文（NFC正規化，UTF-8）のSHA-256 | （変換しない．検査用） |
| 検証方法 | `verification.text` | 人向け文書の「検証方法」列と同じ文字列．正はこちら | 独自フィールド `VERIFICATION` |
| 検証方法の分類 | `verification.methods` | `text` を固定語彙（`review`，`boundary-test`，`property-test`，`scenario-test`，`model-check`，`differential-test` 等13語）で分類したもの．E23-02の検査で使う | 独自フィールド `VERIFICATION_METHODS` |
| 文書位置 | `source.path`・`source.section`・`source.table` | 人向け文書のパス・節・表マーカー名 | 独自フィールド `SOURCE` |
| 廃止の情報 | `deprecated.reason`・`deprecated.issue`・`deprecated.superseded_by` | `status: deprecated` のときだけ必須．後継IDは任意 | （変換時に本文へ付記．E23-05） |

### 決定3: IDの安定性の規則

1. IDは全レジストリを通して一意とする．重複は検査器の S4 で失敗する．
2. IDは削除しない．廃止は `status: deprecated` と `deprecated` の記録で表し，エントリを墓標として残す．基準リビジョンにあったIDが消えると B1 で失敗する．
3. 廃止したIDは再利用しない．廃止済みのIDを `active`・`draft` に戻すと B2，廃止済みの本文を書き換えると B3 で失敗する．同じ内容を復活させる場合も新しい枝番を使い，`superseded_by` で結ぶ．
4. 新しいIDは `version: 1` から始める（B4）．枝番は親ごとに最大値の次を使う（推奨．検査はしない）．
5. 要求を別のレジストリファイルへ移してもIDは変えない．移動は要レビューの一覧に載る．
6. `status: active` の要求は人向け文書（`source.path` の `source.table`）の表に同じ本文・検証方法で載り，`draft`・`deprecated` は載らない．表にあってレジストリにないIDは失敗する（S8）．したがって人向け文書だけを編集した変更も検出される．

### 決定4: 要求の変更をレビュー対象にする仕組み

1. **本文の指紋（単独検査 S6）**: `statement` を変えると `statement_sha256` と一致しなくなり，検査が失敗する．変更者は版を上げて指紋を更新しなければ検査を通せない．本文の変更が「気付かれずに入る」ことを防ぐ．
2. **基準リビジョンとの比較（`--base`，B1〜B5）**: PRでは `origin/<ベースブランチ>`（PRのマージコミットとの比較），pushでは直前のコミットと比較する．本文の変更は版を基準の版+1にすること，本文を変えずに版だけを変えないことを強制する（B4）．
3. **要レビューの一覧（B5）**: 追加・本文の変更（版の前後）・状態の変更・検証方法の変更・文書位置や親の変更・ファイル移動を，要求IDごとにMarkdownで出力し，CIのジョブサマリー（`$GITHUB_STEP_SUMMARY`）に書き出す．
4. **レビューの記録**: 一覧に載った要求について，実装担当と別のレビュー担当が本文・版・検証方法・影響先の妥当性を判定し，PR本文の「Review findings」に記録する（AGENTS.md §4）．
5. **版とリンク**: 版が上がった要求へのリンク（実装・テスト・証跡）を要確認にする規則は，OFTのリビジョンの方式を参考にE23-02（リンク検査）とE23-05（suspect）で決める．
6. CODEOWNERSやブランチ保護で `requirements/` の変更に特定のレビュー担当の承認を必須にする設定は，リポジトリの権限設定に当たるため本ADRでは行わない．必要かどうかはオーナーが判断する．

### 決定5: 検査の実装と置き場所

- 検査器は [`scripts/registry/check_registry.py`](../../scripts/registry/check_registry.py)（Python）とし，CIは [`.github/workflows/requirements-registry.yml`](../../.github/workflows/requirements-registry.yml)（1ファイル1ジョブ）で実行する．依存は [`scripts/registry/requirements.txt`](../../scripts/registry/requirements.txt) で版とハッシュを固定する．
- これは計画段階の検査器であり，`trace`（Rust，E23-02以降）が同じ規則を引き継ぐまでの暫定の置き場所である．規則の正は本ADRで，検査器はその実装である．
- 終了コードは既存の検査器（`check_lighting_spec.py`）に合わせ，0＝合格，1＝不合格，2＝入力の読み込み失敗とする．

### 検討して却下した選択肢

| 選択肢 | 却下の理由 |
|---|---|
| 正本をStrictDocのSDocにする（ADR-0002の当初案） | 決定1の表．Rust側で読むための独自パーサかStrictDocの常時実行が要る．後から移せることは試用で確認した |
| 正本を `lighting.md` の表のままにし，レジストリを作らない | 版・状態・廃止・指紋を持てず，IDの再利用と本文の変更を機械的に検出できない |
| 正本をJSONにする | データモデルは同じだが，コメントを書けず，複数行の差分が読みにくい．YAMLの危険な機能（アンカー・タグ・重複キー）は検査で禁じる |
| 本文ハッシュだけで版を持たない | ハッシュは版の前後関係を表さず，リンク側で「どの版を検証したか」を示せない（OFTのリビジョンに相当するものがなくなる） |
| 検証方法の変更でも版を上げる | 版はリンクを要確認にする単位（決定4の5）であり，要求の意味が変わらない検証方法の変更で全リンクを無効にすると手戻りが大きい．検証方法の変更は版を上げずに要レビューの一覧に載せる |

## 影響

- 良い影響: 照明例題の22件の要求が版・状態・検証方法の分類つきで機械可読になり，`graph`（E11-04）と `trace`（E23-02）が読む入力が決まる．IDの重複・削除・再利用と，本文・検証方法の変更が，CIとローカルの同じコマンドで検出される．StrictDocへの変換経路を試用で確認したため，レポートとReqIFは自作しない方針（F-17，F-21）を保てる．
- 悪い影響: 要求本文が `lighting.md` とレジストリの2か所にあり，変更時に両方を編集する手間が増える（S8が一致を強制する）．独自形式のため，既存の要求管理ツールとの往復には変換器が要る（E23-05）．
- 後続Issueへの影響: E23-02（`verification.methods` と版を使ったリンク検査，コード内リンク記法の決定），E23-03（証跡レコードが要求IDと版を参照する），E23-05（SDoc・ReqIFへの変換器，商用ALMとの往復，suspect），E11-04（`requirements-v0` を読み Requirement ノードを作る．YAMLを直接読むかJSONへの変換を読むかの選択），E13系（要求対応表の生成時に `version` を表示するか），E06-04（Welcomeモード追加の変更タスクで要求を追加・変更する際の手順は決定3・4に従う）．
- ADR-0002・ADR-0007・`build-reuse-integrate.md`・`toolchain-dataflow.md` の「要求形式はStrictDoc形式を再利用」とする記述は，本ADRが承認された時点で「正本は `requirements-v0`，レポート・ReqIFはStrictDocを再利用」と読み替える．各文書の改訂はそれぞれの担当Issue（E00系）に委ね，本PRでは編集しない．

## 仮定

| ID | 仮定 | 確認方法 | 担当 |
|---|---|---|---|
| A-1 | `lighting.md` §8の表の本文・検証方法の文字列は，レジストリと完全に一致する形で保守できる（表の書式を変えない） | S8の検査を継続して実行する．表を生成物にする（レジストリから生成する）案は手作業の負担が問題になった時点で再検討する | E06系，E13系 |
| A-2 | `requirements-v0` の全フィールドはStrictDocの独自文法へ1対1に写せ，正本をSDocへ移す判断は後から取り消せる | 本ADRの試用（StrictDoc 0.33.0）で22件の往復を確認済み．将来のStrictDocの版で再確認する | E23-05 |
| A-3 | 検証方法の分類（`verification.methods`）は本文の検証方法の記述から一意に決まる | 分類は実装担当が付けたもので，別のレビュー担当の確認を要する．E23-02でリンク検査に使う際に過不足を見直す | E23-02 |
| A-4 | PRのCIでは `origin/<ベースブランチ>` との比較がPRの変更分だけを表す（actions/checkoutがPRのマージコミットを取得するため） | GitHub Actionsのランナーが割り当てられた時点で，ジョブサマリーの要レビュー一覧がPRの差分と一致することを確認する．ローカルでは `--base $(git merge-base origin/develop HEAD)` を使う | E23-01（ランナー割当後） |
| A-5 | YAMLをRustで読む場合に保守されたライブラリを選べる．選べなければ検査器がJSONを出力し，Rust側はJSONを読む | E11-04で比較する（`ABS-01`） | E11-04 |

## 試用の記録

実行環境: macOS（Darwin 25.5.0），Python 3.14（venv），StrictDoc 0.33.0，実行日2026-12-07．試用のファイルはリポジトリに含めない（変換器はE23-05の成果物とする）．

1. `python3 -m venv venv && venv/bin/pip install strictdoc` → strictdoc 0.33.0，90パッケージ．
2. `requirements/lighting.yaml` を独自文法のSDocへ変換（約20行の使い捨てスクリプト）．SDocのSHA-256: `71a7e4b60c2429645c0dfe83628be911410dbf5c979007da83ea2ded637c7481`．
3. `strictdoc export in --formats json --output-dir out` → 成功．`out/json/index.json`（SHA-256 `4acc552b0c767a1379be7e1d82bb28d6ed776543ca8d04d912daa74d2e2d132a`）の22ノードのUID・STATEMENT・VERIFICATION・VERSIONがレジストリと一致．
4. `strictdoc export in --formats reqif-sdoc --output-dir out2` → `out2/reqif/output.reqif` を生成（SHA-256 `69c4f162d786c426d707e1e752dbeabd386a1700b39ede8992d4f34511d04851`）．`--formats html` も成功．ReqIFを他ツールで読めるかは未確認（E23-05）．
5. UIDを1件重複させたSDocで `strictdoc export` → 終了コード1，「two nodes with the same UID exist in the same document」．

## 参考

- 仕様書: `docs/katadrive_agent_spec_v0.2.md` §2，§3，§4，§7，§20.3
- [ADR-0002](0002-differentiation-and-reuse.md)，[ADR-0007](0007-engineering-toolchain-architecture.md)，[`traceability-impact.md`](../research/landscape/traceability-impact.md)，[`build-reuse-integrate.md`](../research/build-reuse-integrate.md)，[`docs/requirements/lighting.md`](../requirements/lighting.md)
- StrictDoc 文書: https://strictdoc.readthedocs.io/ （確認日2026-12-07）
- StrictDoc PyPI（0.33.0，Apache-2.0）: https://pypi.org/project/strictdoc/ （確認日2026-12-07．pipのメタデータで確認）
- StrictDoc リリースノート: https://strictdoc.readthedocs.io/en/stable/strictdoc_04_release_notes.html （確認日2026-12-07．検索要約のみ）
- Sphinx-Needs: https://www.sphinx-needs.com/ ，https://github.com/useblocks/sphinx-needs （確認日2026-12-07．`traceability-impact.md` §11経由）
- OpenFastTrace 概念と用語（リビジョン）: https://github.com/itsallcode/openfasttrace/blob/main/doc/user_guide/introduction/concepts_and_terms.md （確認日2026-12-07．`traceability-impact.md` §11経由）
- BMW TRLC: https://github.com/bmw-software-engineering/trlc （確認日2026-12-07．WebFetchの要約）
- serde_yaml（crates.io）: https://crates.io/crates/serde_yaml （確認日2026-12-07．APIで最新版 `0.9.34+deprecated` を確認）
- JSON Schema 2020-12: https://json-schema.org/draft/2020-12/schema
