# 意味的依存グラフ スキーマv0（graph-v0）

状態: 初版（2026-12-07）．Issue E11-01（#89）の成果物．要求ID: `GRF-01`，`GRF-02`（関連: `IMP-01`，`IMP-02`，`GEN-01`，`VFY-02`，`EVD-01`）．

- スキーマ: [`docs/schemas/graph-v0.schema.json`](../schemas/graph-v0.schema.json)（JSON Schema 2020-12）
- 照明例題の手書きサンプル: [`testdata/graph/lighting-sample.json`](../../testdata/graph/lighting-sample.json)
- 正例・負例: [`testdata/graph/schema-cases/`](../../testdata/graph/schema-cases/)（期待するエラーコードは `expected-results.json`）
- 検査器: [`scripts/graph/check_graph.py`](../../scripts/graph/check_graph.py)，自己テスト `scripts/graph/test_check_graph.py`，CI `.github/workflows/graph-schema.yml`

本書はグラフ文書の**契約**（何を・どの向きで・どの識別子で・どの根拠とともに書くか）を定める．グラフの読み書き・正規化・整合性検証の本実装はE11-03（`tools/graph/`，`kd-graph`），抽出方式はE11-02（ADR-0011．決定済み），抽出器はE11-04・E11-07，根拠の表示と解析範囲レポートはE11-05，差分はE12-01が担当する．`scripts/graph/check_graph.py` は本書の規則を機械的に確かめるための参照実装であり，E11-03の代わりではない．

上位の判断: [ADR-0007](../adr/0007-engineering-toolchain-architecture.md)（IR族と版管理），[ADR-0004](../adr/0004-architecture-and-dependency-rules.md)（ホストツールはターゲットのcrateをファイルとして読む），[ADR-0005](../adr/0005-workspace-and-abstraction-gate.md)（crate名），[ADR-0008](../adr/0008-state-model.md)（照明例題の状態・イベント・判断の構成），[ADR-0011](../adr/0011-graph-extraction.md)（抽出方式．本書の `method` と `unknown_reason` の語彙を対応させる，§7.6），[ADR-0012](../adr/0012-requirements-registry.md)（要求レジストリ．要求ノードの正本，§3，§5.2）．仕様書 §16（意味的依存グラフ），§17.1（改名の扱い）．

## 0. 読み方

- 「事実」は本リポジトリの文書・ファイル・実行結果で確かめたこと，「推測」は根拠からの判断，「未確認」は確かめていないことを表す．
- 「MUST」はグラフ文書の書き手（抽出器・手書き）と読み手（`impact`・`generate`・`trace`）が守る規則であり，スキーマまたは検査器（§9）で検査する．
- グラフは正本の入力（要求文書・遷移表・ソース・ゴールデン入力列のヘッダ等）から作る派生物である（ADR-0007）．グラフ上にリンクがあることは要求の充足を示さない（仕様書 §16.2）．

## 1. 範囲

| 本書で決める | 本書で決めない（担当） |
|---|---|
| ノード種別15種と，種別ごとのID接頭辞・キーの規則 | 抽出方式（E11-02で決定済み: ADR-0011．本書は語彙をそれに合わせる．§7.6），抽出器（E11-04，E11-07） |
| 辺種別11種と，方向・意味・許容される始点/終点・許容される信頼区分 | 辺の種類ごとの影響伝播の規則（E12-02） |
| 安定IDの規則，内容フィンガープリントの形式と既定の入力，改名・移動時の同一性 | 差分の分類と出力（E12-01） |
| 根拠（evidence），信頼区分（origin），抽出器の版，構成ID，解析状態（resolved/unknown），解析範囲（analysis_gaps） | 根拠の表示コマンド，unknownの生成規則，限界fixture（E11-05） |
| 正規化順序，シリアライズ，グラフ内容ハッシュ | 読み書きと正規化の本実装（E11-03） |
| スキーマの版と互換性の方針（ADR-0007 決定5の具体化） | 遷移メタデータの宣言方式（E11-06，ADR-0009），要求レジストリの形式（E23-01で決定済み: ADR-0012．本書は要求ノードをレジストリから作る規則だけを定める） |
| 照明例題の手書きサンプルグラフ | C ABIの契約（E16-01，ADR-0014） |

Non-goals（Issueより）: 抽出器の実装，グラフデータベースの導入．グラフは1つのJSONファイルとして扱い，Gitで差分を取れる形にする（ADR-0007 決定8）．

## 2. 文書の構造

graph-v0 の文書は1つのJSONオブジェクトである．1つの文書は**1つの解析構成**（§7.3）に対応する．

| キー | 必須 | 内容 |
|---|---|---|
| `schema` | ○ | 固定値 `katadrive.graph`（ADR-0007 決定5.1） |
| `schema_version` | ○ | `MAJOR.MINOR.PATCH`．本スキーマファイルは `0.1.z` だけを受理する（§10） |
| `configuration` | ○ | この文書の解析構成を表すConfigノードのID |
| `extractors` | ○ | このグラフを作った抽出器の一覧（`id`，`name`，`version`）．1件以上 |
| `nodes` | ○ | ノードの配列（§3） |
| `edges` | ○ | 辺の配列（§4） |
| `analysis_gaps` | ○ | 解析しなかった範囲の明示（§7.4）．空配列も可 |
| `note` | － | 人向けの注記．同一性・フィンガープリントに使わない |

ノード:

| キー | 必須 | 内容 |
|---|---|---|
| `id` | ○ | 安定ID（§5.1） |
| `kind` | ○ | ノード種別（§3） |
| `name` | ○ | 表示名．同一性に使わない |
| `origin` | ○ | `declared`（人が書いた正本から）または `extracted`（解析から）．ノードは `inferred` にしない |
| `analysis` | ○ | `resolved` または `unknown`（§7.2） |
| `unknown_reason` | △ | `analysis` が `unknown` のとき必須，`resolved` のとき禁止 |
| `fingerprint` | ○ | `sha256:<64桁の16進>` または `null`（§5.2） |
| `location` | ○ | 書かれている場所（`path`，`anchor`，表示用の `line_start`/`line_end`）または `null` |
| `attributes` | ○ | 種別ごとの属性（§3）．値は文字列・整数・真偽値・文字列の配列のみ．浮動小数点数は使わない |
| `supersedes` | － | 明示的な移行情報（§5.4） |

辺:

| キー | 必須 | 内容 |
|---|---|---|
| `kind` | ○ | 辺種別（§4） |
| `from`，`to` | ○ | 始点・終点のノードID |
| `origin` | ○ | 信頼区分 `declared`／`extracted`／`inferred`（§7.1） |
| `analysis` | ○ | `resolved` または `unknown`（§7.2） |
| `unknown_reason` | △ | ノードと同じ規則 |
| `config` | ○ | この辺を得た解析構成のID．v0では文書の `configuration` と同じでなければならない |
| `evidence` | ○ | 根拠の配列（1件以上）．各要素は `extractor`（`extractors[].id`），`method`（抽出方法），`source`（場所） |

