# 既存要求管理ツールとの相互運用の調査とPoC

状態: 調査結果（2026-12-07）．Issue E23-05（#114）の成果物．要求ID: `AG-05`（要求・テスト・成果物を追跡可能），`AG-01`（既存ビルドへの追加が小さい），`GOV-02`（段階的採用の各段階で既存手法へ戻せること，導入と撤去の費用を記録）．

前提文書: [ADR-0012](../adr/0012-requirements-registry.md)（要求レジストリ `requirements-v0` の形式と安定ID．E23-01），[`traceability-impact.md`](landscape/traceability-impact.md)（要求追跡ツールの調査．E02-03）．仕様書 `docs/katadrive_agent_spec_v0.2.md` §2，§11．

PoCのコードは実験扱いであり，[`spikes/e23-05-requirements-interop/`](../../spikes/e23-05-requirements-interop/README.md) に置いた．実行記録は [`evidence/experiments/requirements-interop/2026-12-07-e23-05-reqif-roundtrip/`](../../evidence/experiments/requirements-interop/2026-12-07-e23-05-reqif-roundtrip/record.md) にある．

## 0. 結論の要約

1. 候補形式としてReqIF，Sphinx-Needsの `needs.json`，CSV（表計算形式を含む）の3つを調べた（§3）．ReqIFは要求管理ツール間の交換を目的とした形式で，商用ALMの多くが入出力の機能を持つと案内している（ベンダー文書・検索要約）．`needs.json` はSphinx-Needsの交換形式で，形式の規約を持つ標準ライブラリだけの読み取りライブラリが公開されている（確認: ソース）．CSVには要求の交換形式としての共通の規約がない．
2. ReqIFで往復のPoCを行った（§5）．照明例題の22件をStrictDoc 0.33.0でReqIFへ出し，StrictDocで取り込み直すと，写像した要求の属性はすべて一致した．一方で，次の欠落・変形を観測した（§6に一覧）．
   - StrictDocの既定のReqIF出力（STRING型）は，日本語などの非ASCII文字と改行を `\uXXXX`・`\n` というエスケープ文字列で書く．汎用のXMLリーダはこれを元の文字に戻さない（照明例題22件の本文がすべて不一致）．
   - StrictDocは，他のツールが出したUTF-8のReqIFを取り込むと非ASCII文字を文字化けさせる（汎用ライタで代用した入力で22件すべて）．ASCIIの `\u0041` のような文字列も別の文字に変わる．
   - 値の末尾の空白が消える．KataDriveの本文指紋（ADR-0012のS6）はこれを検出した．
   - 文書の属性（`document.id` 等）・スキーマ版・YAMLのコメントは，写像に置き場所がなく失われる．
3. 正本が外部ツールにある場合，KataDriveは外部の要求を**読み取り専用のスナップショット**として取り込み，外部へ書き戻さない方針を推奨する（§4）．IDは外部のIDをそのまま使い，版は外部の版属性があればそれを，なければ本文指紋から導く．
4. 推奨（§8）: 現時点ではどの形式も正式対応（サポート対象として保守する機能）にしない．正式対応の第一候補は **ReqIFの片方向の取込**，第二候補は **`needs.json` の取込** とし，それぞれ §8 の条件（実在のツールが出力した見本での確認，文字コードの問題の解消，採用先の要望）を満たした時点で後続Issueで実装する．ReqIFの出力（KataDriveからALMへ）とCSVは正式対応しない．

## 1. 読み方（根拠の区分）

[`traceability-impact.md`](landscape/traceability-impact.md) §1の区分に従う．

| 区分 | 意味 |
|---|---|
| 確認（一次文書） | 2026-12-07に公式文書・規格団体の文書の本文を読んで確かめた |
| 確認（ソース） | 2026-12-07にソースコード（インストールしたパッケージ，または公式リポジトリの既定ブランチ）を読んで確かめた |
| 確認（PoC） | 2026-12-07にローカルで実行して確かめた．手順と出力は実行記録にある |
| 確認（検索要約） | 検索結果の要約のみに基づく．一次文書の全文は読んでいない |
| ベンダー文書 | 製品提供者の文書．第三者による裏付けは確認していない |
| 推測 | 確認した事実からの推論．検証していない |
| 未確認 | 確認できなかった，または調べていない |

## 2. 背景と問い

- 事実（Issue E23-05のBackground）: 採用企業は既に要求管理ツール（商用ALMやSphinx-Needs等）を運用しており，KataDriveが要求の正本を奪う設計では導入されない．
- 事実（ADR-0012）: KataDriveの要求レジストリの正本は `requirements/<文書ID>.yaml`（`requirements-v0`）であり，レポートとReqIFの入出力はStrictDocを再利用する方針である．変換器の作成と既存ツールとの往復の確認は本Issueに割り当てられている．
- 問い: (a) 既存ツールを正本としたまま，KataDriveのグラフ・影響分析に要求を渡す経路はどの形式で作れるか．(b) その経路で何が失われるか．(c) どの形式を正式に扱うべきか，その条件は何か．
- 範囲外（Non-goal）: 商用ALMとの直接連携（API・プラグイン）．公開された交換形式の経由に限る．商用ALMは試用していない．

