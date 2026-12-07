# グラフ抽出方式の比較調査とスパイク

状態: 初版（2026-12-07）．Issue E11-02（#90）の成果物．要求ID: `GRF-01`，`GRF-02`，`ABS-01`．判断は [ADR-0011](../adr/0011-graph-extraction.md) を正とし，本書はその根拠となる試行結果を置く．本番の抽出器（E11-04，E11-07）は本書の範囲外である．

## 1. 目的と範囲

- 目的: 意味的依存グラフ（仕様書§16）を作るための抽出方式の候補を，同じ小さなRustコードに対して実際に動かして比べ，v0で採用する組み合わせと将来の移行条件を決める材料にする．
- 候補（Issue Scope）: (M1) 手書きメタデータ，(M2) `syn` による構文解析，(M3) `cargo metadata`，(M4) rustdoc JSON，(M5) rust-analyzer の SCIP 出力．
- 評価軸（Issue Scope）: 取得できるノード・辺，マクロ・trait dispatch・cfg/features・FFI・生成コードへの対応，決定性，ツールチェーン固定との相性，保守負担，ライセンス．
- 対象外: 本番の抽出器実装（E11-04，E11-07），グラフスキーマ（E11-01），遷移メタデータの宣言方式（E11-06），要求レジストリの形式（E23-01）．スパイクで使った手書きメタデータの書式とID体系は使い捨てであり，これらのIssueの決定を先取りしない．

## 2. 試行の対象（ベースラインBの代替）

- 事実: Issue Scopeは「ベースラインBのコードを対象にした試行」を求めるが，ベースラインB（E05-03，#61）は2026-12-07時点でdevelopにマージされていない（Issue #61はOPEN，`git ls-tree -d origin/develop benchmarks` の出力が空であることで確認）．
- 対応: 仕様書§5の照明例題の型（`Brightness`，`Mode`，`Event`，`Command`，`decide`）を模した小さなcrate `lighting-standin` を使い捨てとして作り，`spikes/e11-02-graph-extraction/fixture/` に置いた．プロダクトコードでもベースラインBでもない．
- 評価軸を試すため，次の要素を意図的に入れた（括弧内はファイル）．
  - マクロ: `macro_rules! fault_reasons` が `FaultReason` enumとその `code()` メソッドを生成する（`src/domain.rs`）
  - cfg/features: `#[cfg(feature = "welcome")]` の `Mode::Welcome`，`Event::RequestWelcome` と，同じcfgを持つ `match` 腕（`src/domain.rs`）．Welcomeモード追加（仕様書§20.1）を模した
  - trait dispatch: 出力Port `OutputPort` と2つの実装，`&mut dyn OutputPort` 経由の呼出し（`src/shell.rs`）
  - FFI: `extern "C"` の輸出関数と，C側から供給される関数の輸入宣言（`src/ffi.rs`）
  - 生成コード: `build.rs` が `OUT_DIR` に書いた定数を `include!` で取り込む（`build.rs`，`src/lib.rs`）
  - テスト: `tests/fault_reset.rs` の2つの `#[test]`．doc commentに `Verifies: LGT-003` を書いた
  - 要求の記載: `decide` のdoc commentに `Requirement: LGT-003`，`match` 腕の直前に通常のコメント `// @req LGT-003`
- 制限: 規模は約200行で，ベースラインBの実際の書き方（タプルの `match`，状態の分割，モジュール構成）と一致する保証はない．ベースラインBのマージ後に同じスクリプトを再実行する（§9）．

## 3. 方法と再現手順