辺は (`kind`, `from`, `to`) の組で一意であり，これを辺の安定IDとする．文字列で書く場合は `<from> -<kind>-> <to>` とする（IR族の他文書から辺を指すときに使う．ADR-0007 決定2(a)）．同じ組に複数の根拠がある場合は，辺を重複させず `evidence` に並べる．

## 3. ノード種別

| 種別 | ID接頭辞 | 表すもの | キーの規則（§5.1） | 照明例題での例 | 主な属性 | フィンガープリントの入力（§5.2） |
|---|---|---|---|---|---|---|
| Requirement | `req:` | 要求（親要求と枝番） | 枝番は要求レジストリ（`requirements/<文書ID>.yaml`，ADR-0012）の `id`，親要求は `docs/planning/requirements.json` の `id` | `req:LGT-003.2`，`req:LGT-003` | `text`（必須．レジストリの `statement`），`verification`（`verification.text`），`version`（レジストリの `version`） | 要求文（NFC，UTF-8）のバイト列．レジストリの `statement_sha256` と同じ値になる（§5.2） |
| DomainType | `type:` | ドメインの型（struct・enum・値型） | 定義しているcrate名（`_` 区切り）と定義位置のRustのパス | `type:kd_lighting_domain::Mode` | － | 抽出器が定める（§5.2） |
| Variant | `variant:` | 列挙型のバリアント | 型のキー＋`::`＋バリアント名 | `variant:kd_lighting_domain::Mode::Fault` | － | 同上 |
| Field | `field:` | 構造体・バリアントのフィールド | 型またはバリアントのキー＋`::`＋フィールド名（タプルは位置番号） | `field:kd_lighting_domain::State::pending` | － | 同上 |
| Function | `fn:` | 関数・メソッド | 自由関数はcrate名＋パス，固有メソッドは型のキー＋`::`＋名前，トレイト実装のメソッドは `型のキー::{トレイトのパス}::名前` | `fn:kd_lighting_domain::decide` | `signature` | 同上 |
| Transition | `tr:` | 状態機械の遷移（遷移表の1行，または遷移メタデータの1宣言） | 状態機械名＋`/`＋遷移の安定ID | `tr:lighting/T-068` | `machine`，`state`，`event`，`next_state`（必須），`row_id`，`priority`，`guard`，`decision`，`updates`，`command`，`reason` | row_id・requirements列を除く遷移表の列の正規JSON |
| Invariant | `inv:` | 不変条件 | 文脈名＋`/`＋宣言した名前 | `inv:lighting/single-pending-command` | `text` | 宣言の文の正規JSON（v0のサンプルでは未計算） |
| Port | `port:` | ドメイン・アプリケーション側が定める外部との契約（出力Port・入力契約） | コードのtraitはcrate名＋パス，文書の契約は文脈名＋`/`＋名前 | `port:lighting/actuator-contract` | － | 抽出器・文書の規則による |
| Adapter | `adapter:` | 契約を実現する外側の部品 | Portと同じ | `adapter:lighting/deadline-monitor` | － | 同上 |
| ABI | `abi:` | 言語間境界（C ABIの関数・型・ヘッダ） | ABIの入口のcrate名＋公開シンボル名，または文脈名＋`/`＋名前 | `abi:lighting/c-abi` | － | E16-01で定める |
| Test | `test:` | テスト・オラクル・シナリオ | Rustのテストはcrate名＋パス，ゴールデン入力列・シナリオは `golden/<例題名>/<scenario_id>` | `test:golden/lighting/S06` | `scenario_id`，`format`，`format_version` | ゴールデン入力列はファイルのバイト列 |
| Proof | `proof:` | 形式検証のハーネス（Kani等） | crate名＋パス | （サンプルなし．E24系） | － | 抽出器が定める |
| Artifact | `artifact:` | 生成物（状態図・依存図・要求対応表等） | 生成器が定める論理名（`<生成物の種類>/<対象>`）．出力ファイルのパスは `location` に書く | （サンプルなし．E13系） | `generator`，`generator_version` | 生成物の来歴の入力ハッシュ（E13-01） |
| Config | `config:` | 解析構成（ターゲット・feature・cfg・プロファイル・ツール版） | `katadrive.toml` の構成名（E14-01） | `config:lighting-host` | `target`，`features`，`cfg`（必須），`profile`，`toolchain` | `attributes` の正規JSON |
| BuildTarget | `build:` | Cargoのパッケージのターゲット | パッケージ名＋`/`＋ターゲット種別（＋`/`＋ターゲット名．lib以外） | `build:kd-lighting-domain/lib` | `package`，`target_kind`，`layer` | 抽出器が定める |

- 種別とID接頭辞は1対1である（スキーマで検査）．接頭辞から種別が分かるため，辺の始点・終点の種別をスキーマのパターンで検査できる（§4）．
- 種別は閉じた列挙であり，読み手は知らない種別を無視せず入力エラーにする（§10）．知らない辺を無視すると影響分析が偽陰性を出すためである（仕様書 §17.2）．
- 状態機械の「状態」は独立した種別にせず，状態を表す列挙型のVariantで表す（ADR-0008 の `Mode`）．イベントも同様に `Event` のVariantで表す．

## 4. 辺種別

共通の向きの規則: **辺は常に参照する側（`from`）から参照される側（`to`）へ向く**．`from` の意味は `to` を前提にしている（`to` が変わると `from` を見直す必要があり得る）．逆向きの探索（`to` から `from` を求める）には索引を使う（E11-03）．