## 3. 候補形式の調査

### 3.1 ReqIF（Requirements Interchange Format）

- 事実（確認: 一次文書．ReqIF Implementor ForumのImplementation Guide v1.10，2024-01-26）: ReqIFはOMGの規格（同文書はReqIF 1.2を参照）で，要求管理ツール間の交換に使うXML形式である．同文書は規格が意図的に扱わない実装上の問題（文字コード，システム属性の名前，再取込，削除の扱い等）への非規範の推奨をまとめている．本書は規格本文を入手・閲読していない．
- 事実（同文書 2.3）: 出力するツールはUTF-8を使い，特殊文字はUTF-8の文字そのものか数値文字参照（例 `&#228;`）で表すことが推奨されている．
- 事実（同文書 2.4）: 主要ツールのシステム属性をReqIFの属性名へ写す命名規約がある．例: 識別子 → `ReqIF.ForeignID`（STRING），本文 → `ReqIF.Text`（XHTML），見出し → `ReqIF.ChapterName`（XHTML），版 → `ReqIF.ForeignRevision`（STRING），作成者 → `ReqIF.ForeignCreatedBy`．規約は非規範であり，他のツールがこの規約どおりに出力すると前提にはできない，と同文書自身が書いている．
- 事実（同文書 2.14〜2.16）: 1つの仕様に複数の型（SpecObjectType）がある場合の統合と復元，値がない属性の扱い（既定値または未設定），再取込で要求が消えていた場合に「削除済み」として印を付けることが推奨されている．
- 事実（確認: PoC）: OMGが公開しているXSD（`https://www.omg.org/spec/ReqIF/20110401/reqif.xsd` と依存XSD 23件）で，StrictDocと汎用ライタの出力8件はすべて妥当だった．負例は不適合になった．XSDはリポジトリに置いていない．
- 事実（確認: ソース．StrictDoc 0.33.0）: StrictDocのReqIF入出力は `reqif-sdoc`（出力）と `strictdoc convert`（取込．入力形式は `excel`，`reqif-sdoc`，`reqifz-sdoc`）で提供される．出力では独自の属性（SDoc文法のフィールド名）をそのまま属性名に使い，UIDは `ReqIF.ForeignID`，STATEMENTは `ReqIF.Text` に写す．複数行の値は既定でSTRING型，`--reqif-multiline-is-xhtml` でXHTML型になる．
- ベンダー文書・検索要約（2026-12-07）: codebeamerは，往復（ある案件から出力し，別の案件で取り込み，再取込する）の際に `ReqIF.ForeignID` が出力ファイル間で同じである必要があると説明している．DOORS（クラシック）とcodebeamer，Polarionの間で識別子の型（整数・文字列）が異なるという利用者の報告があった．Polarionの出力したReqIFで同じIDENTIFIERを持つSPEC-OBJECTが複数あり，DOORS Nextが取込を拒否したというIBMのサポート文書があった．いずれも本書では確認していない．
- 推測: ReqIFは形式（XSD）としては安定しているが，属性名・型・本文の表現（STRING/XHTML）・文字の表し方はツールごとに異なる．したがって「ReqIFに対応する」とは，特定のツールが出す特定の属性セットに対応することであり，ツールごとの写像の設定が要る．

### 3.2 Sphinx-Needs の `needs.json`

