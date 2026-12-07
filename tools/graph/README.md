# kd-graph — 意味的依存グラフのコア

状態: 初版（2026-12-07）．Issue E11-03（#91）の成果物．要求ID: `GRF-01`（関連: `GRF-02`）．抽出器v0(b)（§9，`src/extract/`）はIssue E11-07（#174）の成果物（要求ID: `GRF-01`，`GRF-02`）．

グラフ文書の契約（スキーマv0，正規化順序，シリアライズ，エラーコード）は [`docs/architecture/graph.md`](../../docs/architecture/graph.md) と [`docs/schemas/graph-v0.schema.json`](../../docs/schemas/graph-v0.schema.json)（E11-01）が定める．本crateはその読み書き・正規化・整合性検証・逆向き索引・探索の実装である．配置はADR-0005 §2のC4（`tools/graph/`，`kd-graph`，`layer = "host-tool"`，`target = "host"`）に従う．ソースコードからの抽出のうち，`cargo metadata` と `syn` による型・関数・構成の抽出（E11-07）を `extract` モジュールに置く（§9）．要求リンク・遷移メタデータ・テストリンクからの抽出（E11-04）は含まない．

## 1. 構成

| モジュール | 内容 |
|---|---|
| `json` | 厳格なJSONの読み込み（UTF-8，BOMなし，重複キー・浮動小数点数・NaN・Infinityを `E-PARSE`）と，正規シリアライズ（graph.md §8）・compact形式（フィンガープリントの入力）の書き出し |
| `schema` | JSON値から型付きの文書（`Document`）への変換と，スキーマの規則の検査（`E-SCHEMA`，辺は `E-INVALID-EDGE`）．正規表現エンジンを使わず，スキーマの `pattern` を1つずつ手で書いた（`ids`） |
| `model` | 型付きの文書（ノード15種・辺11種・根拠・解析状態・解析範囲）と，正規順序への並べ替え（`Document::normalize`），JSON値への変換 |
| `validate` | スキーマで表せない整合性検査（graph.md §9の `E-DUP-NODE`〜`E-NFC`） |
| `traverse` | 順方向・逆方向の索引（`GraphIndex`）と，訪問集合を使う探索（到達可能集合，最短経路，上限付きの単純経路の列挙），構造の循環検出 |
| `sha256` | SHA-256（FIPS 180-4）．フィンガープリントとグラフ内容ハッシュに使う |
| `extract` | 抽出器v0(b)（E11-07）．`cargo`（`cargo metadata` の読み込みとfeatureの閉包），`cfg`（cfg述語の3値評価），`rust`（`syn` による2パスの構文抽出と名前解決）．規則は§9 |
| `main.rs` | コマンド `kd-graph`（§3） |

主なAPI（`src/lib.rs`）:

| 関数 | 内容 |
|---|---|
| `read_document(bytes)` | 読み込み＋スキーマ検査（整合性は検査しない） |
| `check_bytes(bytes)` | 保存されたファイルの完全な検査（graph.md §9の全コード．スキーマ違反があればそこで止める点は参照実装と同じ） |
| `Document::normalize()` / `Document::to_canonical_bytes()` | 正規順序への並べ替え／正規化したバイト列 |
| `normalize_bytes(bytes)` | 任意の順序・書式のグラフを正規形にし，結果を `check_bytes` で検査してから返す |
| `check_document(&doc)` | 抽出器等が組み立てた文書を正規化して検査する |
| `graph_digest(bytes)` | グラフ内容ハッシュ（接頭辞なしの16進64桁．`evidence-v0` の `links[].graph_sha256` と同じ表記） |
| `fingerprint(input)` / `requirement_fingerprint(text)` | ノードのフィンガープリント（`sha256:<16進>`） |
| `GraphIndex::{outgoing, incoming, reachable, shortest_path, simple_paths}` | 索引と探索 |

## 2. 決定性の方針

同じ内容のグラフは，ノード・辺・根拠・抽出器を作った順序，ハッシュマップの反復順，作業ディレクトリ，実行の回に関係なく，同じバイト列になる（受入条件1）．そのために次を守る．