- スパイクのコード: `spikes/e11-02-graph-extraction/`（使い捨て．Issue Deliverablesの「別ディレクトリ」）
  - `probes/syn-probe/`: `syn` 3.0.10で `src/lib.rs`（`mod x;` を辿る）と `tests/*.rs` を読み，ノード・辺・`unknown` をソートしたJSONで出す
  - `probes/scip-probe/`: `rust-analyzer scip` が書いた `index.scip` を `scip` crate 0.10.0で読み，ソートしたJSONにする（絶対パスの `project_root` は `<root>` に置き換える）
  - `scripts/spike_tools.py`: 各方式の生出力を正規化・要約する．手書きメタデータ（`fixture/katadrive-meta.toml`）を `syn-probe` の出力と突き合わせる
  - `scripts/run-spike.sh`: fixtureをリポジトリ外の2か所（別の絶対パス・別のディレクトリ名）へ複製し，各方式を各場所で2回ずつ実行して，生出力と正規化出力のSHA-256を比べる
- 再現手順（リポジトリのルートで）:

  ```sh
  rustup component add rust-analyzer --toolchain 1.97.1   # 初回のみ
  spikes/e11-02-graph-extraction/scripts/run-spike.sh <出力ディレクトリ>
  ```

  前提: `rust-toolchain.toml` の版（1.97.1）がrustupで入っていること，Python 3.11以上（`tomllib`），`shasum`．スクリプトは複製先がリポジトリ外になるため `RUSTUP_TOOLCHAIN` を `rust-toolchain.toml` から読んで固定する．probe crate の依存は `probes/Cargo.lock` で固定し `--locked` で構築する．
- 実行環境（今回の記録）: macOS 26.5（arm64），rustc/cargo/rust-analyzer 1.97.1，Python 3.14.2．ADR-0006は証跡用のビルドをx86_64 Linuxとしており，本スパイクは開発者のmacOS上の参考実行である．
- 証跡: `evidence/experiments/graph-extraction/2026-12-07-e11-02-extraction-spike/`（`record.md`，`out/`，`logs/`，`SHA256SUMS`）

## 4. 方式ごとの試行結果

以下の「事実」はすべて今回の実行で観測したものである（証跡 `out/` の該当ファイルを括弧内に示す）．

### 4.1 M1: 手書きメタデータ（＋M2との突き合わせ）

- 事実（`out/manual.json`）: 要求リンク3本（`implements` 1，`verifies` 2）と遷移3件（Fault→Fault，Fault→Off，Off→Welcome）を宣言として読み，全シンボル参照が `syn-probe` の出力に存在することを確かめた．各遷移について，宣言した遷移元・イベントの両方を含む `match` 腕を `syn-probe` の出力から見つけた（`syntactic_arm_found: true`）．Welcome遷移の宣言のcfgと，対応する腕の `#[cfg(feature = "welcome")]` が一致した．
- 事実（`out/manual-negative.json`，終了コード1）: 存在しない関数 `fn:domain::decide_v0` への参照（`missing_reference`）と，遷移IDの重複（`duplicate_id`，2件）を検出した．これは `GRF-01` の「孤立参照・重複IDの検出」に当たる検査を，抽出の段階でも行えることを示す．
- 取得できない情報: 宣言しなかった関係はすべて得られない．宣言とコードの意味が一致していること（例: 腕の本体が本当に `Mode::Off` を返すか）は，腕の存在の確認だけでは分からない（推測: 本体の解釈はE11-04・E11-06で扱う）．

### 4.2 M2: `syn` による構文解析

- 事実（`out/syn.json`）: ノード45，辺47，`unknown` 21件，`match` 式3件を出した．
  - 得られたもの: モジュール，struct，enum，バリアント（cfg属性を文字列として保持），関数，impl（trait名つき），trait，`extern "C"` の輸出関数と輸入宣言，`macro_rules!` の定義，テスト関数（`#[test]`），doc commentの `Requirement:`／`Verifies:` タグ，`match` 腕のパターンと腕ごとのcfg属性，関数から同じcrateのバリアント・関数への名前一致による参照（`refers`／`calls`，`status: name_match`）
  - `unknown` として報告したもの: マクロ呼出しの未展開（`fault_reasons!`，`include!`，`assert_eq!`．計6），型が見えない `Type::Variant` 形のパス（`FaultReason::ActuatorFailed` 等．計3），受け手の型が分からないメソッド呼出し（`port.apply(..)` 等．計3），外部・未解決の呼出し（`Ok`，`Brightness::try_from` 等．計8），外部trait（`TryFrom`．1）
