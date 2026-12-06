# 要求追跡・変更影響分析・成果物生成ツールの調査

状態: 調査結果（2026-12-07）．Issue E02-03の成果物．`docs/research/competitive-landscape.md` §3（初期調査）を詳細化し，同節の「未確認」の多くを確認または訂正する．最終的な自作・再利用・接続の判断はIssue E02-05で行う．本書は商用ツールを試用しておらず，KataDriveの実装も含まない．

対象要求: `RES-01`（事実・推測・未確認の分離と比較），`EVAL-01`（既存ツールとの比較で追加価値を測る．本書は比較対象と比較の観点を定め，測定は後続Issueで行う），`ABS-01`（既存ツールで同等なら独自要素を作らない）．

## 0. 結論の要約

- 要求→Rustコード要素→テスト→レポートの追跡そのものは，既存OSSで得られる．特にStrictDoc（Apache-2.0）はRustの列挙型のバリアントや `match` の腕（arm）にまで要求を結び付けられ，cargo-nextestのJUnit XMLも取り込める（§3.3．ソースコードと利用者ガイドで確認）．初期調査の「要求追跡の粒度が型・遷移に届くのはKataDriveだけ」という見込みは，**リンクを張る粒度に関しては成り立たない**．
- 一方，次の3点を提供するツールは，調査した範囲では見つからなかった（§7）．いずれも「調査範囲で見つからない」という意味であり，存在しないことの証明ではない．
  1. `match` の腕を「遷移元状態→遷移先状態」の意味を持つノードとして扱い，ワイルドカード腕が新しいバリアントを暗黙に取り込んだ場合のような**暗黙の遷移の変化**を報告すること
  2. 2つのコミットのRustコード差分を起点に，辺の種類ごとの規則で要求・テスト・生成物へ影響を伝播させ，**根拠経路と解析不能範囲（unknown）**を出すこと
  3. 上記と成果物の陳腐化検査を，コミット・構成・ツール版に結び付けた一つのデータモデルで扱うこと
- 判定: 「差分なし」ではないが，差分は初期調査の想定より狭い．要求の記述形式，リンク記法，追跡レポートは自作せず再利用を優先すべきである（§8）．差分が実際に工数上の価値を持つかは未測定であり，E02-05とEVAL-01の比較実験で判定する．

## 1. 読み方（根拠の区分）

`competitive-landscape.md` の区分を細分化した．

| 区分 | 意味 |
|---|---|
| 確認（一次文書） | 2026-12-07に公式文書・公式リポジトリの文書本文を読んで確かめた |
| 確認（ソース） | 2026-12-07に公式リポジトリの既定ブランチのソースコードを読んで確かめた．リリース版に含まれるかは別途記載がない限り未確認 |
| 確認（机上実験） | 2026-12-07にローカルで実行して確かめた．手順と出力は付録Aに示す |
| 確認（検索要約） | 検索結果の要約のみに基づく．一次文書の全文は読んでいない |
| ベンダー文書 | 製品提供者の文書・ブログ．第三者による裏付けは確認していない |
| 推測 | 確認した事実からの推論．検証していない |
| 未確認 | 確認できなかった，または調べていない |

ライセンスはGitHub APIのライセンス判定（`gh api repos/<owner>/<repo>`）と，LICENSEファイルまたはパッケージ定義の記載を照合した．ライセンスの法的解釈（例: AGPL/GPLのツールを外部コマンドとして呼ぶ場合の扱い）は本書の範囲外であり，判断が必要な箇所は「要法務確認」と書く．

## 2. 調査方法

1. Issue E02-03のScopeに挙がったツールについて，公式リポジトリの文書・ソース・LICENSEを `gh api` で取得して読んだ．読んだ時点の既定ブランチのコミットを§10に記録した
2. 商用ALM（Polarion，DOORS Next，codebeamer）は試用しない（Non-goal）．公開ヘルプとベンダーブログを検索し，検索結果の要約から機能の有無を記録した
3. テスト影響分析（regression test selection）の先行研究を検索した．論文本文は読んでおらず，要旨・書誌情報の確認にとどまる
4. 照明例題を模した最小のRust crateを作業領域（リポジトリ外）に作り，rustdoc JSONの内容と，`Welcome` バリアント追加時のコンパイラの反応を確かめた（付録A）．プロダクトコードではない
5. 照明例題の `Welcome` モード追加を題材に，各ツールが返す情報を机上で比較した（§6）

## 3. ツール別の記録

### 3.1 追跡粒度・Rust対応・ライセンスの一覧

粒度の記号: ○＝その粒度の要素へ要求を結び付けられる（確認），△＝間接的・部分的（説明を参照），×＝対象外または確認できず，－＝追跡ツールではないため該当しない．