- 内部の集合・写像は `BTreeMap`・`BTreeSet` だけを使う．`HashMap`・`HashSet` を使わない（Issueのリスク「ハッシュマップの反復順など非決定性の混入」）．
- 正規化は内容だけをキーにした安定な並べ替えである．graph.md §8のキーが等しい要素（重複）は，要素全体のcompact JSONで順序を決める．重複は消さず，検査で `E-DUP-NODE`・`E-DUP-EDGE` として報告する．
- 出力に時刻・環境変数・ファイルのパスを入れない．ライブラリは時計・環境を読まない．コマンドのメッセージに出すファイル名は，コマンドラインで与えられた文字列そのままである（絶対パスを与えた場合だけ絶対パスが出る）．グラフ文書のパスはスキーマがリポジトリ相対に限っている．
- オブジェクトのキーは `BTreeMap<String, _>` の順（UTF-8のバイト順＝コードポイント順）で書く．Pythonの `sort_keys=True` と同じ順序である．

## 3. コマンド

```sh
cargo run -p kd-graph -- check [--digest] FILE...      # graph.md §9の全検査
cargo run -p kd-graph -- normalize INPUT [-o OUTPUT]   # 正規形を書く（既定は標準出力）
cargo run -p kd-graph -- digest FILE...                # 正規形のファイルのグラフ内容ハッシュ
cargo run -p kd-graph -- extract [OPTIONS]             # 抽出器v0(b)（§9.1）．正規形を書く（既定は標準出力）
```

終了コード: 0 = 成功，1 = グラフが規則に違反する，2 = 引数・入出力の誤り．`normalize` は入力が不正なら何も書かない．

コマンド名 `kd-graph` は内部用である．利用者向けのCLI（`katadrive graph …` 等）はE14-01・E14-02で決める（ADR-0005 §3）．

## 4. エラーコード

graph.md §9の15個のコードをそのまま使う（`ErrorCode`）．重複ID（`E-DUP-NODE`），欠落参照（`E-DANGLING`），不正な辺（`E-INVALID-EDGE`）は別のコードである（受入条件2）．負例と期待するコードは次の2か所にある．

- `testdata/graph/schema-cases/`（E11-01．27件．期待するコードは `expected-results.json`）
- `testdata/graph/core-cases/`（本Issue．期待するコードは `expected-results.json`）

| ファイル（core-cases） | 種類 | 期待 |
|---|---|---|
| `valid-cycles.json` | 正例 | 3つの循環（`a→b→c→a`，`c↔d`，`self_rec` の自己ループ）を含むグラフ．探索の停止の確認に使う |
| `unnormalized-all-kinds.json` | 正規化の入力 | `schema-cases/valid-all-kinds.json` と同じ内容で，配列・キーの順序をシャッフルし，Configの `features` を重複させ，1行に書いたもの．`normalize` の結果が `valid-all-kinds.json` とバイト一致する |
| `invalid-dangling-gap-scope.json` | 負例 | `E-DANGLING`（解析範囲の `scope` が存在しないノード） |
| `invalid-duplicate-extractor.json` | 負例 | `E-EXTRACTOR`（抽出器IDの重複） |
| `invalid-unsorted-edges.json` | 負例 | `E-ORDER`（辺の順序） |
| `invalid-config-features-duplicate.json` | 負例 | `E-ORDER`（Configの `features` の重複） |
| `invalid-edge-origin.json` | 負例 | `E-INVALID-EDGE`（未知の信頼区分） |
| `invalid-contains-reversed.json` | 負例 | `E-INVALID-EDGE`（`contains` の向きが逆．Variant → DomainType） |

core-casesのファイルは，`schema-cases/valid-all-kinds.json` を元に使い捨てのPythonスクリプトで作った（スクリプトはコミットしていない）．全てのファイルについて，Pythonの参照実装（`scripts/graph/check_graph.py`）とRustの実装が同じエラーコードを返すことを確かめた（§8）．

## 5. 探索と循環

graph.md §6に従い，グラフの循環を許す．`GraphIndex` の探索は全て反復（再帰なし）で，訪問集合を持つ．

- `reachable`: 幅優先．各ノードを高々1回だけ展開する．
- `shortest_path`: 幅優先．同じ長さの経路は辺の順序（正規順序）で決まる．
- `simple_paths`: 深さ優先．経路上の訪問集合で同じノードを2回通らない．単純経路の数は指数的に増え得るため，呼び出し側が上限（`max_paths`）を与える．
- `find_cycle`: 3色の深さ優先（`contains`・`refines` の循環検出 `E-STRUCTURE` に使う）．