- 事実（確認: 一次文書．Sphinx-Needs文書 Builders，needimport）: `needs` ビルダーが出力する `needs.json`（形式1，既定）は，最上位に `created`，`current_version`，`project`，`versions` を持つ．`versions` は文書の版ごとに `needs_schema`（1件のneedの構造を表すJSON Schema），`needs`（IDをキーにしたneedの一覧）等を持つ．版を上げて出力すると，前の版の内容を同じファイル内に残せる．実験的な形式 `2a2` もある．
- 事実（同上）: `needimport` 指令で他の文書の `needs.json` を取り込める．版の指定がなければ `current_version` を使う．`id_prefix` または `namespace`（9.4.0以降）でIDに接頭辞を付けられる．
- 事実（確認: ソース．`useblocks/sphinx-needs` モノレポの `packages/ub-needs-exchange`，既定ブランチ `5821d64aeb46`）: `needs.json` の読み方を定める規範の文書（`design/exchange-contract.md`）と適合性のテスト集を持つ，標準ライブラリだけで動く読み取りライブラリ `ub-needs-exchange` がある（MIT．PyPIの最新版1.3.1，Python 3.11以上）．どのフィールドを使うか，どのIDを受け入れるかは利用側が決める，と同READMEは書いている．
- 事実（確認: ソース．同モノレポ `packages/sphinx-needs/src/sphinx_needs/config.py`）: needのIDの既定の検査は正規表現 `^[A-Z0-9_]{5,}` であり，既定ではハイフン・ドットを含むKataDriveのID（例 `LGT-001.1`）は通らない．設定（`needs_id_regex`）で変えられる．
- 事実（確認: GitHub API）: sphinx-needsの最新リリースは `sphinx-needs-v9.4.0`（2026-12-07）．
- 未確認: needの版（KataDriveの `version` に当たるもの）を表す標準のフィールド．文書の版（`versions`）はプロジェクト全体の版であり，need単位の版ではない．設定文書にneedの「fingerprint」に値が入るフィールドの記述があったが（検索に使ったWebFetchの要約），内容は確かめていない．
- 推測: `needs.json` はSphinxのビルドの出力であり，正本はrst/Markdown文書の中のneedである．したがってSphinx-Needsを使う採用企業から要求を受け取る場合，KataDriveは `needs.json` を読むだけでよく，書き戻しは不要である．S-CORE（`traceability-impact.md` §4.2）のようにSphinx-Needsで要求を管理する案件では入口として有用である．

### 3.3 CSV（表計算形式を含む）

- 事実（確認: ソース．StrictDoc 0.33.0）: StrictDocはCSVの入出力を持たない．Excel（`excel`）の出力と取込は持つ．
- ベンダー文書・検索要約（2026-12-07）: DOORS NextはCSV・XLS・XLSXでの取込と出力を提供し，往復の取込・出力もできると案内している．再取込で更新する際は出力したファイルの書式（メタデータ行）を保つ必要がある，取込でリンクは削除されない，必須の列がないと重複した成果物ができた，表は再現できない，という利用者・サポートの記述が検索要約にあった（個々の記述と出典ページの対応は確かめていない）．Polarion・codebeamerのCSV/Excelの扱いは今回の検索では確かめていない．
- 推測: CSVには列名・型・改行・文字コード・区切り文字・階層の表し方の共通の規約がなく，ツールごとに異なる．ID・本文・状態のような平坦な属性は渡せるが，リスト（検証方法の分類，後継ID）や入れ子（`source`，`deprecated`）は独自の約束で平坦化するしかない．ツール間の交換形式としての利点はReqIFに比べて小さい．

### 3.4 比較

| 観点 | ReqIF | `needs.json` | CSV |
|---|---|---|---|
| 規約 | 規格（OMG）とXSD，非規範の実装ガイド | Sphinx-Needsの形式（版つき．規範の文書と適合性テストあり） | 共通の規約なし |
| 扱える要求の構造 | 型つき属性（STRING，XHTML，INTEGER等），階層，関係 | フィールド，リンク，型ごとのスキーマ | 平坦な表 |
| 商用ALMの対応 | 多くのALMが入出力を案内（ベンダー文書） | 対応は未確認（Sphinx-Needs系のツール向け） | 多くのALMが入出力を案内（ベンダー文書） |
| 版・同一性 | `ReqIF.ForeignID`，`ReqIF.ForeignRevision`（規約），`LAST-CHANGE` | need ID，文書の版．need単位の版は未確認 | ツール次第 |
| 読み取りの依存 | XMLパーサ（標準ライブラリで可．PoCで確認） | JSON（標準ライブラリで可．`ub-needs-exchange` も標準ライブラリのみ） | 標準ライブラリで可 |
| 本Issueでの確認 | PoC（§5） | 机上 | 机上 |

## 4. 正本が外部にある場合のID・版の同期方針

ADR-0012の規則（IDを削除・再利用しない，本文を変えたら版を上げる，指紋で変更を検出する）を，外部ツールが正本の場合にも保てるようにする．以下は方針の提案であり，実装は後続Issueで行う．