| ツール | 種別 | ファイル | 関数 | 型（enum/struct） | バリアント | 遷移（match腕） | Rust対応 | ライセンス | 確認日 | 根拠 |
|---|---|---|---|---|---|---|---|---|---|---|
| Sphinx-Needs | 文書内の要求（need）とリンク | △ | × | × | × | × | 言語非依存（文書側）．コード連携は下のsphinx-codelinksによる | MIT | 2026-12-07 | 確認（ソース・リポジトリ情報） |
| sphinx-codelinks（Sphinx-Needsのモノレポ内パッケージ） | ソースコメントからneedを作る・リンクする | ○ | ○ | ○ | × | × | あり．tree-sitterでRustを解析し，function・struct・enum・union・impl・trait・mod・type・macroを対象とする | MIT AND Apache-2.0 WITH LLVM-exception（パッケージ定義の記載） | 2026-12-07 | 確認（ソース） |
| Eclipse S-CORE docs-as-code | Sphinx＋sphinx-needsの文書基盤．`req-Id:` コメントでコードを要求へ結ぶ | ○ | △ | × | × | × | 「C++，Rust等は各言語のコメント記法を使う」との記載のみ．Rust固有の例はない | Apache-2.0 | 2026-12-07 | 確認（一次文書・リポジトリ情報） |
| StrictDoc | 要求管理・文書化（SDoc形式）とソースコード追跡 | ○ | ○ | ○ | ○ | ○ | あり．doc comment内の `@relation(...)` を，モジュール・関数・trait・enum・バリアント・match腕などに自動で結び付ける．cargo-nextestのJUnit XMLを取り込める | Apache-2.0 | 2026-12-07 | 確認（一次文書・ソース） |
| OpenFastTrace（OFT） | 要求トレースのスイート（Java） | ○ | △ | △ | △ | △ | タグ取込の対象拡張子に `.rs` が明記．タグはコメント内の文字列で，コード要素の構文を解析しない | GPL-3.0 | 2026-12-07 | 確認（一次文書・LICENSE） |
| BMW LOBSTER | 追跡証跡レポート．変換ツール群＋共通交換形式（JSON） | ○ | ○ | × | × | × | 第三者ツールlobster-rust経由．READMEは「現状コードのみ対応」と記載 | AGPL-3.0 | 2026-12-07 | 確認（一次文書・LICENSE） |
| lobster-rust（NewTec） | Rustソースのタグを LOBSTER 形式へ変換 | ○ | ○ | × | × | × | 対象そのもの．出力例は `kind: Function`．テストコードの解析は未対応．README上のリポジトリ状態バッジは「suspended」 | BSD-3-Clause | 2026-12-07 | 確認（一次文書） |
| BMW TRLC | 要求記述言語（型付きの要求レコード） | － | － | － | － | － | 要求側の形式であり，コード解析はしない | GPL-3.0 | 2026-12-07 | 確認（LICENSE） |
| Siemens Polarion | 商用ALM．work item間リンクとsuspect | △ | × | × | × | × | コードの意味解析は確認できず（未確認） | 商用 | 2026-12-07 | 確認（検索要約）・ベンダー文書 |
| IBM DOORS Next（ELM） | 商用要求管理．link validity（Valid/Suspect/Invalid） | △ | × | × | × | × | 同上（未確認） | 商用 | 2026-12-07 | 確認（検索要約）・ベンダー文書 |
| PTC codebeamer | 商用ALM．suspected link，上流・下流の伝播 | △ | × | × | × | × | 同上（未確認） | 商用 | 2026-12-07 | 確認（検索要約）・ベンダー文書 |
| rust-analyzer | Rustの意味解析（定義・参照・型）．`scip` と `lsif` のサブコマンドを持つ | － | － | － | － | － | 対象そのもの．要求との対応は持たない | MIT OR Apache-2.0 | 2026-12-07 | 確認（ソース・Cargo.toml）．CLIの正確な使い方は未確認 |
| SCIP | 言語非依存のコードインデックス形式（protobuf） | － | － | － | － | － | rust-analyzerが出力元の一つ．シンボル・出現（定義/参照/読み書き）・関係（実装・型定義） | Apache-2.0 | 2026-12-07 | 確認（ソース: scip.proto） |
| rustdoc JSON | rustdocのJSON出力（公開APIの項目一覧） | － | － | － | － | － | 対象そのもの．バリアントは出るが関数本体（match腕）は含まない．出力には不安定オプションが必要 | Rust本体と同じ（MIT OR Apache-2.0．Rustリポジトリの記載による） | 2026-12-07 | 確認（机上実験・検索要約） |
| cargo-semver-checks | rustdoc JSONの比較による公開APIの破壊的変更検出 | － | － | － | － | － | 対象そのもの．279個のlint定義（`enum_variant_added` 等）を確認 | Apache-2.0 OR MIT | 2026-12-07 | 確認（ソース・README） |
| RustyRTS（研究） | Rust向けregression test selection | － | － | － | － | － | モジュール単位と関数単位（静的・動的）．MIRに基づく依存グラフとの記述 | 未確認 | 2026-12-07 | 確認（検索要約） |

補足:

- 「追跡粒度」は，要求を結び付けられる最小のコード要素を表す．要素の意味（例: match腕が何から何への遷移か）を理解しているかは別の問題であり，§7で扱う
- StrictDocの「遷移（match腕）○」は，match腕へ構文的にリンクを張れるという意味である．腕のパターンから遷移元・遷移先を解釈する機能は，利用者ガイドとソースからは見つからなかった（未確認）
- 商用ALMの「ファイル△」は，コード管理システムとの連携でコミットやファイルをwork itemへ結び付けられる可能性を示す．Polarionについては「変更要求からソースコードの変更まで辿る」との公式ブログの記述を検索要約で確認した．各製品のコード連携の詳細は未確認

### 3.2 RES-01の比較観点（対象層・実行時コスト・検証・統合・保守）

実行時コストは，ターゲットバイナリへの影響ではなくホスト上の開発ツールとしての負担を指す．いずれのツールもターゲットのランタイムには載らない（推測．すべてホスト側ツールであるため）．

| ツール | 対象層 | 実行時コスト（ホスト） | 検証（ツール自身の扱い） | 統合 | 保守（2026-12-07時点） |
|---|---|---|---|---|---|
| Sphinx-Needs＋sphinx-codelinks | 文書と要求，ソースコメント | Python＋Sphinxのビルド．codelinksはtree-sitter | 未確認 | Sphinx文書への組込み．needs.jsonの出力（検索要約） | 活発．同日の最新リリースは2026-11-19（sphinx-needs-v9.3.0，sphinx-codelinks-v2.2.0）．sphinx-codelinksは独立リポジトリから本モノレポへ移動済み |
| S-CORE docs-as-code | S-COREの文書・要求・コードリンク | Bazel＋Sphinx | 未確認 | Bazelの `docs` ルールに `code_targets` を渡してスキャン | 活発．最新リリースv9.2.0（2026-11-30） |
| StrictDoc | 要求文書（SDoc），ソースコード，テスト結果 | Python．tree-sitterでソース解析 | 未確認 | ReqIF・JSON・HTML・Excel等の入出力，Git差分による要求文書の変更一覧（実験的機能），JUnit XML取込 | 活発．最新リリース0.33.0（2026-12-02） |
| OpenFastTrace | 仕様項目とカバレッジタグ | Java実行環境 | 未確認 | CLI，Javaライブラリ，ビルド統合の文書あり | 活発．最新リリース4.12.1（2026-11-27） |
| LOBSTER | 追跡証跡レポート | Python．C++変換は特定版のclang-tidyが必要 | READMEとQUALIFICATION.mdで可視化部分を安全用途に適格としていない旨の記載 | 共通交換形式（JSON）．codebeamer，TRLC，GoogleTest等の入力．Bazelルール | 活発．最新リリースlobster-1.1.1（2026-11-25） |
| lobster-rust | Rustコードのタグ | Rustバイナリ．rust-analyzerの構文crate（ra_ap_syntax）を利用 | 未確認 | LOBSTERの共通交換形式を出力 | 状態バッジは「suspended」．最終push 2026-07-15 |
| 商用ALM | 要求・テスト・変更要求等の作業成果物 | サーバー型の商用製品 | 未確認 | OSLC等の連携（検索要約） | 商用サポート（詳細未確認） |
| rust-analyzer / SCIP | Rustのシンボル・参照 | 対象crateのビルド解析が必要．大規模crateでの時間は未測定 | 未確認 | SCIPはprotobufでツール間交換 | 活発 |
| rustdoc JSON / cargo-semver-checks | 公開API | rustdocの実行．JSONは版付き（付録Aで `format_version` 60） | cargo-semver-checksはlint単位のテストを持つ（未確認） | cargo-semver-checksは「当時の安定版・beta版Rustに対応，nightlyはbest effort」と記載 | 活発．cargo-semver-checks v0.52.0（2026-12-02） |