| 辺種別 | 方向と意味 | 許容される始点 → 終点 | 許容される信頼区分 | 自己ループ | 例 |
|---|---|---|---|---|---|
| `contains` | 構造上の親 → 子．子は高々1つの親を持つ | BuildTarget → DomainType・Function・Port・Adapter・ABI・Test・Proof／DomainType → Variant・Field・Function（メソッド）／Variant → Field | declared，extracted | 不可 | `build:kd-lighting-domain/lib` → `type:kd_lighting_domain::Mode` |
| `depends_on` | 依存元 → 依存先．`from` の定義・本体が `to` を使う（型の参照・呼出し・構成への依存） | DomainType・Variant・Field・Function・Transition・Port・Adapter・ABI・Test・Proof・BuildTarget → DomainType・Variant・Field・Function・Invariant・Port・Adapter・ABI・Config・BuildTarget | declared，extracted，inferred | 可（再帰） | `fn:kd_lighting_domain::decide` → `type:kd_lighting_domain::State` |
| `refines` | 詳細化した要求 → 元の要求 | Requirement → Requirement | declared | 不可 | `req:LGT-003.2` → `req:LGT-003` |
| `implements` | 実現する要素 → 要求または不変条件．「この要素がその要求・不変条件を実現する責務を持つ」と人が宣言したもの | DomainType・Variant・Field・Function・Transition・Invariant・Port・Adapter・ABI → Requirement・Invariant | declared | 不可 | `tr:lighting/T-068` → `req:LGT-003.2` |
| `verifies` | テスト・証明 → 検証対象．「検証することを意図している」と人が宣言したもの．合否は持たない（結果は `evidence-v0`） | Test・Proof → Requirement・Transition・Invariant・DomainType・Variant・Field・Function・Port・Adapter・ABI | declared | 不可 | `test:golden/lighting/S06` → `req:LGT-003.2` |
| `declares_transition` | 関数 → その関数が実行すると宣言された遷移（遷移メタデータ，E11-06） | Function → Transition | declared | 不可 | `fn:kd_lighting_domain::decide` → `tr:lighting/T-068` |
| `source_state` | 遷移 → 遷移前の状態 | Transition → Variant | declared，extracted | 不可 | `tr:lighting/T-068` → `variant:kd_lighting_domain::Mode::Fault` |
| `target_state` | 遷移 → 遷移後の状態 | Transition → Variant | declared，extracted | 不可 | `tr:lighting/T-068` → `variant:kd_lighting_domain::Mode::Off` |
| `triggered_by` | 遷移 → 遷移を起こすイベント | Transition → Variant | declared，extracted | 不可 | `tr:lighting/T-068` → `variant:kd_lighting_domain::Event::Reset` |
| `binds` | 外側の部品・境界 → それが接続する契約・関数・型 | Adapter・ABI → Port・Function・DomainType | declared，extracted | 不可 | `adapter:lighting/actuator-driver` → `port:lighting/actuator-contract` |
| `generated_from` | 生成物 → 生成の入力となった要素 | Artifact → 全種別 | declared，extracted | 不可 | （サンプルなし．E13-01で来歴から作る） |

- 許容されない始点/終点・信頼区分の組，未知の辺種別はスキーマ違反（検査器のコード `E-INVALID-EDGE`）である．
- `implements`・`verifies`・`refines`・`declares_transition` は `declared` に限る．仕様書 §16.1「コード内の呼び出しだけで要求の意味的対応を推測しない」による．呼出し関係（`depends_on`）を辿って要求との対応を推測した辺は書かない．
- `inferred` は `depends_on` に限り使える（例: 名前解決が一意に決まらない呼出しを候補として残す）．`inferred` の辺は影響分析で根拠経路として示す場合に信頼区分を併記する（E12-02）．
- 遷移の前後の状態とイベントは，型ではなくVariantを指す．このため `Mode::Fault` のバリアントの変更は，それを始点・終点とする遷移に逆向き探索で届く．
- 「辺がない」ことは「依存がない」ことを意味しない．解析した範囲で見つからなかっただけであり，解析しなかった範囲は §7 の `unknown` と `analysis_gaps` で明示する．

## 5. 安定IDとフィンガープリント

### 5.1 安定IDの規則

共通（MUST）:

1. 形式は `<種別の接頭辞>:<キー>`．ASCIIの英数字と `_ . : / { } < > , -` だけを使う．最大512文字．
2. キーは**論理名**から作る．行番号，列番号，ファイルの絶対パス，ファイル名の拡張子付きのパス，ユーザー名，ホスト名，時刻，実行ごとに変わる値（ハッシュマップの反復順・一時ディレクトリ名）を含めない．
   - スキーマ（`$defs/nodeId`）が検出するのは次の形だけである: 拡張子付きのパス（`.rs`・`.md` 等），`#L<数字>`，末尾の `:<数字>`（行番号），`/` で始まるキー（POSIXの絶対パス），`:<英字1文字>:/` を含むキー（Windowsのドライブ文字付きの絶対パス．例 `fn:C:/work/lib`），`//`（UNCパス等）．バックスラッシュ・`~`・空白は使える文字（規則1）に含まれないため，それだけで拒否される．
   - ユーザー名・ホスト名・時刻・一時ディレクトリ名・反復順は，形からは論理名と区別できないため，スキーマでは検出しない．書き手（抽出器）の責任とし，E11-03・E11-04の決定性のテスト（別の場所・2回の実行で同じ出力になること．ADR-0011 決定2）で確かめる．
3. Rustの要素は「定義しているcrate名（Cargoのパッケージ名の `-` を `_` にしたもの）＋定義位置のモジュールのパス」を使う．再エクスポート（`pub use`）のパスは使わない．ジェネリクスの型引数はキーに含めない．
4. 文書から作る要素は，その文書が定める安定ID（要求ID，遷移表の `row_id`，ゴールデン入力列の `scenario_id`）を使う．照明例題では，要求IDの枝番と遷移表の `row_id` は「削除しても再利用しない」と正本が定めている（`lighting.md` §6.1，§8）．
5. 同じ要素は，どの抽出器・どの実行でも同じIDになる．IDは同一性だけを表し，内容の変化はフィンガープリントで表す．
6. 位置（`location`）は同一性に使わない．`location.path` はリポジトリからの相対パス（POSIX区切り）とし，スキーマが絶対パス・`..` を拒否する．`line_start`/`line_end` は表示用であり，ID・フィンガープリント・差分の同一性判定に使わない．

種別ごとのキーは §3 の表のとおり．Transition のキーは遷移表の `row_id` とする．(状態, イベント, 条件) の組も遷移表の中で一意だが，条件の名前を変えただけで同一性が変わるため採らず，属性として持つ．遷移メタデータ（E11-06）は遷移表の `row_id` を参照する形を前提とする（仮定．§15）．

### 5.2 内容フィンガープリント

- 形式: `sha256:` ＋ 小文字16進64桁．入力のバイト列のSHA-256である．
- 区別: ノードのフィンガープリントは `sha256:` 接頭辞付き，グラフ内容ハッシュ（§8）は接頭辞なしの16進である．前者はグラフ文書の中の値，後者は他のIR（`evidence-v0` 等）からグラフ文書を指す値であり，表記は参照する側の形式に合わせた．
- 入力は種別ごとに定め（§3の表），**同一性に関わる情報（ID・位置・行番号）と表示だけの情報（名前・コメント・空白・書式）を含めない**．正規JSONは §8 の compact 形式（キー昇順，区切りに空白なし，非ASCIIはエスケープしない，UTF-8）とする．
- Requirement の入力は要求文（Unicode NFC，UTF-8）のバイト列とする．これは要求レジストリの `statement_sha256`（ADR-0012 決定2）と同じ定義であり，枝番の要求ではフィンガープリントは `sha256:` ＋ `statement_sha256` に一致する（`--lighting` で検査する）．このため，レジストリの指紋の検査（S6）と版の検査（B4）を通った本文の変更は，グラフでも同じノードのフィンガープリントの変化として現れる．検証方法（`verification`）・版（`version`）は属性として持つが入力に含めない（レジストリで版を上げるのは本文の変更だけであり，それと揃えるため）．親要求（`docs/planning/requirements.json`）も同じ規則で `text` から計算する．
- コードの要素（DomainType・Variant・Field・Function・Proof・BuildTarget 等）の入力は，抽出方式（ADR-0011: `syn` の構文木）に合わせて抽出器（E11-07）が定める．v0の原則は「コメント・空白・書式を除いたトークン列（属性・マクロ呼出しを含む）」であり，規則と抽出器の版を `extractors[].version` に結び付ける．異なる抽出器の版のフィンガープリントは比較しない（ADR-0007 決定5.6）．
- `null` は「計算していない」を表す．読み手は `null` を「変化なし」として扱ってはならない（`IMP-02` の保守的な扱い．差分での扱いはE12-01）．
- フィンガープリントが等しいことを同一性の根拠にしない（§5.3）．