1. **方向は片方向（外部 → KataDrive）にする．** KataDriveは外部の要求を変更しない．取込の結果は「スナップショット」として，取込元のツール名，出力ファイルのSHA-256，取込日時，外部の版（あれば）とともに保存する．撤去（`GOV-02`）は，スナップショットと設定を削除するだけで済み，外部ツール側に戻す作業はない．
2. **IDは外部のIDをそのまま使う．** ReqIFでは `ReqIF.ForeignID`（なければSPEC-OBJECTの `IDENTIFIER`），`needs.json` ではneedのIDを使う．KataDriveのID規則（`<親ID>.<枝番>`）に合わない外部IDのために，スキーマに「外部ID」の名前空間（例: 取込元ごとの接頭辞）を設ける．外部IDを書き換えた対応表は作らない（対応表そのものが同期の対象になり，食い違いの原因になるため．推測）．
3. **版は外部の版属性を優先し，なければ本文指紋から導く．** ReqIFでは `ReqIF.ForeignRevision`（規約上の名前．実際の出力は未確認），なければ `LAST-CHANGE` を記録だけする．どちらの場合も，KataDrive側で本文の指紋（NFC正規化したUTF-8のSHA-256）を計算し，前回のスナップショットと比べて本文の変化を判定する．版の番号を外部と独立にKataDriveが振ることはしない．
4. **消えた要求は削除せず「取込元から消えた」状態にする．** 実装ガイド 2.16の推奨と，ADR-0012のIDを削除しない規則に合わせる．影響分析では，消えた要求へのリンクを要確認にする．
5. **指紋の変化を影響分析の起点にする．** 外部の版が上がった，または指紋が変わった要求へのリンク（実装・テスト・証跡）を要確認にする．規則の詳細はE23-02（リンク検査）で決める．
6. **欠落した属性は「不明」として扱う．** 外部に検証方法の分類（`verification.methods`）がない場合，KataDriveは推定で埋めず，未分類として扱う．
7. **書き戻しが必要な場合は別のIssueとし，人が取り込む．** KataDriveの結果（追跡レポート等）を外部へ渡す場合は，外部ツールが取り込める形式のファイルを出力し，取込は外部ツールの利用者が行う．

## 5. PoC: ReqIFの往復（照明例題の要求）

### 5.1 方法

- 入力: 照明例題のレジストリ `requirements/lighting.yaml`（22件）と，照明例題にない場合を補う境界例 `spikes/e23-05-requirements-interop/fixtures/edge.yaml`（5件．廃止・後継ID・XML特殊文字・バックスラッシュ・複数行・末尾空白．親IDは架空）．どちらも `requirements-v0` のJSON Schemaに適合（実行記録の `schema-validate`）．
- 写像（kd-p0）: 要求の14属性を，SDoc（StrictDocの独自文法）のフィールドとReqIFの属性に1対1で写した．`id` → `UID`/`ReqIF.ForeignID`，`statement` → `STATEMENT`/`ReqIF.Text`，その他は同名の独自属性（`PARENT_ID`，`VERSION`，`STATUS`，`STATEMENT_SHA256`，`VERIFICATION`，`VERIFICATION_METHODS`，`SOURCE_PATH`・`SOURCE_SECTION`・`SOURCE_TABLE`，`DEPRECATED_REASON`・`DEPRECATED_ISSUE`，`SUPERSEDED_BY`）．リストは `", "` で連結した．文書の属性は `title` だけを写した．
- 経路: (0) SDocだけ，(1) StrictDocのReqIF出力 → StrictDocの取込（STRINGとXHTMLの2通り），(2) StrictDocのReqIF出力 → 汎用XMLリーダ（Python標準ライブラリ．他のツールが読む場合の代用），(3) 汎用ライタ（UTF-8でReqIFを書く．他のツールが出力した場合の代用．版をSTRING型とINTEGER型の2通り） → StrictDocの取込，(4) 汎用ライタ → 汎用リーダ（対照），(5) 全ReqIFのXSD検証と負例．
- 比較: 元のレジストリと取り込み直した結果を正規化したJSONで比べ，属性ごとに一致・変化・欠落を数えた．差分は `*.diff` に保存した．
- 環境: macOS（Darwin 25.5.0，arm64），Python 3.12.12，StrictDoc 0.33.0（reqif 0.1.1，lxml 6.2.1）．

### 5.2 結果

（確認: PoC．実行記録の `out/summary.md`）

| 経路 | 照明例題22件 | 境界例5件 |
|---|---|---|
| (0) SDoc → StrictDoc JSON | 14属性すべて一致 | すべて一致 |
| (1) StrictDoc（STRING） → StrictDoc | すべて一致．本文指紋22/22 | 末尾空白の1件だけ本文が変化（指紋4/5） |
| (1) StrictDoc（XHTML） → StrictDoc | すべて一致．22/22 | 同上（4/5） |
| (2) StrictDoc（STRING） → 汎用リーダ | 本文・検証方法の22件すべてが `\uXXXX` の文字列（0/22） | 非ASCIIの4件と廃止理由が同様．改行は `\n` の2文字（1/5） |
| (2) StrictDoc（XHTML） → 汎用リーダ | すべて一致（22/22） | 段落内の改行の後にインデントが入った1件と末尾空白の1件が変化（3/5） |
| (3) 汎用ライタ → StrictDoc | 本文・検証方法の22件すべてが文字化け（0/22）．INTEGER型の版は取込後に文字列型の文法になった（`out/lighting/generic-integer-reimported.sdoc` の文法で `VERSION` が `TYPE: String`．入力の `generic-integer.reqif` は `DATATYPE-DEFINITION-INTEGER`） | 非ASCIIの4件と廃止理由が文字化け．ASCII本文中の `\u0041` が `A` に変化 |
| (4) 汎用ライタ → 汎用リーダ | すべて一致 | すべて一致 |
| (5) XSD検証 | 8件すべて妥当．負例は不適合 | － |

