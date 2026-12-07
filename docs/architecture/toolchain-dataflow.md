# 開発支援ツールのデータフロー

状態: 初版（2026-12-07）．Issue E04-06（#55）の成果物．要求ID: `GRF-01`，`IMP-01`，`GEN-01`，`VFY-02`，`CLI-01`，`EVD-01`，`EVAL-01`．判断は [ADR-0007](../adr/0007-engineering-toolchain-architecture.md) を正とし，本書はその説明・表・図を置く．本書は設計であり，ツールはまだ実装していない．各スキーマの項目の詳細は本書の範囲外である（グラフ: E11-01，要求レジストリ: E23-01，証跡レコード: E23-03，CLI契約: E14-01）．

本書の図はMermaidで書く．GitHubでの描画は本書の作成時に確かめていない（未確認）．

## 1. 範囲と用語

- 対象: ホスト側の開発支援ツールのうち，仕様書§16〜§19とプロジェクトミッションの「5つの統合」に当たる次の5機能．機能名は本書とADR-0007で使う識別子である．

| 識別子 | 機能（仕様書） | 主な要求ID | 主な後続Issue |
|---|---|---|---|
| `graph` | Semantic Dependency Graph（§16）: ソース・要求・遷移メタデータ等からグラフIRを作り，整合性を検査する | `GRF-01`，`GRF-02` | E11-02〜E11-06 |
| `impact` | Change Impact Analysis（§17）: base/headの2つのグラフの差分から影響先・根拠経路・未解析範囲・再検証計画を出す | `IMP-01`，`IMP-02` | E12-01〜E12-04 |
| `generate` | Engineering Artifact Generation（§18）: グラフ・影響結果・証跡から図・表・レポートを決定的に生成し，陳腐化を検査する | `GEN-01` | E13-01〜E13-03 |
| `trace` | Requirements Traceability（§7，§18.2）: 要求とテスト・検証結果のリンク検査，検証結果の取り込み，証跡レコード | `VFY-02`，`EVD-01` | E23-01〜E23-04 |
| `cli` | Unified Engineering CLI（§19.1）: 上の4機能と既存ツールの起動を，一貫した設定・終了コード・機械可読出力で提供する | `CLI-01` | E14-01〜E14-03 |

- **IR**: 本書では，グラフ文書（`graph-v0`）を中心に，グラフの安定IDだけで他を参照する2種の付随文書（影響結果 `impact-v0`，証跡レコード `evidence-v0`）を合わせて「IR族」と呼ぶ．4機能（`graph`・`impact`・`generate`・`trace`）が互いに受け渡すデータは，IR族の文書に限る（ADR-0007 決定2）．
- **IR core**: IR族の型・読み書き・正規化・整合性検証・版の確認を持つホスト専用のライブラリ．E11-03の「グラフコア」（`tools/graph/` のコアライブラリ）をこれに当て，`impact-v0` と `evidence-v0` の型も同じ側（IR core またはIR coreだけに依存する `ir-*` crate）に置く．crate名と分割はE04-02で決める．
- **正本の入力**: 人がレビューして管理するファイル（Rustソース，要求文書，遷移メタデータ，ゴールデン入力列・シナリオ）．グラフはこれらから作る派生物であり，正本ではない（仕様書§18.1「要求の正本はレビュー済み要求文書」）．
- 対象外: ターゲット側の構造（[`overview.md`](overview.md)，ADR-0004），C ABI成果物の生成（`export --target c-abi`，E16系），RTE接続の生成（E18-06），ワークスペースの crate 名（E04-02）．

## 2. 全体のデータフロー

矢印はデータの流れる向きである．四角は機能，円柱はファイル（版管理された文書），平行四辺形は外部ツール．4機能の間の矢印はすべてIR族の文書（`graph-v0`・`impact-v0`・`evidence-v0`）である．

```mermaid
flowchart LR
  subgraph SRC[正本の入力（Git管理）]
    RS[(Rustソース<br/>ターゲット側crate)]
    TM[(遷移メタデータ<br/>ADR-0009)]
    RQ[(要求文書<br/>requirements-v0<br/>StrictDoc形式等)]
    GD[(ゴールデン入力列・シナリオ<br/>golden-v1 / scenario-v1)]
  end
  subgraph EXT[既存ツール（再利用・接続）]
    PAR[/パーサ・解析基盤<br/>tree-sitter-rust・ra_ap_syntax・SCIP等/]
    CM[/cargo metadata/]
    SV[/cargo-semver-checks/]
    CT[/cargo test・cargo-nextest<br/>rustc・Clippy/]
    KN[/Kani/]
    HN[/共通テストハーネス・シナリオ再生<br/>E05-01・E15-01/]
  end
  subgraph KD[KataDrive host-tool]
    G[graph]
    I[impact]
    GE[generate]
    T[trace]
    C[cli]
  end
  OUT[(generated/<br/>図・表・レポート)]
  EV[(evidence/<br/>evidence-v0)]

  RS --> PAR --> G
  TM --> G
  RQ --> G
  GD -- ヘッダ（要求ID）のみ --> G
  CM --> G
  G == graph-v0（base・head） ==> I
  SV -. P1・任意 .-> I
  G == graph-v0 ==> GE
  I == impact-v0 ==> GE
  T == evidence-v0 ==> GE
  G == graph-v0 ==> T
  CT -- JUnit XML --> T
  KN -. P1 .-> T
  HN -- 機械可読な結果 --> T
  GE --> OUT
  GE == evidence-v0（生成物の来歴） ==> G
  G & I & GE & T == evidence-v0 ==> EV
  C -. 解決済みの引数 .-> G & I & GE & T
  C -. 起動のみ .-> CT & KN & HN
```