### 5.3 改名・移動時の同一性（根拠のない同一視をしない）

同一性はIDの一致と明示的な移行情報（§5.4）だけで決める．名前の類似，フィンガープリントの一致，ファイル位置の近さ，`inferred` の情報で旧ノードと新ノードを同一視しない（仕様書 §16.3，§17.1）．

| 変更 | IDへの影響 | グラフでの扱い | 根拠 |
|---|---|---|---|
| 型名・関数名・バリアント名を変える（例: `Mode` → `RequestedMode`） | 変わる | 移行情報がなければ，旧IDのノードの削除と新IDのノードの追加として表す．中身が同じでも同一視しない | IDが論理名から作られるため．同一視の根拠がない |
| 上と同じ改名に，宣言された移行情報がある | 変わる | 新ノードの `supersedes` に旧IDと根拠を書く．差分（E12-01）はこれを根拠に改名と判定してよい | 人の宣言（`declared`）がある |
| ファイルを移動したが，モジュールのパスが変わらない（例: `#[path]` やモジュール構成の調整でRustのパスが同じ） | 変わらない | 同じノード．`location.path` だけが変わる | IDは言語上の論理名であり，ファイルの場所はIDに含まれない（§5.1の6）．同一視ではなく同じ論理名である |
| ファイルを移動してモジュールのパスが変わる（例: `a/mod.rs` の型を `b.rs` へ移し `crate::b::T` になる） | 変わる | 改名と同じ（移行情報がなければ削除＋追加） | 論理名が変わる．移動元と移動先の対応は推測しない |
| 再エクスポートの追加・削除だけ | 変わらない | 同じノード（定義位置のパスを使うため） | §5.1の3 |
| 要求IDの付け替え（枝番の変更） | 変わる | 削除＋追加．正本の規則で枝番は再利用しない | `lighting.md` §8 |
| 要求文の変更（IDは同じ） | 変わらない | 同じノードでフィンガープリントが変わる．レジストリでは `version` が上がり，属性の `version` も変わる | §5.2，ADR-0012 決定3・4 |
| 遷移表の行の内容の変更（`row_id` は同じ） | 変わらない | 同じノードでフィンガープリントが変わる | §5.2 |
| ゴールデン入力列のファイル名の変更（`scenario_id` は同じ） | 変わらない | 同じノード．`location.path` が変わる | IDは `scenario_id` から作る |
| 削除したIDを別の要素に再利用する | 同じIDになる | グラフは同じノードとして扱う（フィンガープリントで変化を表す）．要求ID・`row_id` は正本の規則で再利用しない．コードの名前の再利用は防げないため，差分では内容の変化として報告される | IDの規則の限界．§15に記録 |

### 5.4 移行情報（`supersedes`）

- ノードの `supersedes` は `{previous_id, evidence}` の配列で，「このノードは旧IDのノードを引き継ぐ」と人が宣言したことを表す．宣言の書き方（コード内の注記・移行表のファイル等）はE11-06・E12-01で決める．
- 規則（検査器の `E-SUPERSEDES`）: 旧IDのノードが同じ文書に残っていてはならない．旧IDと新IDの接頭辞（種別）は同じでなければならない．同じ旧IDを2つのノードが引き継いではならない．
- 移行情報はグラフの中では同一視を行わない．base/headの2つのグラフの対応付けはE12-01が行う．

## 6. 循環と探索

- グラフは**有向グラフであり，循環を許す**．再帰関数の `depends_on` の自己ループ，相互再帰（`f → g → f`），型とフィールドの相互参照（`Tree` が `children` を含み，`children` が `Tree` に依存する）は正しいグラフである．計画マニフェストのIssue依存（`docs/planning/`）がDAGであることと混同しない（仕様書 §16.3）．
- 例外として，`contains`（構造の親子．子の親は高々1つ）と `refines`（要求の詳細化）は循環してはならない（`E-STRUCTURE`）．その他の辺種別は循環してよい．
- グラフを辿る処理（到達可能性，影響伝播，根拠経路の列挙，陳腐化の判定）は**訪問集合（visited set）を使い，各ノードを高々1回だけ展開する**．経路を列挙する場合は，その経路上の訪問集合を使って単純経路（同じノードを2回通らない経路）に限る．再帰の深さに頼る実装（循環で停止しない実装）を書かない．E11-03は「循環を含むグラフで探索が停止する」ことを受入条件に持つ．
- 検査器の構造の循環検出（`_find_cycle`）も訪問集合を使う反復の深さ優先探索である．正例 `testdata/graph/schema-cases/valid-all-kinds.json` は自己ループと相互再帰と型・フィールドの循環を含み，自己テストで探索が停止することを確かめる．

## 7. 根拠・信頼区分・解析状態（GRF-02）

### 7.1 信頼区分（`origin`）

| 値 | 意味 | 例 |
|---|---|---|
| `declared` | 人が書いて管理する正本の宣言から得た | 要求文書の表，遷移表，ゴールデン入力列のヘッダ，遷移メタデータ，コード内の要求リンク，設計文書（ADR） |
| `extracted` | 解析した表現（構文・`cargo metadata`・生成物の来歴）から機械的に一意に得た | `struct` のフィールド，`use` と呼出しの名前解決が一意に決まる依存，crateの依存 |
| `inferred` | 推測（候補が複数あり得る） | 名前解決が一意でない呼出し |

ADR-0011 決定1により，v0の抽出器（E11-04，E11-07）は構文だけで解けない参照から推測の辺を作らず，`unknown`（§7.2）として報告する．したがってv0の抽出器は `inferred` を出力しない．`inferred` は，ADR-0011 §3 の条件で補助の抽出（rust-analyzer等）を足す場合に備えてスキーマに残す（正例 `valid-all-kinds.json` の1辺はスキーマの検査のためのもの）．

順序は `declared`・`extracted` ＞ `inferred` とする．`declared` と `extracted` の間に優劣は付けない（宣言は誤り得るし，抽出は解析範囲に依存する）．

### 7.2 解析状態（`analysis`）