- 事実（確認: ソース）: StrictDoc 0.33.0はSTRING型の値の出力で `str.encode("unicode_escape")` を，取込で `decode("unicode_escape")` を使い（`strictdoc/helpers/string.py`），出力前に値の末尾の空白を `rstrip()` で除く（`sdoc_to_reqif_converter.py`）．(1)〜(3)の結果はこの実装と整合する．この表し方は実装ガイド 2.3の推奨（UTF-8の文字そのもの，または数値文字参照）と異なる．
- 事実: ID・親・版・状態・指紋・検証方法の分類・文書位置・廃止の情報は，どの経路でも値が保たれた（ASCIIだけの値であるため．非ASCIIを含む場合は本文と同じ影響を受けると推測する）．
- 事実: 要求の並び順と件数はすべての経路で保たれた．
- 事実（確認: PoCとソース）: `strictdoc convert` はReqIFから作ったSDocのファイル名を文書の表題から作り，英数字以外の文字の並びを `_` に置き換えて末尾の `_` を除く（`strictdoc/helpers/string.py` の `create_safe_document_file_name`）．照明例題の表題は日本語だけのため，取込結果のファイル名は `.sdoc`（拡張子だけのドットファイル）になり，境界例の表題「E23-05 相互運用…」は `E23_05.sdoc` になった（経路(1)(3)の全4通り．`out/<case>/convert-filenames.tsv`）．ReqIFには元のSDocのファイル名（`lighting.sdoc` 等）を運ぶ置き場所がない．
- 補足: 当初の実行スクリプトは `*.sdoc` のglobで取込結果を保存しており，ドットファイルに一致しないため照明例題の取込結果のSDocが証跡に残っていなかった．`run-poc.sh` を修正して再実行し，比較結果（`out/summary.md`）が修正前と同一であることを確かめた．

### 5.3 PoCから分かること

- StrictDoc同士の往復は成り立つ．ADR-0012の仮定A-2（全フィールドをStrictDocへ1対1に写せる）は，ReqIFを経由しても成り立った（事実．末尾空白を除く）．
- StrictDocをReqIFの入口・出口に使う場合，日本語の要求を他のツールと交換すると壊れる可能性が高い（推測．汎用リーダ・ライタでの観測に基づく．商用ALMでは未確認）．出力は `--reqif-multiline-is-xhtml` で回避できたが，単一行のSTRING型の属性（例: 非ASCIIを含む状態名）は回避できない（推測．ソースの分岐から．実行では未確認）．取込の文字化けは回避方法を見つけていない．
- 取込だけなら，Pythonの標準ライブラリだけで書いた汎用リーダ（`interop.py` の `read-reqif`）が写像どおりに読めた（経路(4)）．ReqIFの取込のためにStrictDoc（依存を含め約90パッケージ）を入れる必要はない（`AG-01`）．
- 本文指紋は，変換による気付きにくい変化（末尾空白，文字化け）を確実に検出した．外部ツールとの往復でも，指紋による変化の検出（§4の3）が有効である（事実: 本PoCの範囲）．

## 6. 往復で失われる属性

「PoC」は §5で観測したもの，「机上」は形式の記述からの推測である．