- `graph` だけが正本の入力とパーサの出力を読む．`impact`・`generate`・`trace` はソースや要求文書を直接読まず，グラフを通して見る（決定2）．
- `generate` は生成物の来歴を `evidence-v0` の形で残し，`graph` はそれを読んで生成物（Artifact ノード）と `generated_from` 辺を作る．これにより `impact` は「どの生成物を再生成すべきか」をグラフから求められる（`IMP-02`）．データの流れは循環するが，各機能のコードは互いに依存しない（§5）．
- `cli` は4機能を呼び出す合成役（host-toolのComposition root）であり，機能のデータを所有しない．既存ツールは `cli` が起動し，その出力は `trace`（または `impact` の接続部）が読む．

## 3. 機能ごとの入力・出力・所有するスキーマ

「所有」は，そのスキーマの項目と版を決める責任を持つことを指す（コードの置き場所ではない．IR族の型はIR coreに置く）．各スキーマの詳細は担当Issueが決める．

| 機能 | 入力 | 出力 | 所有するスキーマ（詳細の担当Issue） | 読むだけのスキーマ・形式 |
|---|---|---|---|---|
| `graph` | Rustソース（ファイルとして読む．パーサは再利用F-09），遷移メタデータ，要求文書，テストのソースとゴールデン入力列・シナリオのヘッダ（要求IDの対応），`cargo metadata` の出力，生成物の来歴（`evidence-v0`），構成（ターゲット・feature．`cli` が引数で渡す） | グラフ文書 `graph-v0`（正規化・決定的シリアライズ），整合性検査の診断（重複ID・欠落参照・不正な辺），解析範囲レポート（E11-05），実行の証跡 `evidence-v0` | `graph-v0`（E11-01），遷移メタデータの宣言方式（E11-06，ADR-0009），解析範囲レポート（E11-05） | `requirements-v0`，`golden-v1`・`scenario-v1` のヘッダ，`evidence-v0`，cargo metadata（JSON） |
| `impact` | `graph-v0` 2つ（base・head．同じ構成・同じ抽出器版で作ったもの），任意で外部の変更種（cargo-semver-checksの出力．F-12，P1） | 影響結果 `impact-v0`（変更種・影響ノード・根拠経路・`direct`/`transitive`/`unknown`・関連する要求・テスト・証明・ABI・再生成候補・解析不能箇所・再検証計画），実行の証跡 `evidence-v0` | `impact-v0`（差分の構造: E12-01，伝播規則: E12-02，スキーマ: E12-03，再検証計画: E12-04） | `graph-v0`，cargo-semver-checksの出力 |
| `generate` | `graph-v0`（head），`impact-v0`（再生成候補・再検証計画），`evidence-v0`（検証結果） | `generated/` 配下の生成物（状態遷移図・依存図: Mermaid/DOT，要求対応表: JSON/Markdown/CSV，再検証計画・検証レポート），生成物ごとの来歴（`evidence-v0` の部分集合），`--check` の結果（書き込みなし），実行の証跡 `evidence-v0` | 生成物の形式と来歴ヘッダ（E13-01．来歴の項目は `evidence-v0` の部分集合とする），各生成物の構成（E13-02，E13-03） | `graph-v0`，`impact-v0`，`evidence-v0` |
| `trace` | `graph-v0`（要求・テスト・証明ノードとリンク），既存ツールの結果（cargo test・cargo-nextestのJUnit XML，共通テストハーネスの機械可読な結果，Kaniの出力はP1），要求管理側のsuspect情報（F-15，接続．初期は使わない） | リンク検査の結果（孤立リンク・欠落・存在しない要求IDへの参照・追跡率．`VFY-02`），検証結果の証跡 `evidence-v0`（Test・Proofノードの安定IDに結び付ける），要求ごとの検証状態 | `requirements-v0`（E23-01．形式はStrictDoc等の再利用．KataDriveが持つのは読み取りの規約と安定IDの規則），`evidence-v0`（E23-03） | `graph-v0`，JUnit XML，ハーネスの結果形式（E05-01），Kaniの出力 |
| `cli` | `katadrive.toml`，コマンドライン引数，Gitのbase/headコミット（作業ツリーを汚さずに取り出す．E14-03），PATH上の既存ツール | 4機能の結果を包む機械可読な出力（stdoutのJSON），ログ（stderr），終了コード．既存ツールの起動（`test`・`verify`） | `katadrive.toml` の項目と版，CLIの出力の外形（envelope），終了コード（E14-01，ADR-0013） | なし（4機能の結果はIR族の型として受け取り，中身を解釈しない） |