## 4. 各ツールの詳細

### 4.1 Sphinx-Needs と sphinx-codelinks

- 事実（確認: ソース）: sphinx-codelinksは `useblocks/sphinx-needs` のモノレポ内 `packages/sphinx-codelinks` にあり，旧リポジトリ `useblocks/sphinx-codelinks` の説明には移動した旨が書かれている．Rust用の解析範囲は `function_item`，`struct_item`，`enum_item`，`union_item`，`impl_item`，`trait_item`，`mod_item`，`type_item`，`macro_definition` 等であり，`enum_variant` と `match_arm` は含まれない
- 事実（確認: 検索要約）: Sphinx-Needs 8.0.0以降，リンク条件で `version` 等の数値フィールドを参照でき，リンクに版の制約を課せる．ただしこれはsuspect linkの自動検出ではない．needの版付けとハッシュによる変更検知はGitHub Discussionで提案されているが，実装されたかは確認できなかった
- 未確認: Sphinx-Needs本体に，コードの変更を起点に要求リンクを要確認へ変える機能があるか

### 4.2 Eclipse S-CORE docs-as-code

- 事実（確認: 一次文書）: `req-Id:` または `req-traceability:` で始まるコメントでneedのIDを指定する．スキャンはBazelのビルドターゲット単位で，`docs` ルールに渡した `code_targets` の `srcs`・`hdrs` 等と，コンポーネント境界内の依存を対象とする．文書は参照IDの妥当性検査や変更検知（suspect，ハッシュ，版）に触れていない
- 事実（確認: 一次文書，`competitive-landscape.md` §3）: S-COREはsphinx-needsによる双方向トレースを採用し，標準化・リポジトリ間統合・要求の版管理を未解決の課題と自己評価している
- 推測: 粒度はコメントの位置（行）とビルドターゲットであり，Rustの型・バリアントの意味は扱わない

### 4.3 StrictDoc

- 事実（確認: 一次文書）: 利用者ガイドは，Python・C/C++・Rust・Ada等の関数，Python等のクラス，ファイル，行，範囲（`range_start`/`range_end`）への `@relation` マーカーを説明している．Rustではdoc comment内の `@relation` が「モジュール，関数，trait，enum，structなど，ほぼすべての言語要素」に自動で結び付くとされ，例にはenumのバリアントと `match` の腕へのリンクが含まれる
- 事実（確認: ソース）: `strictdoc/formats/sdoc_source_code/reader_rust.py` はtree-sitter-rustのクエリで，名前を持つ任意の要素，`impl`，`extern`，`match_arm`，構造体初期化のフィールド，式文などを対象にしている
- 事実（確認: 一次文書）: 要求側から `FUNCTION: <file::FooTuple as file::FooTrait>::bar` のように，単一ファイル内のRustの正準パスでコード要素を指せる
- 事実（確認: 一次文書）: cargo-nextestのJUnit XML（`.nextest.junit.xml` に改名）を取り込める．gcovrのカバレッジ報告も扱う節がある
- 事実（確認: 一次文書）: 「Git Diff/Changelog」は実験的機能で，SDoc文書の追加・削除・変更をGitの2つのリビジョン間で表示する（`strictdoc export . --generate-diff-git="HEAD^..HEAD"`）．機械識別子（MID）の付与が推奨されている．対象は要求文書であり，ソースコードの差分から要求への影響を出す機能ではない
- 未確認: コードの変更により要求リンクを要確認（suspect）にする機能．利用者ガイドを "suspect"，"stale"，"outdated"，"fingerprint" で検索して該当がなかった
- 推測: tree-sitterによる構文解析であるため，型の解決，マクロ展開，trait dispatch，cfgによる構成差は扱わない

### 4.4 OpenFastTrace

- 事実（確認: 一次文書）: コード中のタグは `[impl->dsn~validate-authentication-request~1]` の形式で，タグ取込の対象拡張子にRust（`.rs`）が含まれる
- 事実（確認: 一次文書）: 仕様項目IDは「種別~名前~リビジョン」からなり，リビジョンは「仕様項目の内容が意味的に変わったときに既存のカバレッジリンクを無効にする」ためのものと説明されている．リビジョンを上げると既存のリンクがすべて無効になり，リンク元の作者は変更の確認を求められる．これは要求側の手動操作を起点とするsuspect linkに相当する
- 推測: タグは文字列であり，タグを置いたコード要素の種類（関数かバリアントか）をOFTは解釈しない．したがって粒度は「タグを書いた位置」で決まり，コード差分からの影響推定は行わない

### 4.5 BMW LOBSTER，lobster-rust，TRLC

- 事実（確認: 一次文書）: LOBSTERは変換ツール群，共通交換形式，レポート生成，レンダラからなる．共通交換形式のJSONは `data`，`generator`，`schema`（`lobster-req-trace`/`lobster-imp-trace`/`lobster-act-trace`/`lobster-report`），`version` を持ち，任意の `custom_data` に component・branch・CI実行IDを入れられる．ソース参照には `file`，`github`（commitを含む），`codebeamer` 等の種類がある．READMEは新しいツールの追加を「共通交換形式のデータを作れば足りる」と説明している
- 事実（確認: 一次文書）: READMEはRustについて「第三者ツールlobster-rustを使う．現状コードのみ対応」と記載している．lobster-rustはrust-analyzerの構文crateで解析し，`kind: Function` のトレースを出力する．`--activity`（テストのトレース）と `--only-tagged-functions` は「UNSUPPORTED」と表示される
- 事実（確認: LICENSE）: LOBSTERはAGPL-3.0，TRLCはGPL-3.0，lobster-rustはBSD-3-Clause
- 事実（確認: 一次文書）: LOBSTERのREADMEは，追跡ポリシー図の可視化が安全関連用途に適格ではない旨を `QUALIFICATION.md` へ案内している
- 未確認: LOBSTERの交換形式の仕様文書自体のライセンス上の扱い（形式を独自に実装する場合にAGPLが及ぶか）．要法務確認