| 属性・情報 | ReqIF（StrictDoc同士） | ReqIF（StrictDoc → 他ツール，STRING） | ReqIF（他ツール → StrictDoc） | `needs.json`（机上） | CSV（机上） |
|---|---|---|---|---|---|
| `statement`（本文）の非ASCII文字 | 保たれる（PoC） | `\uXXXX` のエスケープ文字列になる（PoC） | 文字化け（PoC） | JSONなので保たれる（推測） | 文字コードの指定次第（推測） |
| 本文の改行 | 保たれる（PoC） | `\n` の2文字になる（PoC）．XHTMLでは段落内の改行が空白扱い（PoC・推測） | 保たれる（PoC） | 保たれる（推測） | 引用の規則次第（推測） |
| 本文の末尾の空白 | 失われる（PoC．指紋で検出） | 失われる（PoC） | 失われる（PoC） | 未確認 | 未確認 |
| 本文中のバックスラッシュ列（例 `\u0041`） | 保たれる（PoC） | 二重のエスケープになる（PoC） | 別の文字に変わる（PoC） | 保たれる（推測） | 保たれる（推測） |
| `verification.text`，`deprecated.reason` | 本文と同じ | 本文と同じ（PoC） | 本文と同じ（PoC） | 独自フィールドが要る（推測） | 列を決めれば渡せる（推測） |
| `version` の型（整数） | 文字列になる．変換器で戻せる（PoC） | 同左（PoC） | INTEGER型でも取込後は文字列型（PoC） | 独自フィールド．型はスキーマ次第（推測） | 文字列（推測） |
| `verification.methods`，`superseded_by`（リスト） | 区切り文字で連結した文字列．変換器の約束で戻す（PoC） | 同左 | 同左 | 配列で表せる可能性（未確認） | 区切り文字の約束が要る（推測） |
| `source`，`deprecated`（入れ子） | 平坦な属性に分ける（PoC） | 同左 | 同左 | 平坦化が要る（推測） | 平坦化が要る（推測） |
| `statement_sha256` | 独自属性として保たれる（PoC） | 同左 | 同左 | 独自フィールド（推測） | 列として渡せる（推測） |
| 文書の属性（`document.id`，`source`，`source_version`，`issue`） | 失われる（写像に置き場所がない．PoC） | 同左 | 同左 | プロジェクト名・版で一部を表せる（推測） | 失われる（推測） |
| `schema`・`schema_version` | 失われる（PoC） | 同左 | 同左 | 失われる（推測） | 失われる（推測） |
| YAMLのコメント | 失われる（変換の対象外） | 同左 | 同左 | 同左 | 同左 |
| 属性の意味（独自属性名の解釈） | 保たれる | 他ツールは独自属性を知らない．取り込むには写像の設定が要る（推測） | － | 同左（推測） | 同左（推測） |
| 要求の順序・件数 | 保たれる（PoC） | 保たれる（PoC） | 保たれる（PoC） | IDをキーにした辞書のため順序は未確認 | 行の順（推測） |
| 文書のファイル名（SDoc） | 失われる．取込時に表題から作り直され，日本語だけの表題では `.sdoc` になる（PoC） | － | 同左（PoC） | 該当なし（`needs.json` は文書単位のファイルを持たない．推測） | 該当なし（推測） |

ファイル名の欠落について（推測）: 表題が英数字を含まない文書を同じ出力先へ複数取り込むと，ファイル名が同じ `.sdoc` になり衝突する可能性がある（2文書での取込は試していない）．ドットファイルは多くのシェルのglobや一部のツールで既定で無視されるため，取込結果を見落とす原因になる（本PoCの実行スクリプトで実際に起きた）．

商用ALMの取込・出力で失われるもの（ツール固有の属性型，リッチテキスト，リンク，履歴，添付）は試していないため未確認である．

## 7. 撤去と導入の費用（`GOV-02`，`AG-01`）

- 導入（PoCの範囲．事実）: StrictDoc経由のReqIFは，StrictDoc 0.33.0とその依存（PoCのvenvではjsonschemaを含め計93パッケージ．`pip-freeze.txt`）を要した．汎用リーダ・ライタはPythonの標準ライブラリだけで動いた．XSD検証にはlxmlとOMGのXSD（24ファイル．実行時に取得）を要した．
- 撤去（推測）: §4の片方向の方針なら，KataDrive側のスナップショットと設定を削除するだけで外部ツールは影響を受けない．書き戻しを行う方式では，外部ツールに入った属性・リンクの除去が別途必要になる．
- 工数は計測していない．計測はE19系・E22系の評価で行う．

## 8. 推奨（正式対応する／しない）と条件

| 対象 | 推奨 | 正式対応に進む条件（すべて満たす） | 進めない場合の扱い |
|---|---|---|---|
| ReqIFの取込（外部ALM → KataDrive） | **条件付きで正式対応の第一候補．現時点では正式対応しない** | (1) 採用先またはパートナーから，実在のALMが出力したReqIFの見本（公開可能なもの）を得る．(2) 見本の属性名・型・本文表現（STRING/XHTML）から写像を決め，§6の欠落を見本で再測定する．(3) 非ASCII文字が壊れない読み取り方法を確定する（StrictDocの取込を使わず標準のXML処理で読む，またはStrictDocの修正を確認する）．(4) §4の同期方針（片方向，外部ID，指紋による変化検出，消えた要求の扱い）をADRとして決める | スパイクのまま残す．利用者には「ReqIFからのIDと本文の取込は試験的」と記す |
| ReqIFの出力（KataDrive → 外部ALM） | **正式対応しない** | 採用先が要求し，(1) 少なくとも1つのALMで取込を確認し，(2) 非ASCIIが壊れない出力（XHTML型，または数値文字参照）を確認した場合に再検討する | 必要ならStrictDocの `--reqif-multiline-is-xhtml` を手作業で使う．KataDriveの機能としては提供しない |
| `needs.json` の取込（Sphinx-Needs → KataDrive） | **条件付きで正式対応の第二候補．現時点では正式対応しない** | (1) Sphinx-Needsで要求を管理する採用先・パートナーが現れる．(2) 実在の `needs.json` の見本で，ID・版・独自フィールドの写像を決め，往復（取込のみ）を測る．(3) 読み取りに `ub-needs-exchange`（MIT，標準ライブラリのみ）を使うか自作するかを `ABS-01` に沿って比べる．(4) 対応する形式の版（形式1，2a2）を固定する | 机上の調査結果として残す |
| CSV・表計算形式 | **正式対応しない** | 共通の規約がないため，個別の採用先の要望がある場合だけ，その表の書式に限った変換を検討する | なし |
| 商用ALMとの直接連携 | **対象外**（Issue E23-05のNon-goal） | － | － |
| 要求の正本 | ADR-0012のまま（KataDriveのレジストリ）．外部ツールが正本の案件では §4の片方向取込で扱う | － | － |