補足:

- `check` コマンドは `graph` の整合性検査，`trace` のリンク検査，禁止依存の検査（E09-03．既存ツールの呼出し）を束ねる．`graph` コマンドは `graph` の出力に，`generate` の依存図の生成器を `cli` が続けて呼ぶ（機能同士は直接呼ばない）．
- 「要求対応表」（`GEN-01`）は，グラフから作る遷移・テスト×要求の表に限る．要求文書の整形・被覆のHTML等の追跡レポートはStrictDoc等を再利用し（F-17），`generate` では作らない．
- 構成（ターゲットトリプル・feature・cfg）は `graph-v0` の Config・BuildTarget ノードとして記録する．`impact`・`generate`・`trace` は `katadrive.toml` を読まず，構成をグラフから得る（ADR-0007 決定2(e)）．

## 4. データフロー一覧

ADR-0007 決定2の規則を機械的に確かめるための一覧．「生産者」「消費者」の列は §1の識別子，`source:<名前>`（正本の入力），`ext:<名前>`（既存ツール），`store:<名前>`（保存先），`human`（人・CI）のいずれかで書く．「データ」の列の先頭の識別子はスキーマ・形式の識別子（§7）である．

<!-- dataflow-table-begin -->
| ID | 生産者 | データ | 消費者 | 優先度 | 備考 |
|---|---|---|---|---|---|
| D-01 | source:rust | rust-source（パーサ経由） | graph | P0 | ターゲット側crateのソースをファイルとして読む．Cargo依存にしない（ADR-0004 DR-08） |
| D-02 | source:transition-metadata | transition-metadata | graph | P0 | 宣言方式はE11-06 |
| D-03 | source:requirements | requirements-v0 | graph | P0 | 形式はE23-01（StrictDoc形式が第一候補） |
| D-04 | source:golden | golden-v1（ヘッダのみ） | graph | P0 | `scenario_id` と `requirements` からTestノードと `verifies` 辺を作る |
| D-05 | source:scenario | scenario-v1（ヘッダのみ） | graph | P1 | D-04と同じ扱い |
| D-06 | ext:cargo-metadata | cargo-metadata | graph | P0 | crate・target・featureの取得 |
| D-07 | generate | evidence-v0（生成物の来歴） | graph | P0 | Artifactノードと `generated_from` 辺 |
| D-08 | graph | graph-v0 | impact | P0 | base・headの2つ |
| D-09 | ext:cargo-semver-checks | semver-checks-output | impact | P1 | 変更種の補助（F-12）．接続部は `impact` の中に閉じる |
| D-10 | graph | graph-v0 | generate | P0 | 状態図・依存図・要求対応表 |
| D-11 | impact | impact-v0 | generate | P0 | 再生成候補，再検証計画のレポート（E13-03） |
| D-12 | trace | evidence-v0 | generate | P0 | 検証レポートの実行結果（未実行をPASSにしない） |
| D-13 | graph | graph-v0 | trace | P0 | リンク検査（`VFY-02`），テストIDとTestノードの対応 |
| D-14 | ext:cargo-test | junit-xml | trace | P0 | F-23（cargo-nextestのJUnit XML等） |
| D-15 | ext:harness | harness-result | trace | P0 | E05-01の機械可読な結果．シナリオ再生（E15-01）の結果も同じ形式に揃えるかはE15-01 |
| D-16 | ext:kani | kani-output | trace | P1 | F-35（`VFY-03` はSHOULD） |
| D-17 | ext:requirements-tool | suspect-info | trace | 保留 | F-15．初期は使わない（E23-05） |
| D-18 | graph，impact，generate，trace | evidence-v0 | store:evidence | P0 | 実行ごとの証跡（`EVD-01`）．保存場所はE23-03と `evidence/README.md` |
| D-19 | generate | generated-artifact | store:generated | P0 | 手書きファイルと分離した専用ディレクトリ（E13-01） |
| D-20 | human | katadrive-toml | cli | P0 | 版付きの設定（E14-01） |
| D-21 | ext:git | git-worktree | cli | P0 | base/headの取り出し（E14-03） |
| D-22 | cli | cli-args | graph，impact，generate，trace | P0 | 設定を解決した明示的な引数（入力パス・構成・出力先） |
| D-23 | graph，impact，generate，trace | cli-result（IR族の値と診断） | cli | P0 | `cli` は中身を解釈せずenvelopeに包む |
| D-24 | cli | cli-envelope | human | P0 | stdoutのJSON，stderrのログ，終了コード |
| D-25 | cli | tool-invocation | ext:cargo-test，ext:harness，ext:kani | P0 | 起動のみ．`kani` はP1．ネットワーク・商用ツールを暗黙に使わない（仕様書§19.1） |
<!-- dataflow-table-end -->

4機能の間のデータの受け渡し（生産者と消費者がともに `graph`・`impact`・`generate`・`trace` のいずれかで，互いに異なる行）は D-07，D-08，D-10，D-11，D-12，D-13 の6行であり，データはすべて `graph-v0`・`impact-v0`・`evidence-v0` のいずれかである．この確認はPRに記録したスクリプトで行った（§11.1）．