テスト（`tests/traversal.rs`）: `valid-cycles.json` と `valid-all-kinds.json`（自己ループ，相互再帰，型とフィールドの循環）の全ノードから両方向に探索して停止すること，10万ノードの環でスタックを使い切らないこと，自己ループ付きの完全グラフK6の単純経路が65本（理論値 Σ_{k=0}^{4} 4!/(4−k)!）で重複がないこと，K10で上限1000本で止まること．

## 6. 参照実装（Python）との違い

正規シリアライズ・グラフ内容ハッシュ・エラーコードは参照実装と一致させた（§8の検証）．次の点で本実装の方が厳しい（参照実装が受理し本実装が拒否する入力がある）．いずれもE11-01の正例・負例には現れない．

| 項目 | 参照実装（Python） | 本実装 |
|---|---|---|
| 整数の範囲 | 任意精度 | 64ビット符号付き．範囲外は `E-PARSE` |
| 対になっていないサロゲートの `\u` エスケープ | 読み込める（その後のUTF-8への書き出しで例外になる） | `E-PARSE` |
| ネストの深さ | Pythonの再帰の上限まで | 64段まで（graph-v0の文書は6段程度） |
| `pattern` の末尾 `$` | Pythonの `re` は末尾の改行1つの直前にも一致する（例: `fingerprint` の値の末尾に改行があっても一致し得る） | 文字列の終端だけに一致させた |
| 正規化 | なし（検査だけ） | `normalize` がある．Configの `features`・`cfg` は並べ替えて重複を除く．その他の配列は消さない |

## 7. 依存crateのレビュー（docs/security/dependency-management.md §4）

本crateが追加した外部の依存は `unicode-normalization` とその推移的依存 `tinyvec` の2つである（`Cargo.lock` で確認）．JSON・SHA-256は標準ライブラリだけで実装した．

| 観点 | `unicode-normalization` 0.1.26 | `tinyvec` 1.13.3 |
|---|---|---|
| 必要性 | 文字列がUnicode NFCかの判定（`E-NFC`，graph.md §8）と，要求文のNFC化（`requirement_fingerprint`）．NFCの判定には正規分解・合成のUnicodeデータが必要で，標準ライブラリにはない．ホストツール側の依存であり，ターゲット側のcrateの依存木には入らない（`kd-graph` に依存するターゲット側のcrateはない．ADR-0005 HS-1） | `unicode-normalization` の必須の依存（`alloc` feature） |
| 既知のアドバイザリ | `scripts/security/audit.py`: `passed`（2026-12-07，advisory-db `c3bc49d6e15567a54597cb9be2abb292001b7f6e`，1626件，依存8件を走査，検出なし） | 同左 |
| 保守状況（crates.io API，2026-12-07に確認） | 最新 0.1.26（2026-10-16公開）．前版 0.1.25（2025-10-30） | 最新 1.13.3（2026-09-13公開） |
| `unsafe` | `src/lib.rs` は `#![deny(unsafe_code)]`．`src/normalize.rs` にハングル音節の分解・合成のための `unsafe`（`char::from_u32_unchecked` 等）が局所的に `#[allow(unsafe_code)]` で8箇所ある（ソースを `grep` で数えた．内容の妥当性は精査していない） | `src/lib.rs` が `#![forbid(unsafe_code)]` |
| 推移的依存 | `tinyvec` だけ（`tinyvec_macros` は任意の依存で，有効にしていない） | なし |
| 版の固定 | `Cargo.lock` をコミットし，`--locked` で `scripts/ci/check.sh` が通る | 同左 |
| 取得元 | crates.io | crates.io |
| ライセンス | `(MIT OR Apache-2.0) AND Unicode-3.0`（0.1.26からUnicodeデータのライセンスが併記された）．許可リストはE27-04で決まる（未決定） | `Zlib OR Apache-2.0 OR MIT` |

未確認: `Unicode-3.0` がE27-04で決める許可リストに入るか．入らない場合は，NFCの判定表を別の方法で持つか，0.1.25（`MIT OR Apache-2.0`）に固定するかを検討する．

### 7.1 E11-07で追加した依存