追加の提案（本Issueでは決めない）:

- ADR-0012の決定1は「ReqIFの入出力はStrictDocを再利用する」としている．本PoCで，StrictDoc 0.33.0のReqIF取込は非ASCII文字を壊し，出力も既定では他のツールが読めない表し方をすることが分かった．ReqIFの経路にStrictDocを使うかどうかは，上の条件(3)とあわせてADR-0012の改訂（E00系，またはReqIF取込を担当する後続Issue）で再検討することを提案する．
- StrictDocの上流への報告（文字の表し方が実装ガイドの推奨と異なること）は，第三者への連絡に当たるため，オーナーの承認を得てから行う．

### 8.1 ADR-0012がE23-05に割り当てた事項との差分

ADR-0012はE23-05に，変換器の作成のほか次の3点を割り当てている．本Issueでの扱いとADRとの差分を記録する．ADR-0012は編集していない（改訂の要否は §8 の追加の提案とあわせてE00系またはReqIF取込を担当する後続Issueで判断する）．

| ADR-0012の記述 | 本Issueでの扱い | 差分と理由 |
|---|---|---|
| 決定4の5「版とリンク」: 版が上がった要求へのリンクを要確認（suspect）にする規則は，E23-02（リンク検査）とE23-05（suspect）で決める | §4の5で方針（外部の版が上がった，または本文指紋が変わった要求へのリンクを要確認にする）だけを示し，判定規則の詳細（どのリンク種別を対象とするか，要確認の解除手順等）はE23-02に回した | ADRはsuspectの規則の一部をE23-05に割り当てているが，本Issueは規則を確定していない．理由: 規則の実体はリンク検査の実装と不可分であり，外部ツール固有の部分（外部版・指紋の比較）だけを本Issueの範囲とした．E23-02で規則を決める際に，本書 §4の3・5を入力とする |
| 決定2（要求の属性）の表: 廃止の情報（`deprecated.reason`・`deprecated.issue`・`deprecated.superseded_by`）は「変換時に本文へ付記」 | 変換器（`interop.py`）は本文に付記せず，独立した属性 `DEPRECATED_REASON`・`DEPRECATED_ISSUE`・`SUPERSEDED_BY` に写した（§5.1の写像kd-p0） | ADRの記述と異なる．理由: 本文へ付記すると本文の指紋（S6）が変わり，往復後に元の `statement` と廃止情報を分離して復元する規則が別に要る．独立属性なら往復で値をそのまま比較でき，PoCでは全経路で保たれた（ASCIIの値に限る．§5.2）．他ツールの利用者が本文だけを見る場合に廃止が目に入らない欠点は残る（推測）．どちらを正式とするかはADR-0012の改訂で決める |
| 決定1・「影響」: 商用ALMとの往復の確認 | 実施していない．汎用XMLリーダ・ライタで代用した（§5，§10） | 未実施．理由: 商用ALMとの直接連携はIssueのNon-goalであり，試用ライセンスの取得は商用ツールの入手に当たりオーナーの承認が要る．§8 のReqIF取込の条件(1)（実在のALMが出力した見本）で確認する |

## 9. 要求IDとの対応

| 要求 | 本書での扱い | 残る作業 |
|---|---|---|
| `AG-05` | 外部ツールが正本の場合も要求ID・版・本文の変化を追跡できる同期方針（§4）と，ReqIF経路で保たれる属性・失われる属性（§5，§6）を示した | 実在のALMの見本での確認，E23-02（リンク検査）での要確認の規則 |
| `AG-01` | ReqIFの取込は標準ライブラリだけで書けること（PoC），StrictDoc経由では約90パッケージが増えることを記録した（§7） | 正式対応する場合の依存の選択 |
| `GOV-02` | 片方向の取込なら撤去で外部ツールに手を入れずに済むこと（推測）と，導入時の依存の量（事実）を記録した（§7） | 導入・撤去工数の計測（E19系・E22系） |