## 5. コードの依存（crate）

Cargoの依存として許す向き．ADR-0004の `host-tool` 層の中の構造であり，すべて `layer = "host-tool"`，`target = "host"` を宣言する（ADR-0004 §2）．

<!-- crate-deps-begin -->
| ID | crate（論理名） | 依存してよいもの | 依存してはいけないもの |
|---|---|---|---|
| C-01 | ir | 外部crate（直列化・ハッシュ等．選定はE11-03） | graph，impact，generate，trace，cli，ターゲット側のcrate |
| C-02 | graph | ir，パーサ・解析基盤（F-09．選定はE11-02） | impact，generate，trace，cli，ターゲット側のcrate |
| C-03 | impact | ir | graph，generate，trace，cli，ターゲット側のcrate |
| C-04 | generate | ir | graph，impact，trace，cli，ターゲット側のcrate |
| C-05 | trace | ir，JUnit XML等の読み取りに使う外部crate | graph，impact，generate，cli，ターゲット側のcrate |
| C-06 | cli | ir，graph，impact，generate，trace，引数解析等の外部crate（E14-01） | ターゲット側のcrate |
<!-- crate-deps-end -->

- `dev-dependencies` も同じ規則に従う．機能のテストは他の機能のcrateを使わず，`testdata/` のIR族の文書（例: E11-01の手書きサンプルグラフ，E12-01の差分fixture）を入力にする．これにより `impact` と `generate` は抽出器（E11-04）の完成を待たずに開発できる（E12-03のScopeと同じ）．
- 論理名と実際のcrate名・ディレクトリ（`tools/graph/` 等）の対応はE04-02で決める．IR coreが複数のcrateに分かれる場合（`ir-graph`，`ir-impact`，`ir-evidence` 等），それらは「ir」として扱い，機能のcrateに依存しない．
- 検査は `cargo metadata --no-deps` の `dependencies[]` で行える見込みである（ADR-0004の机上実験と同じ方法）．検査の実装はE09-03またはE14-02で行う（ADR-0007 決定2の規則TC-01〜TC-03）．

## 6. 既存ツールと自作の境界

[ADR-0002](../adr/0002-differentiation-and-reuse.md) と [`build-reuse-integrate.md`](../research/build-reuse-integrate.md) §2の判断を，5機能のどこで使うかに対応付けたもの．「判断」の列は同文書§2の「判断」欄の先頭語と同じである（§11.1で機械的に照合した）．5機能に関係しない候補（F-01〜F-08，F-18，F-28〜F-34，F-36，F-39〜F-42）は載せない．

<!-- reuse-table-begin -->
| ID | 判断 | 機能 | 本アーキテクチャでの位置 |
|---|---|---|---|
| F-09 | 再利用 | graph | 抽出器の前段（構文・シンボルの取得）．パーサの出力は `graph` の中に閉じ，IRへ変換してから外へ出す．方式の選定はE11-02 |
| F-10 | 自作 | graph | 遷移ノードの抽出と解釈（ワイルドカード腕による暗黙の遷移の報告を含む） |
| F-11 | 自作 | ir | IR族（`graph-v0`，および `impact-v0`・`evidence-v0` の共通の参照規則）とIR core |
| F-12 | 接続 | impact | cargo-semver-checksの出力を変更種の補助として読む（P1．比較のうえ採否を決める） |
| F-13 | 自作 | impact | 意味的差分・型付き影響伝播・根拠経路・`unknown`・再検証計画 |
| F-14 | 不採用 | impact | テストの選択的実行はしない．再検証計画は全検証を省略しない（仕様書§17.2） |
| F-15 | 接続 | trace | 要求側の変更を起点とするsuspectは要求管理ツールの機能を使い，結果を読むだけにする（初期は使わない） |
| F-16 | 自作 | generate | 状態図・要求対応表の決定的生成と `--check`．陳腐化検査は「再生成して比較」で実装する（ADR-0002 C5） |
| F-17 | 再利用 | trace | 要求追跡レポート（要求文書の整形・被覆表）はStrictDoc（第一候補）等で作る．`generate` では作らない |
| F-19 | 不採用 | generate | テスト候補・Kaniハーネス候補の生成は初期には行わない |
| F-20 | 再利用 | trace | 要求の記述形式・安定ID・コード内リンク記法．`graph` はその記法を読むだけ（E23-01） |
| F-21 | 接続 | trace | ReqIF・商用ALMとの往復はStrictDoc経由を優先（E23-05） |
| F-22 | 接続 | trace | LOBSTER交換形式での出力（法務確認まで実装しない） |
| F-23 | 接続 | trace | cargo test・cargo-nextestのJUnit XMLの取り込み |
| F-24 | 自作 | trace | 証跡の来歴記録（`evidence-v0`）．薄く作り，形式は既存形式で表せるかを先に比較する（E23-03，E13-01） |
| F-25 | 自作 | cli | KataDrive自身の機能の入口・設定・終了コード・JSONの外形 |
| F-26 | 接続 | cli | cargo test・cargo-nextest・cargo kani・共通テストハーネスの起動と結果の収集．汎用タスクランナーは作らない |
| F-27 | 自作 | （5機能の外） | シナリオ再生（E15-01）．ADR-0004では `adapter`（host）．結果は `trace` が取り込む |
| F-35 | 接続 | trace | Kaniの呼出し（`cli verify`，P1）と結果の取り込み |
| F-37 | 再利用 | （5機能の外） | Clippy．§20.1の手順2の検査として `cli test` から起動し，結果を証跡に残す |
| F-38 | 再利用 | （5機能の外） | rustc（固定版）．手順2の網羅性検査 |
<!-- reuse-table-end -->