抽出器v0(b)（§9）のために `syn`，`proc-macro2`，`quote` を直接の依存として追加した．推移的依存として `unicode-ident` が加わる（`Cargo.lock` の差分はこの4件だけ．`git diff Cargo.lock` で確認）．`syn` を選んだ理由はADR-0011 決定1による（tree-sitter-rust・`ra_ap_syntax` は未評価）．照明例題（代役）とベースラインB（`benchmarks/rust`）の全ファイルを解析できたため（§9.6），ADR-0011が条件とした「`syn` で足りない」状況は確認されなかった．

| 観点 | `syn` 3.0.10 | `proc-macro2` 1.0.107 | `quote` 1.0.47 | `unicode-ident` 1.0.27 |
|---|---|---|---|---|
| 必要性 | Rustの構文木（ADR-0011 決定1）．既定のfeature（`derive`・`proc-macro`）を外し，`full`・`parsing`・`printing`・`visit`・`clone-impls` だけを有効にした | `syn` の必須の依存．行番号（表示用の `line_start`/`line_end`）のために `span-locations` を有効にした．`proc-macro` featureは外した | トークン列の文字列化（`ToTokens`．フィンガープリントの入力，§9.4）．`syn` の `printing` も要求する | `syn`・`proc-macro2` の識別子の判定 |
| ホスト／ターゲット | ホストツール（`kd-graph`）だけの依存．ターゲット側のcrateは `kd-graph` に依存しない（ADR-0005 HS-1） | 同左 | 同左 | 同左 |
| 既知のアドバイザリ | `scripts/security/audit.py`: `passed`（2026-12-07 UTC，advisory-db `3fb8d8a3cefedbe6f98a6ecea0b2af55080e800b`，1627件，依存12件を走査，検出なし） | 同左 | 同左 | 同左 |
| 保守状況（crates.io API，2026-12-07 UTCに確認） | 最新 3.0.10（2026-11-09公開）．前版 3.0.9（2026-10-12） | 最新 1.0.107（2026-07-19公開） | 最新 1.0.47（2026-07-19公開） | 最新 1.0.27（2026-10-12公開） |
| `unsafe`（`src/` を `grep -rw unsafe` し，コメントと構文要素としての `unsafe`（`Token![unsafe]` 等）を除いた行数．内容の妥当性は精査していない） | 36行（13ファイル．`buffer.rs` のカーソルのポインタ操作，`parse.rs` の寿命の変換など） | 6行（`Literal::from_str_unchecked` と `fallback.rs` の1箇所） | 0行 | 2行（表の範囲外参照のない索引 `get_unchecked`） |
| 推移的依存 | `proc-macro2`，`quote`，`unicode-ident` | `unicode-ident` | `proc-macro2` | なし |
| 版の固定 | `Cargo.toml` で `=3.0.10` に固定し（抽出器の版に含めるため），`Cargo.lock` をコミットした．テスト `extractor_version_names_the_locked_syn_version` が `Cargo.lock` の版と `extract::SYN_VERSION` の一致を確かめる | `Cargo.lock` で固定 | 同左 | 同左 |
| 取得元 | crates.io | crates.io | crates.io | crates.io |
| ライセンス（各crateの `Cargo.toml`） | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | `MIT OR Apache-2.0` | `(MIT OR Apache-2.0) AND Unicode-3.0` |
| MSRV（`rust-version`） | 1.71 | 1.71 | 1.71 | 1.71 |

未確認: `unicode-ident` の `Unicode-3.0` も，上の `unicode-normalization` と同じくE27-04の許可リストの判断を待つ．

## 8. 検証の記録

2026-12-07，macOS（arm64），rustc 1.97.1（`rust-toolchain.toml`），Python 3．ソースのコミットはPR本文に記録する．