## 10. 未確認事項・既知の制限

- 商用ALM（Polarion，DOORS Next，codebeamer等）は試用していない．§3.1・§3.3のALMの記述はベンダー文書と検索要約に基づく．
- 「他のツール」は汎用XMLリーダ・ライタで代用した．実在のツールの出力は，XHTMLの本文，列挙型（ENUMERATION）の状態，関係（SPEC-RELATION），複数の型を含む可能性があり，本PoCはそれらを扱っていない．
- ReqIF規格の本文は入手・閲読していない．XSDは検証のために実行時に取得しただけで，リポジトリに置いていない．ReqIFのXSDと実装ガイドの利用条件は `docs/legal/standards-usage-rules.md` §1.4に記録した（OMGの正式な許諾文言は未確認．同 §5 Q11）．
- `needs.json` とCSVは机上の調査であり，PoCをしていない．needの単位の版・指紋の扱いは未確認．
- StrictDocの文字の扱いが今後の版で変わるか，上流で既に報告されているかは調べていない．
- 本PoCの単一行のSTRING型の属性で非ASCIIを含む場合（例: 日本語の状態名）は実行していない．

## 11. 出典（確認日はすべて2026-12-07）

ReqIF:

- ReqIF Implementor Forum, ReqIF Implementation Guideline referring to OMG ReqIF1.2, Version 1.10（2024-01-26．PDFの該当頁を読んだ．同文書は無改変での複製・配布を認め，改変を禁じている．本書は要約のみを記す）: https://www.prostep.org/fileadmin/prod-download/ProSTEP_iViP_ImplementationGuide_ReqIF_V1-10_aw.pdf
- OMG ReqIF 仕様の掲載ページ（1.2，IPRモード「RF-Limited」の表示．検索要約）: https://www.omg.org/spec/ReqIF
- OMG ReqIF XSD（取得してPoCの検証に使用．再配布しない）: https://www.omg.org/spec/ReqIF/20110401/reqif.xsd ，https://www.omg.org/spec/ReqIF/20110402/driver.xsd
- codebeamer Round-trip ReqIF Export/Import（検索要約）: https://support.ptc.com/help/codebeamer/r3.3/en/codebeamer/user_guide/ug_FieldValueManagement_RoundTrip_ReqIF_ExportImport.html
- codebeamer ReqIF（検索要約）: https://codebeamer.com/cb/wiki/639415
- Capella Forum, Problems on ReqIF Import（識別子の型の違いの報告．検索要約）: https://forum.mbse-capella.org/t/problems-on-reqif-import/11185
- IBM Support（Polarion出力のReqIFでIDENTIFIERが重複した事例．検索要約）: https://www.ibm.com/support/pages/node/7267274
- Polarion Automatic ReqIF Exchange 拡張（検索要約．詳細未確認）: https://extensions2.polarion.com/extensions/651-automatic-reqif-exchange/

Sphinx-Needs:

- Sphinx-Needs Builders（`needs.json` の構造．WebFetchの要約）: https://sphinx-needs.readthedocs.io/en/latest/builders.html
- Sphinx-Needs needimport（WebFetchの要約）: https://sphinx-needs.readthedocs.io/en/latest/directives/needimport.html
- Sphinx-Needs Configuration（WebFetchの要約．前半のみ）: https://sphinx-needs.readthedocs.io/en/latest/configuration.html
- `ub-needs-exchange` README・LICENSE（`gh api` で取得）: https://github.com/useblocks/sphinx-needs/tree/master/packages/ub-needs-exchange
- sphinx-needs `config.py`（`id_regex` の既定値．`gh api` で取得）: https://github.com/useblocks/sphinx-needs/blob/master/packages/sphinx-needs/src/sphinx_needs/config.py
- PyPI ub-needs-exchange（1.3.1）: https://pypi.org/project/ub-needs-exchange/ ，PyPI sphinx-needs（9.4.0）: https://pypi.org/project/sphinx-needs/

CSV:

- IBM DOORS Next, Importing and exporting CSV and spreadsheet files（検索要約）: https://ibm.com/docs/SSUVLZ_7.2/doorsnext/com.ibm.rational.rrm.help.doc/topics/t_csv_intro.html
- Jazz Forum（CSVの再取込・リンク・階層に関する利用者の記述．検索要約）: https://jazz.net/forum/questions/217645/importing-a-csv-file-into-doors-next-generation ，https://jazz.net/forum/questions/204113/how-to-specify-depth-in-a-csv-file-for-doors-next-generation-to-import

StrictDoc:

- StrictDoc 0.33.0（PyPI．インストールしたパッケージのソースを読んだ）: https://pypi.org/project/strictdoc/
- StrictDoc 文書: https://strictdoc.readthedocs.io/