- 事実: 通常のコメント `// @req LGT-003` は `syn` の構文木に残らず，取得できなかった．doc comment（`///`）は属性として取得できた．
- 事実: cfgは評価しない．`Mode::Welcome` は構成にかかわらずノードになり，cfg属性が付いていることだけが分かる．
- 事実（保守負担）: 最初に `syn` 2系の書き方で `ItemImpl::trait_` を3要素のタプルとして書いたところ，3.0.10では2要素であり型エラーになった．メジャー版の更新で抽出器の修正が要る例である．

### 4.3 M3: `cargo metadata`

- 事実（`out/cargo-metadata.json`）: crate，feature（`default`，`welcome`），ビルドターゲット（lib，test `fault_reset`，`custom-build`）と各ターゲットのソースパス，依存crateの一覧が得られた．`--format-version 1` を指定した．
- 取得できない情報: crate内の型・関数・遷移・テスト関数など項目単位の情報はない．`build.rs` があることは分かるが，それが何を生成するかは分からない．
- 事実: 生出力には絶対パスが7か所あった（`workspace_root`，`manifest_path`，`src_path` 等）．正規化でcrate相対に変換した．

### 4.4 M4: rustdoc JSON

- 事実（`logs/rustdoc-stable-no-bootstrap.log`）: 固定した安定版1.97.1で `--output-format json` を指定すると，「`-Z unstable-options` が必要」として終了コード101で失敗した．`RUSTC_BOOTSTRAP=1` と `-Z unstable-options` を付けると出力できた（`logs/*/rustdoc-*.log`）．
- 事実（`out/rustdoc-default.json`，`out/rustdoc-welcome.json`）: `format_version` は57だった．E02-03の机上実験（rustc 1.98.0）では60と記録されており（[`traceability-impact.md`](landscape/traceability-impact.md) §4.7），ツールチェーンの版で形式の版が変わる．
  - 得られたもの: マクロ展開後の項目（`FaultReason`，その2バリアントと `code()`），生成コードの `REASON_CODES`（`include!` 先），`OutputPort` の実装型の一覧（`NullPort`，`RecordingPort`），derive由来のimpl，`extern "C"` の関数2つ．`--document-private-items` で非公開項目も出た
  - 取得できないもの: 関数本体（関数項目のキーは `generics`，`has_body`，`header`，`sig` だけ），したがって `match` 腕・呼出し・参照はない．統合テスト（`tests/`）の関数は出ない．cfgは実行時の構成1つ分だけで，`welcome` を有効にした実行でだけ `Welcome` 系のバリアントが出た．
  - 生成コードの `REASON_CODES` のspanは `target/debug/build/<hash>/out/reason_table.rs` を指し，生出力には絶対パスが3か所あった（ツールチェーン内の `.rmeta` 等）．

### 4.5 M5: rust-analyzer の SCIP 出力

- 事実（`out/tool-versions.txt`）: rust-analyzerはrustupのコンポーネントとして `rust-toolchain.toml` と同じ1.97.1が入り，`rust-analyzer 1.97.1 (8bab26f4 2026-07-14)` だった．`rust-analyzer scip <dir>` で `index.scip` を書いた．
- 事実（ローカルの `rust-analyzer --help` の記載）: サブコマンドとそのフラグは安定性の保証がなく，予告なく削除・変更され得ると書かれている．
- 事実（`out/scip-default.json`，`out/scip-welcome.json`）:
  - 得られたもの: マクロ生成の `FaultReason` とそのバリアント（定義位置はマクロ呼出しの行），trait・trait method・各implのメソッド（シンボル名に `impl#[RecordingPort][OutputPort]apply()` の形で実装元が入る），テスト関数，`extern "C"` の関数，参照の出現（232件．うち `enclosing_range` を持つもの98件）
  - `step` 内の `port.apply(..)` の参照はtraitのメソッド `OutputPort#apply()` を指し，どの実装が呼ばれるかは分からない（dyn dispatchの解決はない）
  - `relationships`（`is_implementation` 等）は0件だった．実装とtraitの関係はシンボル文字列の中にしか現れない
  - マクロが生成した `FaultReason::code()` はシンボルとして現れなかった
  - 生成コードの `REASON_CODES` は参照されるが，定義のある文書（`OUT_DIR`）はインデックスに含まれなかった
  - テスト関数は `#[test]` かどうかの区別がなく，テストのcrateと本体の `crate/` が同じシンボルになる重複が警告された（`logs/*/scip-default.log`）
  - cfgは1回の実行で1構成．`--config-path` に `{"cargo":{"features":["welcome"]}}` を渡した実行でだけ `Mode#Welcome#` 等が現れた