### 4.6 商用ALM（Polarion，DOORS Next，codebeamer）

試用していない．以下はすべて検索要約とベンダー文書に基づく．

- Polarion: 管理者ガイドでwork itemのSuspect属性の既定状態を設定できる．拡張機能（Workflow Extension Advanced Suspect）で，ある項目の変更時にどの項目をsuspectにするかを種類・状態等で細かく制御できる．機能表は「Impact and traceability analysis」を挙げ，影響・追跡レポートは一部エディションに限られるとされる
- DOORS Next（IBM ELM）: link validityはValid・Suspect・Invalidの状態を持ち，新しいリンクや不明なリンクはSuspectになり，人が両端の内容を確認して判定する．suspicion profileを役割ごとに設定できる．構成管理を使うかどうかでsuspect追跡の方式が異なる
- codebeamer: 参照フィールドに「suspectを伝播させる」設定があり，参照先が変わると参照がsuspectになる．逆方向の設定もある．Traceability Browserで上流・下流を既定3階層まで表示し，suspectをバッジで示す．計算フィールドに `hasSuspectedLink`，`hasUpstreamSuspectedLink`，`hasDownstreamSuspectedLink` がある（9.4.0以降との記述）
- 共通の推測: suspectの起点は作業成果物（work item）の変更であり，リンク先がソースコードの場合もコードの意味（型・遷移）を解析して影響を判定するものではない．コード連携の詳細は未確認

### 4.7 Rustコード解析基盤

- rust-analyzer（確認: ソース）: CLIに `Lsif` と `Scip` のサブコマンドがあり，SCIP出力のメタデータにrust-analyzerの版を記録する．ライセンスはCargo.tomlで `MIT OR Apache-2.0`．正確なコマンドラインと出力先は未確認（ローカル環境にrust-analyzerのコンポーネントが入っておらず実行していない）
- SCIP（確認: ソース）: `scip.proto` は `Index`，`Document`，`SymbolInformation`，`Occurrence`，`Relationship` 等を定義する．出現（Occurrence）は定義・読み取り・書き込み等の役割（SymbolRole）と，囲む範囲（`enclosing_range`／`typed_enclosing_range`）を持てる．関係（Relationship）は `is_implementation`，`is_type_definition`，`is_reference`，`is_definition` を持つ．なお，GitHub上のリポジトリは `sourcegraph/scip` から `scip-code/scip` へ移っている（APIの応答による）
- 推測: SCIPから「関数 `decide` の本体が `Mode::Fault` を参照する」程度の依存は得られる．ただしrust-analyzerが `enclosing_range` を埋めるかは未確認．match腕単位の遷移の意味は形式に含まれない
- rustdoc JSON（確認: 机上実験，付録A）: rustc 1.98.0（stable）で不安定オプションを有効にして出力した結果，`format_version` は60で，enum・variant・struct_field・functionの項目が含まれた．関数 `decide` の項目のキーは `sig`，`generics`，`header`，`has_body` 等で，関数本体（match腕）は含まれなかった．出力に `-Z unstable-options` が必要で，stableでは `RUSTC_BOOTSTRAP=1` を使わないと拒否された（実験での確認．本番利用の可否は別問題）
- cargo-semver-checks（確認: ソース・README）: rustdocのJSONを使って公開APIを比較する．READMEは「rustdocのJSON形式は安定しておらず，新しいRust版で破壊的に変わり得る」と記載している．lint定義は279個で，`enum_variant_added`，`enum_variant_missing`，`function_missing` 等がある
- 推測: cargo-semver-checksは「公開enumにバリアントが追加された」ことを種として検出できる．これはKataDriveの影響分析の入力（変更種）として再利用できる可能性がある．ただし対象は公開APIに限られ，crate内部の遷移や要求との関係は扱わない

## 5. テスト影響分析（regression test selection）の先行研究

論文本文は読んでいない．以下は要旨・書誌情報・検索要約に基づく．

| 研究 | 方式 | 粒度 | 報告された結果（要約） | KataDriveとの関係 |
|---|---|---|---|---|
| Ekstazi（Gligoric, Eloussi, Marinov, ISSTA 2015，DOI 10.1145/2771783.2771784） | 動的なファイル依存の記録．版管理との統合を必要としない | テストメソッドまたはテストクラスごとのファイル依存 | 学位論文の要約で，全テスト実行と比べ平均32%（長いテストでは54%）の時間短縮 | 依存を実行から集めるため，宣言的な要求リンクは持たない |
| 静的RTSの大規模比較（Legunsen ら．FSE 2016と推測．書誌は未確認） | クラス単位・メソッド単位の静的解析 | クラス・メソッド | 未確認（PDFの所在のみ確認） | 静的解析の安全性・精度の比較の参考 |
| Predictive Test Selection（Machalica ら，Facebook，ICSE SEIP 2019，arXiv 1810.05286） | 過去のテスト結果から機械学習で選択．ビルド依存解析に依らない | 変更×テスト | 試験基盤コストを半減し，個別の失敗の95%超，不良変更の99.9%超を報告（要旨） | 偽陰性を許容する確率的手法．KataDriveの「検出できなかったことを無影響としない」方針（仕様書§17.1）とは目的が異なる <!-- claims-allow: CLM-EFF-02 理由: 第三者製品・文献の公開情報の要約，または否定の文脈であり，本OSSの主張ではない --> |
| RustyRTS（ICST 2025） | Rust向け．モジュール単位と関数単位（静的・動的） | モジュール・関数．静的版はMIRに基づく依存グラフとの記述 | 9つのOSSで，失敗テストの選択率99.99%/97.87%/99.97%（モジュール/静的/動的），テスト時間は全実行比で平均67.80%/62.52%/52.79%との要約 | Rustで関数単位の「変更→テスト」は研究上すでに実現されている．要求・遷移・生成物へは伝播しない |

