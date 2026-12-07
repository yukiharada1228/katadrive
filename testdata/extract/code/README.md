# 抽出器v0(b)のfixture（型・関数・構成）

状態: 初版（2026-12-07）．Issue E11-07（#174）の成果物．要求ID: `GRF-01`，`GRF-02`．

`kd-graph extract`（`tools/graph/src/extract/`．規則は [`tools/graph/README.md`](../../../tools/graph/README.md) §9）の入力となる小さなcrateと，その期待出力を置く．各crateは `[workspace]` を持つ独立したワークスペースであり，KataDriveのワークスペース（ルートの `Cargo.toml`）にもビルドにも含まれない．プロダクトコードではない．

`testdata/extract/` の直下には他の抽出器（E11-04: 要求リンク・遷移メタデータ・テストリンク）のfixtureが置かれる予定のため，本Issueのものは `code/` に分けた（AGENTS.md §6）．

## 1. 一覧

| ディレクトリ | 目的 | 対応する受入条件 |
|---|---|---|
| `lighting-domain/` | 照明例題のドメイン型の代役（stand-in）．手書きサンプル `testdata/graph/lighting-sample.json`（E11-01）のコード側ノード（DomainType 11，Variant 25，Function 1）をADR-0008 §1〜§3からRustの項目として書いたもの．パッケージ名は実際のcrateと同じ `kd-lighting-domain` | 1（手書きサンプルと一致） |
| `feature-switch/` | featureで有無が変わる型・バリアント・フィールド・関数・モジュールと，評価しないcfg（`target_os`） | 3（構成IDと抽出結果が変わる） |
| `two-packages/` | 2パッケージのワークスペース．パス依存，再エクスポート（`pub use`）を通した型，自パッケージのlibを使うbin，テストターゲット，名前を変えた任意の依存（featureで有効化） | 構成（BuildTarget間の依存）と型の参照の解決 |
| `limits/` | 構文解析で扱えない要素（L1〜L17．`src/lib.rs` のコメント）．意図的にコンパイルできない（構文エラーのファイル，存在しないモジュールファイル） | 4（黙って捨てない） |
| `expected/` | 上の3つの抽出結果（5件）．`regenerate.sh` で作り，`cargo test -p kd-graph --test extract` が比較する | 2（バイト一致）の基準値 |

### 1.1 代役を使う理由（事実）

照明例題のドメインcrate `examples/cabin-lighting/domain` は，2026-12-07時点でE04-05が作った骨格だけで，型・関数を持たない（型の実装はE07-02）．このため受入条件1は，手書きサンプルと同じ設計（ADR-0008）から書いた代役で判定した．実際のcrateに型が入った時点で比較をやり直す必要がある．テスト `real_lighting_domain_crate_is_still_a_skeleton` は，実際のcrateに型・関数が現れると失敗し，再比較が必要になったことを知らせる．

代役は次の点でADR-0008のコード例と異なる（サンプルに合わせた）．

- 理由コードの列挙型（`AcceptedReason` 等．ADR-0008 D-2）はサンプルのノードにないため，`u8` で代用した．
- `decide` の本体は仮のもの（`Decision::Ignored(0)`）である．抽出器は関数本体を解析しない．

### 1.2 `limits/` の要素と期待する報告

| ID | 要素 | 期待する報告 |
|---|---|---|
| L1 | 項目位置のマクロ呼出し `make_type!(Generated);` | BuildTargetの解析範囲 `macro_expansion`．BuildTargetは `unknown` |
| L2 | `include!(...)` | `generated_code` |
| L3 | トレイト定義 `Port` | `not_analyzed`（ノードにしない要素として列挙） |
| L4 | 定数 `LIMIT` | `not_analyzed`（同上） |
| L5 | `extern "C"` ブロックの関数 | `ffi` |
| L6 | 構文から見えない型 `SomeUnknownType` のフィールド | Fieldが `unknown`（`path_unresolved`）と解析範囲 |
| L7 | 型位置のマクロ `my_type!()` | Fieldが `unknown`（`macro_expansion`） |
| L8 | モジュールのパスを通した自crateの型 | 解決して `depends_on` の辺（`resolved`） |
| L9 | 限定パス `<Holder as Port>::Out` | Fieldが `unknown`（`path_unresolved`） |
| L10 | ブランケット実装 `impl<T> Port for T` | `path_unresolved`（メソッドを表せない） |
| L11 | 基本型への実装 `impl Port for u8` | `external_reference` |
| L12 | トレイト実装のメソッド | IDが `fn:<型>::{core::fmt::Display}::fmt` |
| L13 | 型引数だけが異なる2つの実装（`From<u8>`・`From<u16>`） | IDが重複する．最初の定義を残し，ノードを `unknown`（`extractor_error`）にして解析範囲に件数を書く |
| L14 | implブロック内のマクロ | 所有する型が `unknown`（`macro_expansion`） |
| L15 | 評価しないcfg `#[cfg(unix)]` | 関数が `unknown`（`cfg_features`）と解析範囲 |
| L16 | 構文エラーのファイル `nested/broken.rs` | `extractor_error`（ファイルの項目が欠けると明示） |
| L17 | ファイルのないモジュール `nested::missing` | `extractor_error` |
| － | `#[path]` 付きのモジュール | `not_analyzed`（追跡しない）．BuildTargetは `unknown` |

## 2. 再生成と比較

```sh
testdata/extract/code/regenerate.sh          # expected/*.graph.json を書き直す
testdata/extract/code/regenerate.sh --check  # 比較だけ（差があれば終了コード1）
cargo test -p kd-graph --test extract        # 同じ5件の比較と受入条件のテスト
```

期待出力は抽出器の版（`extractors[].version`．例 `0.1.0-syn.3.0.10`）とツールチェーンの版（Configの `toolchain`．`rust-toolchain.toml` から読む）に結び付く．どちらかを変えると期待出力も変わるため，差分を確かめてから書き直す．期待出力はキャッシュではなく期待値である．