- 辺の `unknown`: 「`from` が `to`（またはその先）に関係することは分かるが，正確な関係を解析で確定できなかった」．例: FFI越しの呼出しを ABI ノードへの `depends_on`（`unknown`，`ffi`）として残す．未解決の辺を黙って捨てない（仕様書 §16.2）．
- ノードの `unknown`: 「このノードから出る辺が欠けている可能性がある（中身を解析していない）」．読み手は，`unknown` のノードを経由する影響を「影響なし」としてはならない（`IMP-02`．伝播の規則はE12-02）．
- `unknown_reason` の値（閉じた列挙．追加は §10 のMINORの変更）: `macro_expansion`，`trait_dispatch`，`cfg_features`，`ffi`，`generated_code`，`foreign_language`（仕様書 §16.2の6種），`method_call_unresolved`（受け手の型が構文から分からないメソッド呼出し．`dyn` 経由は `trait_dispatch`），`path_unresolved`（型が見えない `Type::Variant` 形のパス等，構文から参照先を一意に決められないパス），`external_reference`（外部crate・外部traitへの参照，または解析範囲の外にあって解決しなかった呼出し），`not_yet_defined`（契約・実装がまだない），`not_analyzed`（抽出器の範囲外），`extractor_error`（抽出器が失敗した）．ADR-0011の語彙との対応は §7.6．

### 7.3 構成（`config`）と抽出器の版

- 1つの文書は1つの解析構成に対応し，`configuration` がそのConfigノードを指す．構成の中身（ターゲットトリプル・feature・cfg・プロファイル・ツールチェーン）はConfigノードの `attributes` に書く．構成は `cli` が `katadrive.toml` から解決して渡す（ADR-0007 決定2(e)）．
- 各辺は `config` に構成IDを持つ（`GRF-02`）．v0では文書の `configuration` と一致しなければならない（`E-CONFIG`）．複数構成を1文書に入れる形は §10 の将来の変更候補とする．
- 抽出器と版は `extractors` に書き，各根拠が `extractor` で参照する（未宣言の参照は `E-EXTRACTOR`）．
- ソースのコミットはグラフ文書に入れない．コミットと入力ハッシュは実行の証跡（`evidence-v0`，E23-03）がグラフ内容ハッシュ（§8）とともに記録する（`EVD-01`）．理由: コミットを入れると，意味の変わらないコミットでもグラフのバイト列とハッシュが変わり，生成物の陳腐化検査（`GEN-01`）が不要な再生成を求めるため．

### 7.4 解析範囲（`analysis_gaps`）

- 解析しなかった範囲を `{scope, reason, config, detail}` で明示する．`scope` はノードID（BuildTarget・Function・ABI 等）である．
- `analysis` が `unknown` のノードは，自身または `contains` の祖先が `analysis_gaps` の `scope` に含まれていなければならない（`E-GAP`）．これにより「未解析範囲を明示する」（`GRF-02`）を文書の整合性として検査できる．
- 構成ごとの解析範囲レポート（人向けの表示）はE11-05が `analysis_gaps` から作る．

### 7.5 根拠（`evidence`）

- 各辺は1件以上の根拠を持つ．根拠は `extractor`（抽出器ID），`method`（抽出方法．英小文字とハイフン），`source`（`path`，安定な `anchor`，表示用の行）からなる．
- `method` の値は抽出器が定める（スキーマは英小文字とハイフンの形だけを検査する）．本書で使う値: `requirement-registry`（要求レジストリ `requirements/*.yaml`．ADR-0012），`requirements-table`（要求文書の表．レジストリがない例題用），`specification-document`（要求仕様の本文），`transition-table`（遷移表），`golden-header`（ゴールデン入力列のヘッダ），`design-document`（ADR等の設計文書），`transition-metadata`，`requirement-link`，`rename-annotation`，`syn`（`syn` による構文解析），`syn-name-match`（`syn` の名前一致による参照の候補．v0の抽出器は出力しない．§7.1），`cargo-metadata`，`artifact-provenance`．ADR-0011の抽出方法との対応は §7.6．
- 根拠の表示（「任意の辺について根拠を表示できる」）はE11-05が行う．v0の文書はそのための情報を全ての辺に持つ．

### 7.6 ADR-0011（抽出方式）の語彙との対応

ADR-0011「影響」は，本書に `origin` の `declared`・`extracted`，抽出方法の `manual`・`cargo-metadata`・`syn`，`unknown` の理由（マクロ未展開・生成コード・受け手不明・外部参照・cfg未評価）を表せることを求める．本書の語彙との対応を次に示す．

| ADR-0011の語 | 本書の値 | 備考 |
|---|---|---|
| 抽出方法 `manual`（手書きメタデータ．意味の正本） | `origin: declared` と，宣言の種類ごとの `method`: `requirement-registry`，`requirement-link`，`transition-metadata`，`transition-table`，`golden-header`，`rename-annotation`，`design-document` | `manual` を1つの値にまとめず，根拠の表示（E11-05）で宣言の出所を区別できるよう細分した．`method` は自由な語彙なので，抽出器が `manual` を使ってもスキーマには違反しない |
| 抽出方法 `cargo-metadata` | `method: cargo-metadata`，`origin: extracted` | 同じ語 |
| 抽出方法 `syn` | `method: syn`，`origin: extracted` | 抽出器の版（`extractors[].version`）に `syn` の版を含める（ADR-0011 決定2） |
| マクロ未展開 | `unknown_reason: macro_expansion` | |
| 生成コード（`include!`・`build.rs`） | `unknown_reason: generated_code` | |
| 受け手不明（メソッド呼出し） | `unknown_reason: method_call_unresolved`（`dyn` 呼出しは `trait_dispatch`） | ADR-0011 §3 が挙げる `method_call_unresolved` と同じ語 |
| 型の見えないパス | `unknown_reason: path_unresolved` | ADR-0011 §3 が挙げる `path_unresolved` と同じ語 |
| 外部参照（外部crate・外部trait・未解決の呼出し） | `unknown_reason: external_reference` | |
| cfg未評価 | `unknown_reason: cfg_features` | 複数構成の扱いはE11-07 |

## 8. 正規化順序とシリアライズ

正規化（MUST．書き手は次の順序で出力する．検査器の `E-ORDER`）:

| 配列 | 順序 |
|---|---|
| `extractors` | `id` の昇順 |
| `nodes` | `id` の昇順 |
| `edges` | (`from`, `kind`, `to`) の昇順 |
| `edges[].evidence` | (`extractor`, `method`, `source.path`, `source.anchor`（なければ空文字列）, `source.line_start`（なければ0）) の昇順 |
| `nodes[].supersedes` | `previous_id` の昇順 |
| `analysis_gaps` | (`scope`, `reason`) の昇順 |
| Configの `features`，`cfg` | 昇順，重複なし |
| その他の属性の配列 | 正本での順序を保つ（例: 遷移の `updates` は左から順に適用する．`lighting.md` §6.1） |

文字列の比較はUnicodeのコードポイント順とする（IDはASCIIのため，バイト順と同じ）．

シリアライズ（MUST．`E-NONCANONICAL`）:

- UTF-8，BOMなし，改行はLF，末尾に改行1つ．
- オブジェクトのキーはコードポイントの昇順．インデントは空白2つ．キーと値の区切りは `": "`．非ASCII文字はエスケープしない．
- 数値は整数だけ（浮動小数点数・指数表記・NaNは `E-PARSE`）．同じオブジェクトの中でキーを重複させない（`E-PARSE`）．
- 文字列はUnicode NFCとする（`E-NFC`）．制御文字を含めない．
- 参照実装: Python の `json.dumps(doc, ensure_ascii=False, sort_keys=True, indent=2) + "\n"`（`check_graph.canonical_bytes`）．E11-03のRust実装は，同じ入力に対してこれとバイト一致しなければならない（自己テストで比較することを推奨する）．
- フィンガープリントの入力に使う正規JSONは compact 形式（`separators=(",", ":")`，キー昇順，非ASCIIをエスケープしない）とする．