| 確認 | コマンド | 結果 |
|---|---|---|
| CIと同じ検査 | `scripts/ci/check.sh all` | fmt・clippy・test・c-harness の全てが passed |
| 2つの作業ディレクトリ・2つの実行順でのバイト比較 | `scripts/graph/determinism.sh` | passed（3入力．照明例題のサンプル，`valid-all-kinds.json`，`valid-cycles.json`）．グラフ内容ハッシュは参照実装の `--digest` と一致（照明例題 `f3c2732c…74fa5`） |
| 上の負例（正規形でない入力を正規形として比較） | `scripts/graph/determinism.sh testdata/graph/core-cases/unnormalized-all-kinds.json` | failed（終了コード1．「output differs from the stored canonical file」） |
| 参照実装との一致 | `python3 scripts/graph/check_graph.py <各fixture>` と `kd-graph check <各fixture>` を全ファイルで実行して比較（使い捨てのスクリプト．コミットしていない） | 37ファイル（schema-cases 28件，core-cases 8件，照明例題のサンプル）の全てで，エラーコードの集合と終了コードが一致（差0件）．`invalid-self-loop-refines.json` は両方とも `E-SELF-LOOP` と `E-STRUCTURE` |
| 参照実装の自己テスト | `python3 -m unittest discover -s scripts/graph -p 'test_*.py'` | 19件成功（本PRで既存の挙動を変えていない） |
| 依存のアドバイザリ | `python3 scripts/security/audit.py` | passed |
| SHA固定 | `python3 scripts/security/check_action_pins.py` | 問題0件 |

- 未実行: GitHub Actions上の `graph-determinism.yml` と `ci-test.yml`（このアカウントのジョブにランナーが割り当てられず，2026-12-07時点で待機状態のまま進まない）．上の表は同じコマンドをローカルで実行した結果である．
- 未確認: Linux（CIのランナー `ubuntu-24.04`）での実行．本実装はOSに依存する処理（パス区切り・改行の変換）を出力に使わないため同じ結果になる見込みだが（推測），実行していない．

## 9. 抽出器v0(b): Cargo metadataと限定的構文解析（E11-07）

ADR-0011 決定1の「構成」（`cargo metadata --format-version 1 --no-deps`）と「構造と検査」（`syn`）の部分の実装である．意味の辺（`implements`・`verifies`・`declares_transition`）は作らない（E11-04．仕様書§16.1）．任意のRustプロジェクトへの対応は目標にしない（Issue Non-goals）．本節の規則のうちADR-0011が「E11-07で決める」とした複数構成の扱いは§9.2に，graph.mdが「抽出器が定める」としたフィンガープリントの入力は§9.4に書く．

### 9.1 コマンドと入出力

```sh
cargo run -p kd-graph -- extract \
  [--manifest-path Cargo.toml] [--metadata FILE] [--root .] [--package NAME]... \
  [--config-name default] [--target host|TRIPLE] [--features F[,F...]]... \
  [--no-default-features] [--all-features] [--cfg SPEC]... [--profile dev] \
  [--toolchain VERSION] [-o OUTPUT]
```

- 入力: `cargo metadata` の出力（`--metadata` でファイルを渡すか，`$CARGO`（なければ `cargo`）を `--offline` と環境変数 `CARGO_NET_OFFLINE=true` 付きで起動する．CLI契約CG-7・N-2）と，各パッケージの `lib`・`bin` ターゲットのソース．
- 出力: graph-v0の文書1つ（正規形）．出力前に `check_bytes`（graph.md §9の全検査）を通す．通らない場合は何も書かず終了コード1（抽出器の不具合）．
- 終了コード: 0 = 成功（未解析の範囲があっても成功．範囲は文書の中に書く），1 = 抽出結果がgraph-v0に違反した，2 = 引数・入出力・`cargo` の誤り（存在しないパッケージ・feature，`--root` の外のソース等）．
- パス: すべて `--root`（既定はカレントディレクトリ．リポジトリのルートを渡す）からの相対パス．`--root` の外にあるソースは絶対パスを書かずには表せないため，誤り（終了コード2）とする．
- 対象パッケージ: `--package` の指定，なければワークスペースのメンバー全部．
- `--target host` は `rustc -vV` の `host` に解決する（CLI契約 `configurations[].target`）．出力が実行環境に依存するため，比較・証跡に使う抽出ではトリプルを明示する．

### 9.2 構成と構成ID（複数構成の扱い）