含意（推測）: 「コード差分→影響するテスト」の部分は，KataDriveが新規性を主張できる領域ではない．KataDriveが扱うべきは，テスト選択ではなく要求・遷移・ABI・生成物への影響の説明であり，仕様書§17.2のとおり選択的なテスト実行は導入しない．テスト側の伝播が必要になった場合はRustyRTSの方式との比較を先に行う．

## 6. 照明例題 `Welcome` モード追加の机上比較

### 6.1 想定する変更（研究用の仮定）

仕様書§20.1の代表課題を，次のように仮定して比較する．要求の内容は説明用の仮のものであり，確定した仕様ではない．

- 要求 `LGT-007`（仮）を追加: 乗車時にWelcome演出を行う
- `Mode` に `Welcome(Brightness)` を追加し，`decide` に `Off→Welcome` と `Welcome→Auto` の遷移を足す
- 既存の `decide` には `(_, Event::Timeout) => Mode::Off` のようなワイルドカード腕がある（付録Aの最小crate）

このとき開発者が知りたいことは，(a) 影響する既存の要求（例: 期限切れ時の消灯 `LGT-004`，状態の排他性 `LGT-001`），(b) 新しく生じた遷移（明示・暗黙），(c) 見直すべきテストと生成物（状態図・対応表），(d) C ABIなど外部契約への影響，(e) 解析できなかった範囲，である．

### 6.2 各ツールで得られる情報

| ツール・方法 | (a) 影響する既存要求 | (b) 新しい遷移 | (c) テスト・生成物 | (d) 外部契約 | (e) 解析不能範囲 | 根拠 |
|---|---|---|---|---|---|---|
| 通常Rust（コンパイラ） | 得られない | ワイルドカードのない `match` は非網羅エラーで箇所が分かる．ワイルドカード腕がある場合は警告もエラーもない（付録Aで確認） | 得られない | `#[repr(C)]` 等の型変更は別途の検査が必要 | 得られない | 確認（机上実験） |
| StrictDoc | 新バリアントや新しい腕に `@relation(LGT-007)` を書けば，LGT-007の被覆は表示される．既存要求への影響は，マーカーの付いた要素が変わったことを人が見て判断する | 新しい腕に手でマーカーを付けた分だけ分かる．ワイルドカード腕による暗黙の `Welcome→Off` は報告されない（推測） | テスト結果（JUnit）とのリンク，要求文書の差分表示 | 対象外 | 対象外（推測） | 確認（一次文書）＋推測 |
| OpenFastTrace | `LGT-004` の意味を変えた場合にリビジョンを上げれば，既存リンクが無効になり再確認を促す．起点は要求側の手動操作 | 得られない | タグで結んだテスト | 対象外 | 対象外 | 確認（一次文書）＋推測 |
| LOBSTER＋lobster-rust | `decide` 関数に付いたタグは関数単位で変わらない．バリアント追加は関数の追跡に現れない | 得られない | Rustのテストは未対応 | 対象外 | 対象外 | 確認（一次文書） |
| Sphinx-Needs＋sphinx-codelinks | `enum Mode` 単位のneedへ結べる．バリアント単位は対象外 | 得られない | Sphinx文書側のリンク | 対象外 | 対象外 | 確認（ソース） |
| 商用ALM | 要求 `LGT-004` を編集すればリンク先がsuspectになる．コード変更起点の判定は確認できず | 得られない | ALM内のテストケースがsuspectになる | 外部契約をwork itemで管理していれば同じ仕組み | 未確認 | 確認（検索要約） |
| rust-analyzer / SCIP | 得られない（要求を持たない） | `Mode::Welcome` を参照する箇所，`Mode` を使う関数の一覧（参照検索） | `Mode` を参照するテスト関数の一覧（推測） | 得られない | 得られない | 確認（ソース）＋推測 |
| rustdoc JSON | 得られない | バリアントの追加は分かる．関数本体がないため遷移は分からない | 得られない | 公開APIの差分 | 得られない | 確認（机上実験） |
| cargo-semver-checks | 得られない | 公開enumへのバリアント追加を `enum_variant_added` で検出（`#[non_exhaustive]` の有無で判定が変わる．詳細未確認） | 得られない | Rustの公開APIとしての破壊的変更．C ABIは対象外（推測） | 得られない | 確認（ソース）＋推測 |
| RustyRTS | 得られない | 得られない | 本体が変わった関数に依存するテストを選択（関数単位） | 得られない | 未確認 | 確認（検索要約） |

### 6.3 机上比較から分かること

- 組み合わせ（StrictDoc＋rust-analyzer/SCIP＋cargo-semver-checks＋RustyRTS）で，(a)〜(d)の材料の多くは個別に得られる（推測）．ただし材料は別々の形式・別々の識別子で出力され，「LGT-004が影響を受ける理由はワイルドカード腕が `Welcome` を取り込み `Welcome→Off` が生じたため」という根拠経路を組み立てるのは人である
- (b)の暗黙の遷移と(e)の解析不能範囲を出すツールは，調査した範囲にない
- この組み合わせの手作業コストと，KataDriveで同じ情報を得るコストの比較が，EVAL-01で測るべき対象である．本書では測定していない

## 7. 既存ツールで得られないもの（調査範囲内の判定）

各項目は「2026-12-07時点で，本書で調べたツールと文書の範囲では見つからなかった」ものである．反証条件を満たす資料が見つかれば，その項目を差分から外す．