グラフ内容ハッシュ: 正規シリアライズしたファイルのバイト列のSHA-256を，**接頭辞なしの小文字16進64桁**で表す．これは `evidence-v0` の `$defs/sha256`（`^[0-9a-f]{64}$`．`links[].graph_sha256` と `inputs[].sha256` が使う）と同じ表記であり，値をそのまま `graph_sha256` に書ける（自己テスト `test_digest_matches_evidence_v0_graph_sha256` で確かめる）．`impact-v0`・`evidence-v0`・生成物の来歴は，グラフをこのハッシュと `schema_version` で参照する（ADR-0007 決定2(a)，決定5.5）．`impact-v0`・生成物の来歴の形式はまだ定まっていないため，同じ表記を使うことを申し送る（§14）．検査器は `--digest` で表示する．

## 9. 整合性検査

JSON Schemaで表せる規則はスキーマに，表せない規則は検査器（E11-03ではグラフコア）に置く．エラーコードは負例ごとに区別する（E11-03の受入条件「重複ID・欠落参照・不正な辺の負例がそれぞれ別のエラーとして検出される」）．

| コード | 内容 | 検査する場所 | 負例 |
|---|---|---|---|
| `E-PARSE` | JSONとして読めない，重複キー，浮動小数点数，BOM | 検査器（読み込み） | `invalid-duplicate-json-key.json`，`invalid-float-attribute.json` |
| `E-SCHEMA` | 辺以外のスキーマ違反（必須キー，種別と接頭辞，IDの禁止パターン，絶対パス，版） | スキーマ | `invalid-id-line-number.json`，`invalid-id-file-path.json`，`invalid-id-windows-path.json`，`invalid-absolute-path.json`，`invalid-kind-prefix-mismatch.json`，`invalid-unknown-node-kind.json`，`invalid-schema-version.json` |
| `E-INVALID-EDGE` | 辺のスキーマ違反（未知の辺種別，許容されない始点/終点，許容されない信頼区分，根拠なし，`unknown` に理由なし） | スキーマ | `invalid-edge-endpoint.json`，`invalid-edge-kind.json`，`invalid-implements-inferred.json`，`invalid-edge-without-evidence.json`，`invalid-unknown-edge-without-reason.json` |
| `E-DUP-NODE` | ノードIDの重複 | 検査器 | `invalid-duplicate-node-id.json` |
| `E-DUP-EDGE` | (`kind`, `from`, `to`) の重複 | 検査器 | `invalid-duplicate-edge.json` |
| `E-DANGLING` | 存在しないノードへの参照（辺の始点・終点，`analysis_gaps.scope`，`configuration`） | 検査器 | `invalid-dangling-edge.json` |
| `E-CONFIG` | 辺・解析範囲の構成が文書の `configuration` と異なる | 検査器 | `invalid-config-mismatch.json` |
| `E-EXTRACTOR` | 未宣言の抽出器の参照，抽出器IDの重複 | 検査器 | `invalid-undeclared-extractor.json` |
| `E-SELF-LOOP` | `depends_on` 以外の自己ループ | 検査器 | `invalid-self-loop-refines.json` |
| `E-STRUCTURE` | `contains`・`refines` の循環，`contains` の親が2つ | 検査器 | `invalid-refines-cycle.json`，`invalid-contains-two-parents.json` |
| `E-GAP` | `unknown` のノードが解析範囲で覆われていない | 検査器 | `invalid-unknown-node-without-gap.json` |
| `E-SUPERSEDES` | 移行情報の不正（§5.4） | 検査器 | `invalid-supersedes-still-present.json` |
| `E-ORDER` | 正規順序でない | 検査器 | `invalid-unsorted-nodes.json` |
| `E-NONCANONICAL` | 正規シリアライズとバイト列が異なる | 検査器 | `invalid-noncanonical-format.json` |
| `E-NFC` | NFCでない文字列 | 検査器 | `invalid-not-nfc.json` |
| `E-COVERAGE` | （照明例題のサンプルだけ）要求・遷移・テストの網羅，フィンガープリント，宣言の辺が正本と一致しない | 検査器 `--lighting` | 自己テストで欠落・改変を作って確かめる |

負例のファイル名は `testdata/graph/schema-cases/`，期待するコードは同じディレクトリの `expected-results.json` にある．正例は `valid-all-kinds.json`（15種のノードと11種の辺を全て含む合成のfixture）と照明例題のサンプルである．

## 10. 版管理と互換性

ADR-0007 決定5を graph-v0 に適用する．

- `schema_version` は `0.1.0` から始める．仕様書 §16.1 の説明用の例は `"0.1"` だが，ADR-0007 決定5.1により3要素の形にする．
- 版0の間（`0.y.z`）:
  - `y`（MINOR）を上げる変更: 受理する文書の集合または意味が変わる変更．ノード種別・辺種別・`unknown_reason`・許容される始点/終点・信頼区分の追加と削除，必須キーの追加，IDの規則・フィンガープリントの入力・正規化の変更．**種別の追加も互換性のない変更として扱う**（読み手が知らない種別を無視すると影響分析が偽陰性になるため）．
  - `z`（PATCH）を上げる変更: 受理する文書の集合と意味を変えない変更（説明文・例の修正）．
  - 本ファイル `graph-v0.schema.json` は常に1つの `0.y` だけを受理する．`y` を上げるときは本ファイルを更新し，変更の理由を本書の変更履歴に書く（古い版はGitの履歴に残る）．
- `1.0.0` 以降はSemVerに従い，互換性のない変更で `MAJOR` を上げ，`graph-v1.schema.json` を別ファイルで追加する．古いファイルは削除しない．
- 読み手（`impact`・`generate`・`trace`・グラフコア）は，知らない `0.y`（版1以降は `MAJOR`）の文書を入力エラーとして拒否する．黙って読み替えない．入力エラーを「変更なし」「影響なし」「成功」として扱わない．
- 書き手は1つの版だけを書く．古い版への書き出しや自動移行は持たない．
- `impact` はbase・headの `schema_version` と抽出器の版が一致する場合だけ比較する（ADR-0007 決定5.6）．

変更候補（v0では入れない．必要になった時点で `0.2` として検討する）: 複数の構成を1文書に入れる形（辺ごとの `config` を複数にする），構成どうしの関係（featureの require/exclude），階層状態・並行状態（statechart）の明示，Artifact と Proof の属性の固定．

## 11. 照明例題の手書きサンプルグラフ

ファイル: `testdata/graph/lighting-sample.json`．`schema_version` 0.1.0，ノード174，辺597，解析範囲2．