- 1回の抽出は1つの構成だけを扱い，1つの文書を出す（graph.md §7.3．複数構成を1文書に入れる形はgraph.md §10の将来の候補）．複数の構成は構成ごとに抽出を実行し，別々の文書にする．
- Configノードの属性: `target`，`features`（要求したfeature．昇順・重複なし），`cfg`（`--cfg`），`profile`，`toolchain`（`--toolchain`，なければワークスペースのルートから `--root` まで遡って最初に見つかった `rust-toolchain.toml` の `channel`），`default_features`，`all_features`．
- 構成ID: `config:<構成名>/<属性の指紋の先頭12桁>`．指紋は属性のcompact JSON（graph.md §8）のSHA-256である．**同じ構成名でも内容が違えば別のIDになる**ため，featureを切り替えた2つのグラフが同じ構成として比較されることはない（ADR-0007 決定5.6，`impact` は構成と抽出器の版が一致する場合だけ比較する）．graph.md §3の表はConfigのキーを「`katadrive.toml` の構成名」とするが，本抽出器は構成名の後に内容の指紋を付けた．これはgraph.md・スキーマの規則（IDの文字種・禁止形）の範囲内である（期待出力を `kd-graph check` と参照実装 `scripts/graph/check_graph.py` で検査した）．CLI（E14-02）が構成名だけのIDを要する場合はE14-02で見直す（仮定）．
- feature: パッケージごとに，要求したfeatureと `default`（`--no-default-features` がなければ）から，Cargoの `[features]` の規則（`dep:x`，`x/y`，`x?/y`．任意の依存は `rename` 後の名前で参照する）で閉包を取る．結果はBuildTargetの属性 `enabled_features` に書く．`pkg/feature` はそのパッケージだけに適用し，そのパッケージにないfeatureは誤り（終了コード2）．接頭辞のないfeatureは，選んだパッケージのうちそれを持つものに適用し，どのパッケージも持たなければ誤りとする（この複数パッケージの規則は本抽出器の決定であり，Cargoの `--features` の挙動と同じかは確かめていない．未確認）．
- cfgの評価（`extract/cfg.rs`）は3値（真・偽・不明）である．

| 述語 | 値 |
|---|---|
| `feature = "x"` | `x` が閉包に含まれれば真，含まれなければ偽 |
| `test`，`doc`，`doctest`，`miri` | 偽（グラフは通常のビルドを表す．`#[test]` の関数も同様に除外する） |
| `debug_assertions` | `profile` が `dev`・`test` なら真，`release`・`bench` なら偽，それ以外は不明 |
| コンパイラがターゲットから決める名前・キー（`unix`，`windows`，`target_*`，`panic` 等） | 不明（ターゲットトリプルから導出しない） |
| その他の名前・キー | `--cfg` にあれば真，なければ偽（CLI契約 `configurations[].cfg`） |
| `all`，`any`，`not`，`true`，`false` | Kleeneの3値論理．解釈できない述語は不明 |

- 偽の要素（項目・モジュール・バリアント・フィールド・メソッド）はその構成に存在しないため，ノードにしない．代わりにBuildTargetの属性 `cfg_disabled_items` に列挙する（黙って消さない）．不明の要素はノードにして `unknown`（`cfg_features`）とし，述語を解析範囲に書く．
- 依存先の `target`（`cfg(...)` またはトリプル）も同じ評価を使う．不明ならBuildTarget間の `depends_on` を `unknown`（`cfg_features`）にする．

### 9.3 ノードと辺

| 抽出元 | ノード | ID | 辺（すべて `origin: extracted`） |
|---|---|---|---|
| `cargo metadata` のパッケージのターゲット | BuildTarget | `build:<パッケージ>/lib`，それ以外は `build:<パッケージ>/<種別>/<ターゲット名>`（種別は `bin`・`test`・`example`・`bench`・`custom-build`．`rlib` 等のライブラリ種別は `lib` にまとめる） | BuildTarget → Config（`depends_on`，`cargo-metadata`）．`bin`・`test`・`bench`・`example` → 同じパッケージの `lib`．解析対象のパッケージ間の依存（通常の依存は `lib`・`bin` から，dev依存は `test`・`bench`・`example` から，build依存は `custom-build` から）を BuildTarget → `build:<依存先>/lib`（`depends_on`） |
| 構成 | Config | §9.2 | － |
| `struct`・`enum`・`union`・`type` 別名 | DomainType（属性 `item_kind`，`visibility`） | `type:<crate名>::<モジュールのパス>::<名前>`（crate名はターゲットのcrate名．graph.md §5.1の3） | BuildTarget → DomainType（`contains`，`syn`）．`type` 別名は右辺の型へ `depends_on` |
| `enum` のバリアント | Variant | `variant:<型のキー>::<名前>` | DomainType → Variant（`contains`） |
| フィールド（名前付き・タプル） | Field（属性 `visibility`） | `field:<型またはバリアントのキー>::<名前または位置番号>`（graph.md §3） | 親 → Field（`contains`），Field → フィールドの型に現れる自crate（または解析対象の他crate）の型（`depends_on`） |
| 自由関数 | Function（属性 `item_kind: fn`，`visibility`，`abi`） | `fn:<crate名>::<モジュールのパス>::<名前>` | BuildTarget → Function（`contains`），Function → 引数・戻り値の型に現れる型（`depends_on`） |
| 固有メソッド | Function（`item_kind: method`） | `fn:<型のキー>::<名前>` | DomainType → Function（`contains`），シグネチャの型へ `depends_on` |
| トレイト実装のメソッド | Function（`item_kind: trait_method`） | `fn:<型のキー>::{<トレイトのパス>}::<名前>`．トレイトのパスは自crateのトレイトなら定義位置のキー，それ以外は書かれたパスから型引数を除いたもの（例 `{core::fmt::Display}`，`{From}`） | 同上 |