依存図（`GEN-01` の「依存図」）は，ADR-0002の42件に独立した項目がない．本書ではF-16と同じ生成器フレームワーク（E13-01）に載せる出力の1つとし，Mermaid/DOTのテキストを出すだけで描画エンジンは作らない．新しい自作機能を足すものではないが，E02-05の分類との対応はレビューで確認を受ける（§11.2）．

## 7. スキーマ・形式の一覧と版

| 識別子 | ファイル（予定を含む） | 所有（詳細の担当） | 版の表し方 | 状態（2026-12-07） | IR族 |
|---|---|---|---|---|---|
| graph-v0 | `docs/schemas/graph-v0.schema.json` | graph（E11-01） | `schema`・`schema_version` | 未作成 | はい |
| impact-v0 | `docs/schemas/impact-v0.schema.json` | impact（E12-03） | `schema`・`schema_version` | 未作成 | はい |
| evidence-v0 | `docs/schemas/evidence-v0.schema.json` | trace（E23-03） | `schema`・`schema_version` | 未作成．人手の証跡の規約は `evidence/README.md`（E00-04）にあり，E23-03が上位互換で取り込む | はい |
| requirements-v0 | `docs/schemas/requirements-v0.schema.json` | trace（E23-01） | E23-01で決める（再利用する形式の版に従う） | 未作成 | いいえ（正本の入力） |
| transition-metadata | ADR-0009 | graph（E11-06） | ADR-0009で決める | 未作成 | いいえ（正本の入力） |
| golden-v1 | `testdata/golden/README.md` §2 | E06-02 | `format`・`format_version`（SemVer） | 既存（1.0.0） | いいえ（正本の入力） |
| scenario-v1 | `docs/schemas/scenario-v1.schema.json` | E15-01 | E15-01で決める（§8の規則に従う） | 未作成 | いいえ（正本の入力） |
| event-log-v1 | `docs/schemas/event-log-v1.md` | E15-03 | E15-03で決める | 未作成 | いいえ（実行時の記録） |
| harness-result | `docs/development/harness.md` | E05-01 | E05-01で決める | 未作成 | いいえ（外部ツールの出力として扱う） |
| katadrive-toml | `docs/cli/contract.md` | cli（E14-01） | 設定ファイル内の版 | 未作成 | いいえ |
| cli-envelope | `docs/cli/contract.md` | cli（E14-01） | `schema`・`schema_version` | 未作成 | いいえ（中身はIR族の値） |
| generated-artifact | `docs/architecture/generation.md` | generate（E13-01） | 来歴に生成器の版と入力のスキーマ版を記録 | 未作成 | いいえ（来歴部分は `evidence-v0` の部分集合） |
| cli-args，cli-result，tool-invocation，git-worktree | — | cli（E14-01） | 版を持たない（プロセス内・コマンド行） | — | いいえ |
| cargo-metadata，junit-xml，kani-output，semver-checks-output，suspect-info，rust-source | 外部ツールの形式 | 外部 | 外部ツールの版を証跡に記録する | — | いいえ |

版管理の規則はADR-0007 決定5に置く．要点:

- KataDriveが新しく定めるJSON形式は，文書の先頭に `schema`（形式の識別子）と `schema_version`（`MAJOR.MINOR.PATCH`）を持つ．既存のゴールデン入力列（`format`・`format_version`）はE06-02の凍結した形式であり，変えない．読み手は両方の名前を同じ意味として扱う．
- 版0の間（`0.y.z`）は，`y` の変更を互換性のない変更として扱う．読み手は自分の知らない `0.y` または `MAJOR` を拒否し，入力エラー（終了コードはE14-01．仕様書§19.1の案では2）として明示的に失敗する．黙って読み替えたり，無影響として処理を進めたりしない．
- `impact` はbase・headのグラフの `schema_version` と抽出器の版が一致する場合だけ比較する．一致しない場合は入力エラーとし，`cli impact` は同じ版の抽出器で両方を作り直す（E14-03）．

## 8. 入力データ形式: ゴールデン入力列・シナリオ・実行ログ

決定（ADR-0007 決定6）: 3つの形式は**統一しない**．イベントの語彙（イベント種別名・フィールド名・単位・整数の範囲）を1か所に定め，形式どうしは**変換で結ぶ**．