- 事実: `index.scip` の読み取りには `scip` と `protobuf` のcrateが要った（probeの依存は計24 crate）．生の `index.scip` は `project_root` に絶対パスを含む．

### 4.6 試していない候補

- tree-sitter-rust，`ra_ap_syntax`（rust-analyzerの構文crate）: `syn` と同じ構文解析の層であり，今回は試していない（未確認）．E02-03は sphinx-codelinks・StrictDoc がtree-sitter，lobster-rust が `ra_ap_syntax` を使うと記録している．
- 事実（crates.io API，2026-12-07確認）: `ra_ap_syntax` は0.0.x系で309版があり，直近は0.0.367〜0.0.370が2026-11-30〜2026-12-07に出ている．1.97.1で使えるのは `rust-version` 1.95の0.0.349（2026-08-24）までで，最新の0.0.370とは差がある．`syn` は3.0.0が2026-07-18，3.0.10が2026-11-09で，`rust-version` は1.71．

## 5. 取得できない情報の一覧（評価軸ごと）

○: 得られた，△: 一部または条件付き，×: 得られない．根拠は§4．

| 情報 | M1 手書き | M2 syn | M3 cargo metadata | M4 rustdoc JSON | M5 RA SCIP |
|---|---|---|---|---|---|
| 要求リンク（Requirement–Function/Test） | ○（宣言したもの） | △ doc commentのタグだけ．通常コメントは× | × | △ doc文字列は出るが統合テストは× | × |
| 型・バリアント・関数のノード | △（宣言したもの） | ○（マクロ生成分は×） | × | ○（公開・非公開，マクロ展開後） | ○（マクロ生成のメソッドは×） |
| 遷移（`match` 腕） | ○（宣言したもの） | △ パターンとcfgは○，意味の解釈は× | × | × 関数本体なし | △ 出現位置のみ，腕の単位はない |
| 関数→関数・バリアントの参照 | × | △ 同じcrate内の名前一致のみ | × | × | ○ 名前解決済みの参照 |
| マクロ（`macro_rules!`） | × | × 未展開を `unknown` で報告 | × | ○ | △ 型・バリアントは○，生成メソッドは× |
| trait dispatch（`dyn`） | × | × 受け手不明を `unknown` で報告 | × | △ 実装型一覧のみ，呼出し側は× | △ traitメソッドまで．実装は特定しない |
| cfg/features | ○（宣言したもの） | △ 属性を記録，評価しない | ○ feature一覧（項目との対応は×） | △ 実行ごとに1構成 | △ 実行ごとに1構成 |
| FFI（`extern "C"`） | × | ○ 輸出・輸入を区別 | × | ○ | △ 関数は出るがABIの区別はない |
| 生成コード（`build.rs`＋`include!`） | × | × `unknown` で報告 | △ `build.rs` の存在のみ | ○（spanは `target/` 内） | △ 参照のみ，定義文書なし |
| テスト関数 | ○（宣言したもの） | ○ `#[test]` を識別 | △ テストターゲット単位 | × | △ 関数は出るがテストの区別なし |
| Config・BuildTarget | × | × | ○ | × | × |

## 6. 決定性

- 事実（`out/determinism.tsv`）: 同じ場所での2回の実行は，全方式で生出力・正規化出力とも同じハッシュだった．別の場所（別の絶対パス・ディレクトリ名）との比較では次のとおり．