- 型の参照の解決は構文だけで行う: 同じモジュールの定義，子モジュール，`use`（別名・グループ・`self`・グロブ），`crate::`・`self::`・`super::`，依存crate名．標準ライブラリ（`std`・`core`・`alloc`）・基本型・プレリュードの型（`Option` 等）は辺を作らない（ツールチェーンは構成の一部として固定されるため）．ジェネリクスの型引数も辺を作らない．
- 再エクスポート（`pub use`）を通した参照も定義位置のキーに解決する（graph.md §5.1の3）．
- 辺の根拠（`evidence`）は抽出器 `kd-graph-extract`，方法 `syn` または `cargo-metadata`，位置（リポジトリ相対のパスと表示用の行）である．

### 9.4 フィンガープリントと抽出器の版

- コードの要素のフィンガープリントは，`syn` の構文木を `quote` でトークン列にし，doc属性（`///`・`//!`・`#[doc = ...]`）を除き，閉じ括弧の直前の末尾のカンマを除いた（`( x , )` の1要素タプルを除く）文字列のSHA-256である．通常のコメント・空白・改行・インデントはトークン列に現れない．属性・マクロ呼出し・関数本体は含む（graph.md §5.2）．
- BuildTarget・Configのフィンガープリントは属性のcompact JSONのSHA-256である．
- 抽出器の版は `0.1.0-syn.3.0.10`（規則の版＋`syn` の版．ADR-0011 決定2）．トークン列の文字列化は `proc-macro2` の実装に依存するため，`syn`・`proc-macro2` の更新でフィンガープリントが変わり得る（推測．比較していない）．異なる版の抽出結果のフィンガープリントは比較しない（graph.md §5.2）．
- `location.line_start`／`line_end` は表示用である（graph.md §5.1の6）．ID・フィンガープリントに行番号は入らないが，文書のバイト列（グラフ内容ハッシュ）は行の移動で変わる．

### 9.5 解析できない要素の扱い（`GRF-02`）

解析できない要素は，推測で辺を作らず（ADR-0011 決定1），次のどれかで必ず出力に現れる．`analysis_gaps` は (`scope`，`reason`) ごとに1件にまとめ，詳細を「; 」で連結する．