| 形式 | 役割 | 制約 | 作る場所・読む場所 |
|---|---|---|---|
| ゴールデン入力列（golden-v1，E06-02） | 独立オラクル: イベントと期待値（判断種別・理由・指令・次状態） | 実装より先に仕様と遷移表だけから導出し，凍結する．実装やツールに合わせて変えない | 正本（`testdata/golden/`）．共通テストハーネス（E05-01）が直接読む．`graph` はヘッダの要求IDだけを読む |
| シナリオ（scenario-v1，E15-01） | ホストでの再生の入力: 時刻つきイベント列・初期状態・設定，障害注入（E15-02） | 仮想時計で決定的に再生できること．期待値を持つ必要はない | 正本（`scenarios/lighting/`）．シナリオ再生器（`adapter`，host）が読む．`graph` はヘッダの要求IDだけを読む |
| 実行ログ（event-log-v1，E15-03） | ターゲット・C ABI側で起きたイベントと判断の記録 | 固定サイズのレコード・ヒープなしで記録できること（`RT-01`，`CORE-01`） | ターゲットで記録し，ホストで復号して再生・比較する．グラフには入れない（実行時のデータ） |

```mermaid
flowchart LR
  V[[イベントの語彙<br/>lighting.md §5・golden README §2.1]]
  GL[(golden-v1<br/>期待値つき・凍結)]
  SC[(scenario-v1<br/>時刻・障害注入)]
  LG[(event-log-v1<br/>固定サイズ・ターゲット)]
  H[/共通テストハーネス E05-01/]
  R[/シナリオ再生 E15-01/]
  T[trace]
  V -.語彙を共有.- GL & SC & LG
  GL -- 変換器（E15-01）: イベントを1対1で写す --> SC
  LG -- 復号器（E15-03）: ホストで再生用の記録へ --> R
  GL --> H
  SC --> R
  H -- harness-result --> T
  R -- 結果（形式はE15-01） --> T
```

規則:

1. **語彙は1つ**: イベント種別（REQ_OFF・REQ_MANUAL・REQ_AUTO・SAMPLE・INPUT_TIMEOUT・ACK_OK・ACK_FAIL・ACK_TIMEOUT・RESET）とフィールド（`brightness`・`lux`・`command_id` 等）は `lighting.md` §5とゴールデン入力列のREADME §2.1の定義を使い，scenario-v1とevent-log-v1は同じ名前・単位・範囲を使う．固定サイズの実行ログでの符号化（数値のタグ等）は，語彙への対応表をevent-log-v1の文書に置く．
2. **変換は決定的で，失うものを報告する**: 変換器は同じ入力から同じ出力を作る．写せない値（例: 1オクテットで表せない輝度．ゴールデン入力列の `requires_wide_values`）は黙って切り詰めず，変換エラーにするか，変換できなかった項目として出力に残す．
3. **期待値はゴールデン入力列にだけ置く**: シナリオへ変換するときに期待値を写して別の正本を作らない．比較はハーネス・再生器がゴールデン入力列を参照して行う．独立オラクル（仕様書§18.2 `GEN-02`）の独立性を保つため．
4. **グラフにはヘッダだけ**: `graph` はゴールデン入力列・シナリオのヘッダ（`scenario_id`，`requirements`）からTestノードと `verifies` 辺（`origin: declared`）を作る．ステップの中身・実行ログはグラフに入れない．実行結果は `trace` が `evidence-v0` に取り込み，TestノードのIDに結び付ける．

却下した選択肢はADR-0007 決定6に書く．

## 9. 縦断フロー（Welcomeモードの追加）

仕様書§20.1の5手順を，どの機能・既存ツールのどの出力で実現するかに対応付ける．Welcomeモードの要求・遷移条件はE06-04で研究用の仮仕様として確定する前提であり，本書は内容を仮定しない（要求IDは `LGT-xxx` と書く）．

### 9.1 手順と出力の対応

| 手順（§20.1） | 実施者・ツール | 入力 | 出力（スキーマ） | 確認する要求ID |
|---|---|---|---|---|
| 1. 要求IDを追加し，Modeの直和型と状態遷移関数を変更する | 開発者が要求文書（requirements-v0），Rustソース，遷移メタデータ（transition-metadata）を編集する．`cli check` → `graph`（抽出・整合性検査）＋`trace`（リンク検査） | 正本の入力（headの作業ツリー） | head側の `graph-v0`，整合性の診断（重複ID・欠落参照），リンク検査の結果（新しい要求に実装・テストのリンクがない等），`evidence-v0` | `GRF-01`，`VFY-02` |
| 2. 通常Rustでも可能な網羅的matchによる検査を記録する | rustc・Clippy（再利用F-37，F-38）を `cli test` が設定に従って起動する（接続F-26） | headのソース | コンパイラ・Lintの終了コードと出力を記録した `evidence-v0`（`trace` が取り込む） | `EVAL-01`（比較の基準を残す），`EVD-01` |
| 3. グラフを新旧比較し，影響する遷移・要求・テスト・外部契約と理由を列挙する | `cli impact --base --head` → `graph` をbase・headの同じ構成で2回実行 → `impact` | `graph-v0`（base・head） | `impact-v0`（変更種，影響ノード，根拠経路，`direct`/`transitive`/`unknown`，ABIノードへの影響，再生成候補，再検証計画），`evidence-v0`（両コミット・構成・抽出器版・入力ハッシュ） | `IMP-01`，`IMP-02`，`EVD-01` |
| 4. 状態図・要求対応表を再生成し，独立したテストと選択した不変条件の検証を行う | `cli generate`（`generate`）と `cli generate --check`．`cli test`・`cli verify`（P1）でcargo test・cargo-nextest・Kaniを起動し，`trace` が結果を取り込む．検証レポートは `generate` が作る | `graph-v0`（head），`impact-v0`，`evidence-v0`，JUnit XML，Kaniの出力 | `generated/` の状態図・要求対応表（来歴つき），`--check` の結果，検証結果の `evidence-v0`，再検証計画・検証レポート（未実行・失敗を明示） | `GEN-01`，`VFY-02`，`EVD-01` |
| 5. HostとC ABIの同一入力列の一致を検証し，可能ならMCUで計測する | `cli test` が共通テストハーネス（E05-01）をホスト直接呼出しとC ABI経由の両方で起動する（入力はゴールデン入力列）．MCUの計測（E17系）は別の手順で行い，結果を証跡として取り込む | golden-v1，（P1）scenario-v1，（任意）event-log-v1 | harness-result → `trace` が `evidence-v0` に取り込む（実装ごとの一致・差分）．MCUの計測は計測の証跡（`evidence/` の規約） | `EVD-01`，（関連）`INT-01`，`SIM-01` |