| ID | 内容 | 具体例（照明例題） | 最も近い既存ツールと不足 | 反証条件 |
|---|---|---|---|---|
| GAP-01 | match腕を遷移元・遷移先・イベント・ガードを持つ遷移ノードとして抽出し，ワイルドカード腕による暗黙の遷移の増減を報告する | `Welcome` 追加後，既存の `(_, Event::Timeout) => Mode::Off` が `Welcome→Off` を暗黙に含むようになる．コンパイラは警告せず（付録A），`LGT-004` の再確認が必要なことは報告されない | StrictDocはmatch腕へリンクを張れるが，腕の意味（どの状態からどの状態へ）を解釈しない．rustdoc JSONは本体を含まない．SCIPは参照のみ | 既存ツールがRustのmatch腕から遷移表を抽出し，バリアント追加時の暗黙遷移を報告する機能を持つことが一次文書で確認された場合 |
| GAP-02 | コミット間のRustコード差分を起点に，辺の種類（implements，verifies，declares_transition等）ごとの規則で要求・テスト・生成物へ影響を伝播させ，根拠経路を出す | `Mode` の変更→`decide` の遷移集合の変化→`LGT-001`・`LGT-004` と，それらを検証するテスト・状態図が再確認対象，という経路の出力 | 商用ALMとOFTのsuspectは要求・作業成果物の変更が起点．StrictDocのdiffは要求文書が対象．RustyRTSはテストまでで要求へは伝播しない | コード差分を起点に要求リンクをsuspectにし，伝播経路を出力するツールが確認された場合（商用ALMのコード連携を含む．現状未確認） |
| GAP-03 | 解析できなかった範囲（マクロ展開，cfg/feature，trait dispatch，FFI）を `unknown` として明示し，無影響と区別する | `cfg(feature = "welcome")` の内側に遷移を置いた場合，解析対象外の構成として影響集合を広げる | 追跡ツールはリンクの有無のみを扱う．RTS研究は安全性（失敗テストの選択率）を評価するが，未解析範囲の報告形式は確認できなかった | 追跡またはRTSツールが未解析範囲を出力に含めることが確認された場合 |
| GAP-04 | 状態図・要求対応表を遷移ノードから決定的に再生成し，陳腐化を検査し，入力ハッシュ・コミット・構成・ツール版を記録する | `Welcome` 追加後に状態図が古いままなら `generate --check` が失敗する | LOBSTERの交換形式はcomponent・branch・CI実行ID・GitHub参照のcommitを持てる．StrictDocは文書からHTML等を生成する．ただし遷移から状態図を生成して陳腐化を検査する機能は見つからなかった | 既存ツールが遷移情報から状態図を生成し，陳腐化検査を提供することが確認された場合 |

部分的に既存ツールで得られるもの（差分から除外）:

- 要求とRustのバリアント・match腕のリンク（StrictDoc）
- 要求の意味変更による既存リンクの無効化（OFTのリビジョン，商用ALMのsuspect）
- 追跡レポートへのコミット・ブランチ情報の付与（LOBSTERの `custom_data` と `github` 参照）
- 関数単位の変更→影響テスト（RustyRTS）
- 公開APIの変更種の検出（cargo-semver-checks）

したがってKataDriveの差分は「要求追跡」ではなく，GAP-01〜GAP-04に限定して記述すべきである．`competitive-landscape.md` §3の仮説のうち「型・バリアント・遷移の粒度での意味ノード」は，リンク粒度については既存（StrictDoc）があり，遷移の意味の解釈についてのみ差分が残る，と訂正する（同文書の改訂はE02-05で行う）．

## 8. 再利用候補の評価

評価基準: (1) 本プロジェクトのライセンス（Apache-2.0）と組み合わせやすいか，(2) Rustの粒度，(3) 保守状況，(4) 形式の安定性，(5) KataDriveのグラフへ取り込む際の変換の容易さ．評価は文書とソースの確認に基づく机上評価であり，実際の統合は試していない．

| 候補 | 種類 | (1) ライセンス | (2) Rust粒度 | (3) 保守 | (4) 安定性 | (5) 取込 | 評価 |
|---|---|---|---|---|---|---|---|
| StrictDocの `@relation` マーカーとSDoc形式 | リンク記法・要求形式 | Apache-2.0．組合せの障害は小さい（推測） | バリアント・match腕まで | 活発 | SDoc文法は版で変わり得る（未確認） | マーカーはコメント内の文字列であり，KataDriveの抽出器が同じ記法を読むことは技術的に容易（推測） | **第一候補**．要求の正本形式とコード内リンク記法を自作せず，StrictDocの記法を採用する案をE02-05・E23-01で検討する．KataDriveは遷移の解釈（GAP-01）と影響伝播（GAP-02）だけを足す |
| Sphinx-Needs（needs.json）＋sphinx-codelinks | 要求形式・交換形式 | MIT（codelinksはMIT AND Apache-2.0 WITH LLVM-exception） | enum・関数まで | 活発 | 未確認 | needs.jsonを読む変換器が必要 | 候補．S-COREと同じ基盤を使う採用企業向けの入力経路として有用（E23-05） |
| OpenFastTraceのタグ記法とリビジョン | リンク記法・suspectの方式 | ツールはGPL-3.0．記法を独自に読むだけならツールを組み込まない（推測．要法務確認） | タグ位置 | 活発 | 長期間使われている記法（未確認） | 文字列パターンで読める | 方式（リビジョンで既存リンクを無効化）を設計の参考にする．ツールの組込みはしない |
| LOBSTERの共通交換形式 | 追跡データの交換形式 | ツールはAGPL-3.0．形式を独自実装する場合の扱いは要法務確認 | 関数まで（Rust） | 活発（lobster-rustは停止状態） | `version` で版管理 | JSONで変換は容易 | 出力形式の候補（KataDriveの追跡結果をLOBSTER形式で出せば既存のレポートに載せられる）．ライセンス確認まで保留 |
| SCIP | コード参照の入力 | Apache-2.0 | シンボル・出現 | 活発 | protobufで版管理 | rust-analyzerの出力を読む | 候補．関数→型の参照辺を自作の解析で作る代わりに使える可能性がある．ただし遷移は得られない．rust-analyzerの版固定が必要 |
| rustdoc JSON | 公開APIの入力 | Rustと同じ | 型・バリアント（本体なし） | 活発 | 不安定（版付き．付録Aで60） | rustdoc-types crateで読める（未確認） | 限定的．遷移が得られず，nightly相当の扱いが必要なため，主入力にはしない |
| cargo-semver-checks | 変更種の検出 | Apache-2.0 OR MIT | 公開API | 活発 | 当時のstable・betaに追随 | CLI出力を読む | 候補．公開APIの変更種（バリアント追加等）を影響分析の種として借りる案を比較する |
| ReqIF | 要求の交換形式 | 規格（OMG）．原文は転載しない | 要求のみ | － | 規格として安定（推測） | StrictDocが入出力に対応 | 採用企業の要求管理ツールとの往復はStrictDoc経由で検討する（E23-05） |