| 出力 | 2場所×2回で一致 | 備考 |
|---|---|---|
| `syn.json`（M2） | 一致 | 生出力が既にcrate相対パス |
| `manual.json`，`manual-negative.json`（M1） | 一致 | |
| `cargo-metadata.raw.json`（M3生） | 不一致 | 絶対パスを含む |
| `cargo-metadata.json`（M3正規化） | 一致 | |
| `rustdoc-*.raw.json`（M4生） | 不一致 | 絶対パスを含む |
| `rustdoc-*.json`（M4要約） | 一致 | |
| `index-*.scip`（M5生） | 不一致 | `project_root` が絶対パス |
| `scip-*.dump.json`，`scip-*.json`（M5正規化） | 一致 | |

- 推測: どの方式も，絶対パスを除いて項目をソートすれば，同じツール版・同じ入力では同じ出力になる．ただしM4とM5はツールチェーンの版で出力形式・内容が変わり得る（M4は `format_version` の違いを確認済み）ため，決定性は「ツールの版を固定したうえで」の性質である．
- 未確認: x86_64 LinuxとmacOSの間での一致，並列度（M5の `--num-threads`）を変えた場合の一致，大きなcrateでの一致．

## 7. ツールチェーン固定と不安定なAPIへの依存

| 方式 | 安定版1.97.1だけで動くか | 不安定なAPI・フラグへの依存 | 版の固定方法 |
|---|---|---|---|
| M1 手書き | 動く（Rustツールチェーンを使わない） | なし | 書式の版はE11-06・E23-01が定める |
| M2 syn | 動く | なし（`syn` は安定版のライブラリ．`rust-version` 1.71） | `Cargo.lock` で `syn` の版を固定．構文の追加には `syn` の更新が要る |
| M3 cargo metadata | 動く | なし（`--format-version 1` を指定） | ツールチェーンの固定（`rust-toolchain.toml`）に従う |
| M4 rustdoc JSON | 動かない．`RUSTC_BOOTSTRAP=1` で安定版の制限を外す必要がある | あり（`-Z unstable-options --output-format json`）．形式の版が1.97.1で57，1.98.0で60 | ツールチェーンと同時に固定するしかない．`RUSTC_BOOTSTRAP` の常用はADR-0006の固定の趣旨に反する（推測） |
| M5 RA SCIP | 動く（rustupのコンポーネントがツールチェーンと同じ版） | あり（CLIのサブコマンドに安定性の保証がないと明記） | `rust-toolchain.toml` の版に従うが，CLIと出力の内容は版ごとに変わり得る |

- 事実（検索要約，2026-12-07確認）: rustdoc JSONの追跡Issue（rust-lang/rust#76578）は未完了（unstable）であり，安定化の時期は確認できなかった．

## 8. 保守負担とライセンス

| 方式 | 追加の依存 | ライセンス（確認方法） | 保守負担（推測を含む） |
|---|---|---|---|
| M1 | なし（TOML等の読み取りのみ） | － | 宣言の記述負担．宣言とコードの食い違いは突き合わせ検査で見つける |
| M2 | `syn`，`proc-macro2`，`quote`（probeでは16 crate．`serde_json` を含む） | `syn`・`proc-macro2`・`quote` は MIT OR Apache-2.0（`cargo metadata` の `license`） | メジャー版でAPIが変わる（§4.2で実際に修正）．対象の書き方ごとの抽出規則を自分で保守する |
| M3 | なし（cargoのサブコマンド） | － | 小さい |
| M4 | 出力の型に `rustdoc-types` 等を使う場合はその版の追随 | Rust本体と同じ（E02-03の記録） | ツールチェーンを上げるたびに形式の版に追随する |
| M5 | rustupのコンポーネント，`scip`・`protobuf`（probeでは24 crate） | rust-analyzer: MIT OR Apache-2.0，`scip`: Apache-2.0，`protobuf`: MIT（`cargo metadata` の `license`，rust-analyzerはE02-03の記録） | CLIが不安定．1回の実行が約2秒（他は1秒未満，`out/timings.tsv`．小さなcrateでの参考値）．重複シンボル等の既知の問題がある |