| 要素 | 報告 | ノードの状態 |
|---|---|---|
| 関数本体（呼出し・パス・`match`・入れ子の項目） | BuildTargetの `not_analyzed`（解析しないことの説明） | 全てのFunctionが `unknown`（`not_analyzed`．祖先の解析範囲で覆う） |
| 項目位置のマクロ呼出し | BuildTargetの `macro_expansion` | BuildTargetが `unknown` |
| `include!` | `generated_code` | 同上 |
| 構文エラーのファイル，ファイルのないモジュール，読めないファイル，`syn` が解釈しない項目 | `extractor_error` | 同上 |
| `#[path]` 付きのモジュール | `not_analyzed` | 同上 |
| 自crateの型に解決できないimplの自己型（ブランケット実装等） | `path_unresolved`（基本型・外部crateの型は `external_reference`） | 同上（メソッドを表せないため） |
| トレイト定義，定数，静的変数，`macro_rules!` の定義，関連定数・関連型 | BuildTargetの `not_analyzed` に「not represented: …」として列挙 | 変えない（ノード種別がない要素．トレイトをPortとして扱うかは宣言で決める） |
| `extern` ブロックの項目 | `ffi`（ABIノードはE16-01） | 変えない |
| フィールド・シグネチャの型のうち構文から解決できないパス，限定パス（`<T as Tr>::X`），`Self::X` | そのノードの `path_unresolved` | `unknown` |
| 解析対象外のcrateの型 | そのノードの `external_reference` | `unknown` |
| 型位置のマクロ | そのノードの `macro_expansion` | `unknown` |
| implブロックの中のマクロ | 所有する型の `macro_expansion` | 型が `unknown` |
| 評価しないcfg | そのノードの `cfg_features` | `unknown` |
| 同じIDになる複数の定義（cfgの代替，型引数だけが異なるトレイト実装，同じcrate名のlibとbin） | 最初の定義のノードの `extractor_error`（他の定義の件数） | 最初の定義を残して `unknown` |
| graph-v0のIDにできない名前（非ASCIIの識別子等） | 親ノードの `extractor_error` | 親が `unknown` |
| `test`・`example`・`bench`・`custom-build` ターゲットの中身 | そのBuildTargetの `not_analyzed`（テストへのリンクはE11-04） | BuildTargetが `unknown` |

ノードが `unknown` になる理由が複数ある場合，ノードには1つ（BuildTargetは `extractor_error` ＞ `generated_code` ＞ `macro_expansion` ＞ `path_unresolved` ＞ `external_reference` ＞ `cfg_features` ＞ `not_analyzed` の順，その他は先に見つかった理由）を書き，理由ごとの解析範囲は全て残す．

### 9.6 手書きサンプル（E11-01）との違い

- 照明例題のドメインcrateはまだ骨格のため（`testdata/extract/code/README.md` §1.1），受入条件1は代役 `testdata/extract/code/lighting-domain/` で判定した．DomainType・Variant・FunctionのIDと種別は37件全てが一致し，過不足はない（テスト `lighting_code_nodes_match_hand_written_sample`）．サンプルの `contains` の辺（BuildTarget→型・関数，型→バリアント・フィールド）も全て抽出された．
- サンプルはタプルのフィールド（`Mode::Manual(Brightness)` 等）をFieldにせず，Variant → DomainType の `depends_on` で表した．本抽出器はgraph.md §3（「タプルは位置番号」）に従い，`field:…::Mode::Manual::0` を作り，Field → DomainType の `depends_on` とする．このため，サンプルのVariant → DomainTypeの11辺は抽出結果ではVariant → Field → DomainTypeの経路になる（逆向き探索で同じ型に届く）．
- サンプルのコード側ノードは `unknown`（`not_yet_defined`）だが，抽出結果の型・バリアント・フィールドは `resolved`，関数は `unknown`（`not_analyzed`）である．
- ベースラインB（`benchmarks/rust`，E05-03）の全ファイルを `extractor_error`・`macro_expansion`・`generated_code` なしで解析できた（テスト `baseline_b_is_parsed_without_extractor_errors`．ADR-0011の仮定「`syn` で照明例題の構文をすべて解析できる」の確認）．解決できなかった型のパスは `Self::Error`（関連型）の3件で，`path_unresolved` として報告された．

### 9.7 仮定と未確認

| 区分 | 内容 |
|---|---|
| 仮定 | 構成名の後に内容の指紋を付けた構成IDを，CLI（E14-02）と `impact`（E12系）がそのまま使える．使えない場合はE14-02で見直す |
| 仮定 | シグネチャ（引数・戻り値）とフィールドの型だけから作る `depends_on` で，型の変更が関数に届く経路の主なものを表せる．where句・境界（`T: Trait<X>`）の型，関数本体の参照は辺にしない（関数は全て `unknown` のため，影響分析は保守的に扱う．`IMP-02`） |
| 未確認 | Linux（`x86_64`）での実行．出力にOS依存の値（パス区切り等）は入らない設計だが，macOS（arm64）でだけ実行した |
| 未確認 | 実際の照明例題のドメインcrate（E07-02の後）での一致．テスト `real_lighting_domain_crate_is_still_a_skeleton` が失敗した時点で再比較する |
| 未確認 | 大きなcrateでの実行時間と，`proc-macro2` の位置情報（`span-locations`）が保持するソースの量 |