各手順で，ツールの出力が欠けた場合（未実行・失敗・未導入ツール）は `evidence-v0` に `not_run`・`error` 等として残し，成功として扱わない（`evidence/README.md` §1）．

### 9.2 シーケンス図

```mermaid
sequenceDiagram
  autonumber
  actor Dev as 開発者
  participant Src as 正本の入力（Git）
  participant CLI as cli
  participant G as graph
  participant I as impact
  participant GE as generate
  participant T as trace
  participant X as 既存ツール（rustc・Clippy・cargo test・Kani・ハーネス）
  participant EV as evidence/・generated/

  Note over Dev,Src: 手順1: 要求・Mode・遷移関数・遷移メタデータを変更
  Dev->>Src: 要求文書（requirements-v0），Rustソース，遷移メタデータを編集
  Dev->>CLI: katadrive check
  CLI->>G: 引数（head，構成）
  G->>Src: ソース・要求・メタデータ・ヘッダを読む
  G-->>CLI: graph-v0（head），整合性の診断
  CLI->>T: graph-v0（head）
  T-->>CLI: リンク検査の結果
  CLI-->>Dev: envelope（JSON），終了コード

  Note over Dev,X: 手順2: 通常Rustの網羅性検査を記録
  Dev->>CLI: katadrive test（rustc・Clippyを含む設定）
  CLI->>X: cargo build・cargo clippy・cargo test を起動
  X-->>T: 終了コード・JUnit XML
  T->>EV: evidence-v0

  Note over Dev,I: 手順3: 新旧比較と影響の列挙
  Dev->>CLI: katadrive impact --base B --head H
  CLI->>G: base（Bの作業ツリー，同じ構成・同じ抽出器版）
  G-->>CLI: graph-v0（base）
  CLI->>G: head（Hの作業ツリー）
  G-->>CLI: graph-v0（head）
  CLI->>I: graph-v0（base），graph-v0（head）
  I-->>CLI: impact-v0（影響・根拠経路・unknown・再検証計画）
  I->>EV: evidence-v0

  Note over Dev,EV: 手順4: 再生成と検証
  Dev->>CLI: katadrive generate / generate --check
  CLI->>GE: graph-v0（head），impact-v0
  GE->>EV: 状態図・要求対応表（来歴つき）
  GE-->>CLI: --check の結果（書き込みなし）
  Dev->>CLI: katadrive test / verify（P1）
  CLI->>X: cargo test・cargo-nextest・Kani を起動
  X-->>T: JUnit XML・Kaniの出力
  T->>EV: evidence-v0（Test・Proofノードに結び付け）
  CLI->>GE: graph-v0，impact-v0，evidence-v0
  GE->>EV: 再検証計画・検証レポート

  Note over Dev,EV: 手順5: HostとC ABIの一致
  Dev->>CLI: katadrive test（ハーネス）
  CLI->>X: 共通テストハーネス（ホスト直接・C ABI経由，入力はgolden-v1）
  X-->>T: harness-result
  T->>EV: evidence-v0（実装ごとの一致・差分）
  Note over G,EV: 次のcheckで graph は生成物の来歴（evidence-v0）を読み，Artifactノードを更新する
```

### 9.3 欠落の机上確認（実装担当による）

各手順の出力が次の手順の入力として揃うかを，§4の一覧で辿った．独立レビュー担当による確認は未実施であり，PRのレビューで行う（Issue E04-06のVerification Plan）．