## 9. 結論（ADR-0011への入力）

- v0の組み合わせとして，M1（手書きの要求リンク・遷移メタデータ）を意味の正本にし，M3（Config・BuildTarget）とM2（`syn` による型・バリアント・関数・impl・テスト・cfg属性・`match` 腕の位置の取得と，M1との突き合わせ）を加える組み合わせが，安定版だけで動き，2場所×2回で同じ出力になった．マクロ・`include!`・メソッド呼出しなど構文だけで解けないものは `unknown` として報告できた（`GRF-02` の「未解析範囲の明示」）．
- M4は安定版で動かないため，v0では採用しない．M5は名前解決済みの参照を得られる唯一の候補だが，CLIが不安定でdyn dispatchとcfgの多構成は解決しないため，v0の正本にはせず，将来の補助（`unknown` を減らす）候補として残す．
- 再実行の条件: ベースラインB（E05-03）がマージされたら，fixtureをベースラインBのコピーに替えて同じスクリプトを実行し，§5の表と `unknown` の件数を更新する（担当はE11-07とする提案．ADR-0011「仮定」）．

## 10. 未確認事項・既知の制限

- ベースラインBそのものでは試していない（§2）．
- tree-sitter-rust と `ra_ap_syntax` は試していない（§4.6）．
- 別担当によるスパイクの再現実行（Issue Verification Plan）は未実施である．
- 実行はmacOS（arm64）だけで，x86_64 Linux（ADR-0006の証跡用ホスト）では実行していない．
- 大きなcrate・ワークスペース（複数crate）での時間と決定性は測っていない．
- M5の `enclosing_range` がどの参照に付くかの規則は調べていない（98/232件という観測だけ）．
- `syn-probe` の名前一致による解決は，同名の型・関数が複数あると誤る（同名関数は `call_ambiguous` として報告するが，バリアントの同名は検査していない）．本番の抽出器（E11-07）で扱う．

## 11. 出典

- 仕様書 `docs/katadrive_agent_spec_v0.2.md` §3，§4，§5，§16，§20.3，§21
- [ADR-0007](../adr/0007-engineering-toolchain-architecture.md)，[`toolchain-dataflow.md`](../architecture/toolchain-dataflow.md)（E04-06）
- [`traceability-impact.md`](landscape/traceability-impact.md) §3〜§4.7（E02-03．rust-analyzer・SCIP・rustdoc JSON・cargo-semver-checksの確認結果，確認日2026-12-07）
- [`build-reuse-integrate.md`](build-reuse-integrate.md) F-09（パーサは再利用），NG-05
- [ADR-0006](../adr/0006-toolchain-and-target.md)（ツールチェーンの固定）
- rust-analyzer — https://rust-analyzer.github.io/ （確認日2026-12-07．CLIの記載はローカルの `rust-analyzer --help`，版1.97.1で確認）
- SCIP Code Intelligence Protocol — https://github.com/sourcegraph/scip （確認日2026-12-07．crateのリポジトリ記載は `https://github.com/scip-code/scip`，`cargo info scip` で確認）
- rustdoc JSON の追跡Issue — https://github.com/rust-lang/rust/issues/76578 （確認日2026-12-07．状態は検索要約による．1.97.1のエラーメッセージもこのIssueを案内する）
- RFC 2963 rustdoc JSON — https://rust-lang.github.io/rfcs/2963-rustdoc-json.html （確認日2026-12-07．検索要約のみ）
- cargo-semver-checks — https://github.com/obi1kenobi/cargo-semver-checks （本書では新たに確認していない．E02-03の記録による）
- crates.io API（`syn`，`ra_ap_syntax`，`scip`，`tree-sitter-rust` の版と日付）— https://crates.io/api/v1/crates/ra_ap_syntax ほか （確認日2026-12-07）
