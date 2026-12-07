# kd-graph — 意味的依存グラフのコア

状態: 初版（2026-12-07）．Issue E11-03（#91）の成果物．要求ID: `GRF-01`（関連: `GRF-02`）．

グラフ文書の契約（スキーマv0，正規化順序，シリアライズ，エラーコード）は [`docs/architecture/graph.md`](../../docs/architecture/graph.md) と [`docs/schemas/graph-v0.schema.json`](../../docs/schemas/graph-v0.schema.json)（E11-01）が定める．本crateはその読み書き・正規化・整合性検証・逆向き索引・探索の実装である．配置はADR-0005 §2のC4（`tools/graph/`，`kd-graph`，`layer = "host-tool"`，`target = "host"`）に従う．ソースコードからの抽出（E11-04，E11-07）は含まない．

## 1. 構成

| モジュール | 内容 |
|---|---|
| `json` | 厳格なJSONの読み込み（UTF-8，BOMなし，重複キー・浮動小数点数・NaN・Infinityを `E-PARSE`）と，正規シリアライズ（graph.md §8）・compact形式（フィンガープリントの入力）の書き出し |
| `schema` | JSON値から型付きの文書（`Document`）への変換と，スキーマの規則の検査（`E-SCHEMA`，辺は `E-INVALID-EDGE`）．正規表現エンジンを使わず，スキーマの `pattern` を1つずつ手で書いた（`ids`） |
| `model` | 型付きの文書（ノード15種・辺11種・根拠・解析状態・解析範囲）と，正規順序への並べ替え（`Document::normalize`），JSON値への変換 |
| `validate` | スキーマで表せない整合性検査（graph.md §9の `E-DUP-NODE`〜`E-NFC`） |
| `traverse` | 順方向・逆方向の索引（`GraphIndex`）と，訪問集合を使う探索（到達可能集合，最短経路，上限付きの単純経路の列挙），構造の循環検出 |
| `sha256` | SHA-256（FIPS 180-4）．フィンガープリントとグラフ内容ハッシュに使う |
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