| 確認 | 結果（机上） |
|---|---|
| 手順3の `impact` が必要とする「影響する外部契約」 | ABIノード（仕様書§16.1）が `graph-v0` にあれば得られる．C ABIの契約を何から抽出するか（公開ヘッダ・境界のRust型・手書きの宣言）はE11-01・E16-01で決める．決まるまで，ABIへの影響は `unknown` として出す（IMP-02の保守的な扱い）．**未解決のまま残る項目** |
| 手順3の「理由」（根拠経路） | `graph-v0` の辺の根拠（`GRF-02`）と `impact-v0` の経路で得られる |
| 手順4の再生成候補 | `generate` の来歴（D-07）からArtifactノードと `generated_from` 辺が作られていれば得られる．初回の生成前はArtifactノードがないため，`impact` は「生成物の対応が未登録」を `unknown` として出す |
| 手順4の検証レポートの実行結果 | `trace` の `evidence-v0`（D-12）で得られる．未実行は `not_run` |
| 手順5の結果の要求への結び付け | ゴールデン入力列のヘッダの `requirements` → TestノードとD-04，結果はD-15 → `evidence-v0` |
| 手順2の結果の結び付け | rustc・Clippyの実行はTestノードを持たない．`evidence-v0` は構成・コミット単位に結び付ける（Testノードへの対応は持たない） |
| 手順5のMCU計測 | KataDriveの5機能の外（E17系）．`evidence/` の規約で記録し，`generate` の検証レポートに載せるかはE13-03で決める |

## 10. 最小MVPの経路

統合設計が重すぎて最小MVPが遅れるリスク（Issueのリスク）に対し，P0の縦断フローに必要な最小の経路を次に限る．

| 段階 | 必要なもの | 後回しにするもの |
|---|---|---|
| (a) IRだけで動く経路 | IR core（E11-03），手書きサンプルグラフ（E11-01），差分fixture（E12-01），`impact`（E12-03），状態図の生成と `--check`（E13-01，E13-02） | 抽出器，CLI |
| (b) 抽出を足す | 要求レジストリと遷移メタデータからの抽出（E11-04），整合性検査 | rust-analyzer・SCIPの利用（E11-02の結果次第），cfg/featureの複数構成 |
| (c) 追跡と証跡を足す | `evidence-v0`（E23-03），リンク検査（E23-02），JUnit XMLの取り込み（E23-04） | Kaniの取り込み，LOBSTER・ReqIFの出力，suspect情報 |
| (d) CLIで束ねる | `check`・`graph`・`impact`・`generate`・`test`（E14-02，E14-03） | `verify`・`simulate`・`export`・`bench`・`init`（P1以降） |

(a)は抽出器もCLIもなしで `impact` と `generate` を試せる．これは4機能がIR族の文書だけでつながっているから可能になる（§5）．アブレーション（E19-03: 通常Rust／＋グラフ・影響分析／＋生成／＋CLI）でも，各機能を単独で動かせることが前提になる．

## 11. 確認の記録と未確認事項

### 11.1 実行した確認（2026-12-07）

PR本文に記録したPythonスクリプト（リポジトリ外）で，本書の表を次のとおり照合した．

- §4の一覧で，生産者と消費者がともに4機能のいずれかで互いに異なる行のデータが，IR族（`graph-v0`・`impact-v0`・`evidence-v0`）だけであること．
- §5の表で，4機能のcrateの「依存してよいもの」に他の機能のcrateがないこと，`ir` が機能のcrateと `cli` に依存しないこと．
- §6の表の「判断」が，`build-reuse-integrate.md` §2の同じIDの「判断」欄の先頭語と一致すること．

### 11.2 未確認事項

- 依存図をF-16の範囲として扱うことが，E02-05の判断と矛盾しないか（§6．独立レビューで確認する）．
- ABIノードを何から作るか（§9.3）．C ABIの契約（E16-01）とグラフスキーマ（E11-01）が決まるまで，手順3の外部契約への影響は `unknown` になる．
- 実行ログ（event-log-v1）をホストで復号した記録の形式を，シナリオ再生の結果の形式と同じにできるか（E15-01，E15-03）．
- `evidence-v0` の項目で生成物の来歴（E13-01）を表しきれるか．表せない場合は来歴ヘッダの形式をE13-01で別に定め，その写像を書く．
- 遷移メタデータの宣言方式（E11-06）がターゲットのバイナリ・依存グラフに影響しないか（ADR-0007 決定4 HO-4）．
- §5の規則を `cargo metadata` で検査できることは，ADR-0004の机上実験からの推測であり，本Issueでは試していない．
- Mermaidの図のGitHubでの描画．

## 参考

- [ADR-0007](../adr/0007-engineering-toolchain-architecture.md)（判断の正本）
- 仕様書 `docs/katadrive_agent_spec_v0.2.md` §4，§7，§8，§16〜§20
- [ADR-0002](../adr/0002-differentiation-and-reuse.md)，[`build-reuse-integrate.md`](../research/build-reuse-integrate.md) §2，§3，§6
- [ADR-0004](../adr/0004-architecture-and-dependency-rules.md)，[`overview.md`](overview.md)
- [`traceability-impact.md`](../research/landscape/traceability-impact.md) §4.7，§6，§7，§8
- [`testdata/golden/README.md`](../../testdata/golden/README.md) §2
- [`evidence/README.md`](../../evidence/README.md)