| 内容 | 件数 | 正本（根拠のパス） | 備考 |
|---|---|---|---|
| Requirement（枝番） | 22 | `requirements/lighting.yaml`（要求レジストリ．ADR-0012） | E06-01の全要求（レジストリで全て `active`）．`text`・`verification`・`version` はレジストリの値．`refines` で親要求へ（根拠の `method` は `requirement-registry`）．人向けの `docs/requirements/lighting.md` §8 の表とレジストリの一致はレジストリの検査（ADR-0012 決定3の6，S8）が確かめる |
| Requirement（親） | 7 | `docs/planning/requirements.json` | LGT-001〜006，DDD-01 |
| Transition | 69 | `docs/requirements/lighting-transitions.csv` | E06-01の全遷移．`implements` は遷移表の requirements 列と一致．`source_state`・`target_state`・`triggered_by` は `Mode`・`Event` のVariantへ |
| Test | 16 | `testdata/golden/*.jsonl` のヘッダ | `verifies` はヘッダの `requirements` と一致（ADR-0007 決定6: ヘッダだけを読む）．判断オラクル（S01〜S13）は `decide` を，期限監視オラクル（M01〜M03）は期限監視アダプタを検証対象にも持つ（`testdata/golden/README.md` §1） |
| Invariant | 7 | `lighting.md` §3「不変条件の所有者」 | 所有者からの `implements` |
| Port・Adapter・ABI | 3・3・1 | `lighting.md` §3，§7 | ABIは `unknown`（`not_yet_defined`．E16-01） |
| BuildTarget・DomainType・Variant・Field・Function | 1・11・25・7・1 | ADR-0008 §1〜§3，ADR-0005 §2 C1．BuildTargetの `location` は `examples/cabin-lighting/domain/Cargo.toml` | **設計時のノード**（下記） |
| Config | 1 | `rust-toolchain.toml`（ツールチェーンの版） | `config:lighting-host`．ターゲットは仮に `x86_64-unknown-linux-gnu` とした（§15） |

- 事実: 照明例題のドメインcrate `kd-lighting-domain` は，E04-05で骨格だけが作られている（`examples/cabin-lighting/domain/`．`Cargo.toml` の `[package.metadata.katadrive]` は `layer = "domain"`，`src/lib.rs` は `#![no_std]` と `#![forbid(unsafe_code)]` だけで，型・関数はない．2026-12-07のdevelopで確認）．型・関数はE07-02で実装する．このため，BuildTarget以外のコード側のノード（DomainType・Variant・Field・Function）と，それらの辺はADR-0008・ADR-0005の設計から手で記述した．BuildTargetのノードは実在するパッケージを指す（`layer` 属性は `Cargo.toml` と一致）が，中身を解析していないため同じく `unknown` とした．根拠の `method` は `design-document`，`source` はADRの節である．これらのノードは `analysis: unknown`（`not_yet_defined`）とし，`build:kd-lighting-domain/lib` を `analysis_gaps` に載せた．モジュールのパス（crate直下に置くこと）は仮定である．
- 要求・遷移・テストのノードは正本（要求レジストリ・遷移表・ゴールデン入力列のヘッダ）から転記した．転記の誤りを避けるため，正本から値を写す部分は使い捨てのスクリプトで行い，コード側のノードと辺は手で書いた．転記の正しさは検査器の `--lighting`（正本を独立に読み直して突き合わせる）で確かめる．
- フィンガープリントは要求（要求文．枝番はレジストリの `statement_sha256` と一致），遷移（遷移表の列），テスト（ファイルのバイト列），構成（属性）について計算した．コード側のノードは `null`（未計算）である．
- E11-04（抽出器）は，抽出した要求・遷移・テストのノードと辺をこのサンプルと比べる．コード側のノードはE11-04の比較対象外であり，実装後に抽出したノードで置き換わる（IDの規則が同じなら同じIDになる見込み．推測）．
- 実装上の循環はこのサンプルには含まれない（照明例題の設計に再帰がないため）．循環は `valid-all-kinds.json` で扱う．

## 12. 過適合の机上確認（第2例題候補）

Issueのリスク「スキーマが照明例題に過適合する」に対し，E06-07（[`example-representativeness.md`](../evaluation/example-representativeness.md) §4）の候補X1（ABZ 2020 ELS），X3（BCS快適系の部分集合）の公開されている機能の概要（同文書の表の記述．原典の仕様本体は本Issueでは読んでいない）を，スキーマに机上で当てはめた．以下は全て推測である．

| 特徴（候補） | v0での表し方 | 判定 |
|---|---|---|
| 複数の状態機械（X1: 方向指示・ハザード・ロービーム等） | Transition のキーに状態機械名を含める（`tr:<machine>/<id>`）．状態は機械ごとの列挙型のVariant | 表せる |
| 機能間の干渉・共有アクチュエータ（X1） | 共有するPort・Adapterへの複数の `depends_on`／`binds`．逆向き探索で両機能に届く | 表せる |
| 構成パラメータ・バリアント（X1の構成3，X3のバリアント） | 構成ごとに別の文書（Configノード）．構成差分はbase/headの比較ではなく構成どうしの比較として扱う（E12-01） | 表せるが，構成どうしの制約（require・exclude）は表せない．§10の変更候補 |
| 階層状態・並行状態 | Variant の `contains` は Field だけを許す．階層は属性でしか表せない | 不足の可能性．§10の変更候補 |
| 要求IDの形式 | `req:` のパターンは英大文字・数字・ハイフン・ドット区切りの枝番 | 候補の要求IDの実際の形式は未確認．小文字を含む形式なら `0.2` でパターンを広げる |
| 時間の扱い（期限・周期） | 遷移・不変条件の属性（整数のms）．時間そのものはグラフの辺にしない | 表せる |

結論（推測）: 照明例題に固有の語（OFF・MANUAL等）はスキーマに入っていない．照明例題に寄せた部分は，ゴールデン入力列の `test:golden/<例題名>/<scenario_id>` の形と，`--lighting` の網羅性検査（例題専用．スキーマではない）だけである．階層状態と構成間の制約は，第2例題の導入時（E06-07 §5の判定）に `0.2` で見直す．

## 13. 仕様書 §16.1 の例との差分

| 項目 | 仕様書の例 | v0 | 理由 |
|---|---|---|---|
| `schema_version` | `"0.1"` | `"0.1.0"`，加えて `schema: "katadrive.graph"` | ADR-0007 決定5.1 |
| ID | `fn:lighting/decide`，`test:fault-reset` | `fn:kd_lighting_domain::decide`，`test:golden/lighting/S06` | crate名（ADR-0005）とRustのパス・正本のIDから作る（§5.1） |
| 辺の属性 | `origin` のみ | `origin`，`analysis`，`config`，`evidence`（抽出器・方法・場所） | `GRF-02`（根拠・抽出方法・構成・信頼区分，未解析範囲） |
| 追加の辺種別 | `depends_on`，`implements`，`verifies`，`declares_transition`，`binds`，`generated_from` | 左に加え `contains`，`refines`，`source_state`，`target_state`，`triggered_by` | Variant・Fieldと型の関係，要求の詳細化，遷移の前後状態とイベント（状態図の生成 `GEN-01` に必要） |
| 文書の付帯情報 | なし | `configuration`，`extractors`，`analysis_gaps` | 構成ID・抽出器版（`GRF-02`），未解析範囲の明示 |