再利用の結論（暫定．E02-05で確定）:

1. 要求の記述形式・コード内のリンク記法・追跡レポートは自作しない．StrictDocを第一候補，Sphinx-Needsを第二候補とする
2. KataDriveの独自実装は，遷移の抽出と解釈（GAP-01），型付き影響伝播と unknown の明示（GAP-02，GAP-03），遷移からの成果物生成と陳腐化検査（GAP-04）に限る
3. コード参照の基盤はSCIP（rust-analyzer）を比較候補に入れる．自前の構文解析で足りるかと比較して決める（`ABS-01`）
4. AGPL/GPLのツール（LOBSTER，OFT，TRLC）は組み込まない．形式の利用可否は要法務確認とする

## 9. 要求IDとの対応・後続Issueへの引き継ぎ

| 要求 | 本書での扱い | 残る作業 |
|---|---|---|
| `RES-01` | §1で根拠の区分を定義し，§3〜§5で事実・推測・未確認を分けた．§3.2で対象層・実行時コスト・検証・統合・保守を比較した | 商用ALMの一次文書確認，ツール自身の検証方法（各ツールの品質保証）の調査 |
| `EVAL-01` | §6で比較対象（通常Rust，StrictDoc等の組合せ，KataDrive）と観点(a)〜(e)を定めた．測定はしていない | E02-05・E19系で，同じ変更タスクに対する手作業＋既存ツールの組合せとKataDriveの工数・precision/recallを測る |
| `ABS-01` | §7・§8で，既存ツールで得られる部分を差分から外し，独自実装の範囲をGAP-01〜04に限定する案を示した | E02-05で自作・再利用・接続を決定する．GAP-01〜04の反証条件を満たす資料が出れば範囲をさらに縮小する |

## 10. 未確認事項・既知の制限

- 商用ALMはすべて検索要約とベンダー文書による．コード連携（Git/SVN連携でのsuspect，影響分析レポート）の範囲は未確認であり，GAP-02の判定はこの点で弱い
- RustyRTS，Legunsen ら（FSE 2016）の論文本文は読んでいない
- rust-analyzerは実行していない．SCIP出力でRustの `enclosing_range` が埋まるか，match腕の参照がどの関数に帰属するかは未確認
- StrictDocのRust対応は既定ブランチのソースと利用者ガイドで確認した．最新リリース0.33.0に同じ機能が含まれるかは個別に確認していない（利用者ガイドはリポジトリ内の文書で，リリース前の内容を含む可能性がある）
- ライセンスの法的解釈（AGPL/GPLツールの外部呼出し，交換形式の独自実装）は行っていない
- 本書の「見つからなかった」は検索・閲覧の範囲に依存する．調査していない製品（例: Jama Connect，Visure，ReqView，Doorstop，Sphinx-Needs以外のdocs-as-codeツール）は対象外である
- 調査時点の既定ブランチのコミット（`gh api repos/<repo>/commits/<branch>` の先頭12桁）:

| リポジトリ | ブランチ | コミット |
|---|---|---|
| strictdoc-project/strictdoc | main | 371e80f8187e |
| useblocks/sphinx-needs | master | b04f7c7d309f |
| bmw-software-engineering/lobster | main | 1872ca054c2d |
| itsallcode/openfasttrace | main | a141b63f58cd |
| obi1kenobi/cargo-semver-checks | main | 7b38a16f0c5d |
| scip-code/scip | main | 33ef15c491cf |
| NewTec-GmbH/lobster-rust | develop | 49857d89ea79 |

## 11. 出典（確認日はすべて2026-12-07）

OSS追跡ツール:

- Sphinx-Needs（リポジトリ，ライセンス・リリース）: https://github.com/useblocks/sphinx-needs
- Sphinx-Needs 変更履歴（リンク条件と版．検索要約）: https://sphinx-needs.readthedocs.io/en/latest/changelog.html
- sphinx-codelinks（Rust解析範囲のソース）: https://github.com/useblocks/sphinx-needs/blob/master/packages/sphinx-codelinks/src/sphinx_codelinks/analyse/entity.py
- sphinx-codelinks 旧リポジトリ（移動の記載）: https://github.com/useblocks/sphinx-codelinks
- useblocks コード追跡ガイド（検索要約）: https://x-as-code.useblocks.com/how-to-guides/trace-code/index.html
- Eclipse S-CORE docs-as-code: https://eclipse-score.github.io/docs-as-code/main
- Eclipse S-CORE docs-as-code ソースから文書へのリンク: https://eclipse-score.github.io/docs-as-code/main/how-to/source_to_doc_links.html
- Eclipse S-CORE docs-as-code リポジトリ: https://github.com/eclipse-score/docs-as-code
- StrictDoc 文書: https://strictdoc.readthedocs.io/
- StrictDoc 利用者ガイド（ソース）: https://github.com/strictdoc-project/strictdoc/blob/main/docs/strictdoc_01_user_guide.sdoc
- StrictDoc Rustリーダー（ソース）: https://github.com/strictdoc-project/strictdoc/blob/main/strictdoc/formats/sdoc_source_code/reader_rust.py
- StrictDoc LICENSE: https://github.com/strictdoc-project/strictdoc/blob/main/LICENSE
- OpenFastTrace 入力形式: https://github.com/itsallcode/openfasttrace/blob/main/doc/user_guide/reference/input_format_support.md
- OpenFastTrace 概念と用語（リビジョン）: https://github.com/itsallcode/openfasttrace/blob/main/doc/user_guide/introduction/concepts_and_terms.md
- OpenFastTrace LICENSE: https://github.com/itsallcode/openfasttrace/blob/main/LICENSE.txt
- BMW LOBSTER README: https://github.com/bmw-software-engineering/lobster
- BMW LOBSTER 交換形式: https://github.com/bmw-software-engineering/lobster/blob/main/documentation/schemas.md
- BMW LOBSTER LICENSE: https://github.com/bmw-software-engineering/lobster/blob/main/LICENSE.md
- lobster-rust: https://github.com/NewTec-GmbH/lobster-rust
- lobster-rust 処理の流れ: https://github.com/NewTec-GmbH/lobster-rust/blob/develop/doc/general_workflow.md
- BMW TRLC: https://github.com/bmw-software-engineering/trlc

商用ALM（検索要約・ベンダー文書）:

- Polarion Work Itemリンクの設定: https://docs.plm.automation.siemens.com/content/polarion/20/help/en_US/user_and_administration_help/administrators_guide/configure_work_items/configure_work_item_linking.html
- Polarion Workflow Extension Advanced Suspect: https://extensions.polarion.com/extensions/51-workflow-extension-advanced-suspect
- Polarion 2512 Feature Matrix: https://polarion.plm.automation.siemens.com/hubfs/Polarion%202512%20Feature%20Matrix%20(1).pdf
- Polarion ブログ（リンクの意味と追跡）: https://blogs.sw.siemens.com/polarion/links-between-work-items-and-their-intended-meaning/
- IBM ELM Link validity: https://www.ibm.com/docs/SSYMRC_7.2/com.ibm.jazz.vvc.doc/topics/c_linkval.html
- IBM ELM Suspect traceability（Quality Management）: https://www.ibm.com/support/knowledgecenter/SSYMRC_7.0.2/com.ibm.rational.test.qm.doc/topics/c_suspecttrace_tcs.html
- codebeamer Propagate Suspects: https://support.ptc.com/help/codebeamer/r3.0/en/codebeamer/user_guide/ug_propogate_suspects_reference.html
- codebeamer Suspected Reference Functions: https://support.ptc.com/help/codebeamer/r3.2/en/codebeamer/cbx_user_guide/cbx_trackers/cbx_ug_suspectedref_funcs.html
- codebeamer Traceability Browser: https://support.ptc.com/help/codebeamer/r2.1/en/codebeamer/user_guide/9925267.html

Rustコード解析基盤:

- rust-analyzer: https://rust-analyzer.github.io/
- rust-analyzer SCIP生成（ソース）: https://rust-lang.github.io/rust-analyzer/src/rust_analyzer/cli/scip.rs.html
- rust-analyzer CLIコマンド: https://rust-lang.github.io/rust-analyzer/rust_analyzer/cli/flags/enum.RustAnalyzerCmd.html
- SCIP（scip.proto）: https://github.com/scip-code/scip/blob/main/scip.proto
- rustdoc JSON（RFC 2963）: https://rust-lang.github.io/rfcs/2963-rustdoc-json.html
- rustdoc_json_types FORMAT_VERSION: https://doc.rust-lang.org/nightly/nightly-rustc/rustdoc_json_types/constant.FORMAT_VERSION.html
- cargo-semver-checks: https://github.com/obi1kenobi/cargo-semver-checks

テスト影響分析:

- Ekstazi（ISSTA 2015）書誌: https://bibtex.github.io/ISSTA-2015-GligoricEM.html
- Gligoric 学位論文: https://users.ece.utexas.edu/~gligoric/papers/Gligoric15PhD.pdf
- Legunsen ら 静的RTSの研究（FSE 2016）: https://mir.cs.illinois.edu/~marinov/publications/LegunsenETAL16StaticRTS.pdf
- Predictive Test Selection（arXiv 1810.05286）: https://arxiv.org/abs/1810.05286
- RustyRTS（ICST 2025）: https://conf.researchr.org/details/icst-2025/icst-2025-papers/30/RustyRTS-Regression-Test-Selection-for-Rust

## 付録A 机上実験（rustdoc JSON とワイルドカード腕）

目的: rustdoc JSONが遷移（match腕）を含むか，`Welcome` 追加時にコンパイラが暗黙の遷移を知らせるかを確かめる．リポジトリ外の作業領域で実施し，コードは本リポジトリに含めない．

環境: macOS（aarch64），rustc 1.98.0（88d9e12ae 2026-08-18，stable）．

最小crate `lightfx` の `src/lib.rs`:

```rust
pub struct Brightness(pub u8);
pub enum FaultReason { Timeout, AckFailed }
pub enum Mode { Off, Manual(Brightness), Auto(Brightness), Fault(FaultReason) }
pub enum Event { Request(Mode), Timeout, Reset }
/// LGT-003: reject normal requests while in Fault
pub fn decide(state: Mode, event: Event) -> Mode {
    match (state, event) {
        (Mode::Fault(r), Event::Request(_)) => Mode::Fault(r),
        (Mode::Fault(_), Event::Reset) => Mode::Off,
        (_, Event::Timeout) => Mode::Off,
        (_, Event::Request(m)) => m,
        (s, Event::Reset) => s,
    }
}
```

A-1 rustdoc JSON:

```text
$ cargo rustdoc -q -- -Z unstable-options --output-format json
error: the option `Z` is only accepted on the nightly compiler
$ RUSTC_BOOTSTRAP=1 cargo rustdoc -q -- -Z unstable-options --output-format json
（終了コード0．target/doc/lightfx.json を生成）
```

生成されたJSONを項目の種類ごとに数えた結果（抜粋）:

```text
format_version 60
enum ['Event', 'FaultReason', 'Mode']
function ['borrow', 'borrow_mut', 'decide', 'from', 'into', 'try_from', 'try_into', 'type_id']
struct ['Brightness']
variant ['AckFailed', 'Auto', 'Fault', 'Manual', 'Off', 'Request', 'Reset', 'Timeout', 'Timeout']
decide.function keys ['sig', 'generics', 'header', 'has_body', 'default_unstable']
mentions match/arm: False
span {'filename': 'src/lib.rs', 'begin': [7, 1], 'end': [15, 2]}
```

解釈: バリアントは得られるが，`decide` の本体（match腕）は含まれない．遷移の抽出にはrustdoc JSONは使えない．

A-2 ワイルドカード腕と `Welcome` 追加:

`Mode` を `pub enum Mode { Off, Manual(Brightness), Auto(Brightness), Fault(FaultReason), Welcome(Brightness) }` に変えて `cargo build` を実行した．警告・エラーなしでビルドが完了した（`Finished dev profile`，終了コード0）．

解釈: `(_, Event::Timeout) => Mode::Off` が `Welcome→Off` を暗黙に含むようになっても，通常Rustのコンパイラは何も知らせない．この変化を要求 `LGT-004` の再確認へ結び付ける情報は，§3で調べたツールからも得られなかった（GAP-01の具体例）．ワイルドカードを使わずに全バリアントを列挙する書き方なら非網羅エラーで検出できるため，GAP-01の価値は「ワイルドカードを禁止するコーディング規約＋コンパイラ」との比較で測る必要がある（`ABS-01`）．