## 14. 後続Issueへの申し送り

| Issue | 申し送り |
|---|---|
| E11-02（抽出方式．ADR-0011で決定済み） | 本PRで語彙を対応させた（§7.6）: `method` の `syn`・`cargo-metadata`，`unknown_reason` の `method_call_unresolved`・`path_unresolved`・`external_reference`．v0の抽出器は `inferred` を出さない（§7.1）．残り（コード要素のフィンガープリントの入力，トレイト実装のメソッドのキー）はE11-07へ |
| E11-07（Cargo metadataと構文解析による構造の抽出） | コード要素のフィンガープリントの入力（§5.2．`syn` のトークン列から作る規則）と，トレイト実装のメソッドのキー（`型のキー::{トレイトのパス}::名前`，§3）を `syn` で得られるか．抽出器の版に `syn` の版を含める |
| E11-03（グラフコア） | §8の正規化・シリアライズとバイト一致，§9の各コードを別のエラーとして返す，逆向き索引，訪問集合を使う探索（§6）．`testdata/graph/schema-cases/` を負例fixtureとして使える |
| E11-04（抽出器） | 要求・遷移・テストのノードと辺をサンプルと比較する．コード側のノードはサンプルの設計時ノードを置き換える |
| E11-05（根拠・解析範囲） | `evidence` の表示，`unknown_reason` の付与規則，`analysis_gaps` からの範囲レポート，改名で同一視しないことのテスト（§5.3） |
| E11-06（遷移メタデータ） | 遷移は遷移表の `row_id` で参照する前提（§5.1）．宣言から `declares_transition`・`source_state`・`target_state`・`triggered_by` を作れる形にする |
| E12-01（意味的差分） | 同一性はIDと `supersedes` だけ（§5.3，§5.4）．`fingerprint: null` を変化なしとしない．位置だけの変化の扱い |
| E12-02（影響伝播） | 辺の向きの規則（§4）．`unknown` のノード・辺の保守的な扱い（§7.2） |
| E13-01（生成物の来歴） | Artifact のキー（論理名）と `generated_from`．グラフ内容ハッシュ（§8）での参照 |
| E16-01（C ABI契約） | ABIノードのキー（公開シンボル名）と，ABI → Function・DomainType の `binds` を契約から作れるか．決まるまでサンプルのABIは `unknown` |
| E23-01（ADR-0012で決定済み）・E23-03 | 要求ノードはレジストリから作り，フィンガープリントは `statement_sha256` と一致させた（§3，§5.2）．`evidence-v0` の `links[].graph_sha256` にはグラフ内容ハッシュ（§8．接頭辞なしの16進）をそのまま書く．コミット・入力ハッシュは `evidence-v0` が記録する（§7.3） |
| `impact-v0`・生成物の来歴（E12系，E13-01） | グラフ内容ハッシュを参照するときは `evidence-v0` と同じ接頭辞なしの16進にする（§8） |

## 15. 仮定・未確認事項

| 仮定・未確認 | 確認方法 | 担当 |
|---|---|---|
| Rustのパス（crate名＋モジュールのパス）を `syn` で一意に得られる．トレイト実装のメソッドのキーの書き方（`{トレイトのパス}`）が実用になる．ADR-0011のスパイクでは，`syn` でモジュール・impl（trait名つき）を取得できた（`graph-extraction-spike.md` §4.2．推測: キーを組み立てられる見込み）が，本書のキーの形で出力したことはない（未確認） | 本番の抽出器のテスト | E11-07 |
| 遷移メタデータが遷移表の `row_id` を参照する | 宣言方式の設計 | E11-06 |
| 照明例題のサンプルのコード側ノード（モジュールのパス，型・関数の名前）はADR-0008の設計どおりになる | 実装後の抽出結果との比較 | E07-02，E11-04 |
| Configの `target`（`x86_64-unknown-linux-gnu`）はサンプル用の仮の値である．CIのランナーのホストトリプルと一致するかは確認していない | `katadrive.toml` の構成の決定 | E14-01 |
| 本書のPython参照実装の正規シリアライズを，Rustの実装でバイト一致させられる（`serde_json` の整形と差がある可能性．未確認） | グラフコアの実装と自己テスト | E11-03 |
| 削除したコードの名前の再利用は，同じIDとして扱われる（§5.3の最後の行）．これで影響分析に偽陰性が出ないか | 差分の設計と評価 | E12-01，E12-06 |
| 第2例題の候補の特徴（§12）は，E06-07の表の概要だけに基づく．原典の仕様は読んでいない | 第2例題の導入判定時 | E06-07 §5 |
| GitHub上のCI（`graph-schema.yml`）は，2026-12-07時点でランナーが割り当てられず未実行．同じコマンドをローカルで実行した | ランナーが利用可能になった後の実行結果 | E00系 |

## 16. 検査の実行

```sh
python3 -m pip install --require-hashes --no-deps -r scripts/graph/requirements.txt   # jsonschema・PyYAMLと依存（版とハッシュを固定）
python3 scripts/graph/check_graph.py --lighting --digest              # サンプルの検査（スキーマ・整合性・網羅性）
python3 scripts/graph/check_graph.py testdata/graph/schema-cases/valid-all-kinds.json
python3 -m unittest discover -s scripts/graph -p 'test_*.py' -v       # 正例・負例の自己テスト
```

終了コード: 0 = 合格，1 = 不合格，2 = 引数・ファイル・依存の誤り．

## 変更履歴

| 日付 | 版 | 内容 |
|---|---|---|
| 2026-12-07 | 0.1.0 | 初版（E11-01） |
| 2026-12-07 | 0.1.0 | PR #227 のレビュー対応（マージ前のため版は上げない）．グラフ内容ハッシュを接頭辞なしの16進にした（`evidence-v0` と一致）．ADR-0011の語彙に合わせ `unknown_reason` に3値を追加し，`method` を `syn` 等にした（§7.6）．要求ノードを要求レジストリ（ADR-0012）から作り，フィンガープリントを `statement_sha256` と一致させた．IDのWindows形式の絶対パスを拒否した．照明例題のドメインcrateが骨格として存在することを反映した |

## 参考

- KataDrive仕様書 v0.2 §16，§17.1（`docs/katadrive_agent_spec_v0.2.md`）
- JSON Schema Draft 2020-12．スキーマの `$schema` にはメタスキーマの識別子 `https://json-schema.org/draft/2020-12/schema` を書いた．本Issueでは仕様の原文をWebで読み直していない（未確認）．スキーマ自体の妥当性と検証は Python の `jsonschema` 4.26.0 の `Draft202012Validator`（`check_schema` と `iter_errors`）で確かめた（2026-12-07）
