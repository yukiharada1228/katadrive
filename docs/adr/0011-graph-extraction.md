# ADR-0011: グラフ抽出方式

## ステータス

提案

- 日付: 2026-12-07
- Issue: E11-02（#90）
- 要求ID: GRF-01，GRF-02，ABS-01

## 文脈

- 事実: 仕様書§16.2は，初期の抽出を「手書きの要求リンクと明示遷移メタデータ，Cargo metadata，構文解析による限定的な抽出」の組み合わせとし，マクロ展開・trait dispatch・cfg/features・FFI・生成コード等は解析できる範囲を構成ごとに定め，未解決の辺を `unknown` として保持すること，rust-analyzer等の活用は比較調査を経て決めることを求める．§21は抽出方式の最終選定を未決事項に挙げる．
- 事実: ADR-0002・`build-reuse-integrate.md` はRustの構文・シンボル取得の基盤（F-09）を「再利用」とし，遷移の抽出と解釈（F-10）とグラフIR（F-11）を自作とした．ADR-0007は，パーサの出力を `graph` の中に閉じ，IR（`graph-v0`）に変換してから外へ出すこと，`impact` はbase・headのグラフの抽出器の版が一致する場合だけ比較することを決めた．ADR-0006はツールチェーンを安定版1.97.1に固定した．
- 事実: マニフェスト上，E11-04は要求リンク・遷移メタデータ・テストリンクからの抽出を，E11-07は「Cargo metadataと限定的構文解析による型・関数・構成の抽出」を担当し，いずれも本Issueに依存する．
- 事実（スパイク．[`graph-extraction-spike.md`](../research/graph-extraction-spike.md)，証跡 `evidence/experiments/graph-extraction/2026-12-07-e11-02-extraction-spike/`）: 照明例題を模した使い捨てのcrateに対し，手書きメタデータ（M1），`syn` 3.0.10（M2），`cargo metadata`（M3），rustdoc JSON（M4），`rust-analyzer scip`（M5）の5方式を実行した．要点は次のとおり．
  - M1＋M2: 宣言した遷移3件の `match` 腕とcfgを構文木から確かめ，存在しない参照と重複IDを負例で検出した．
  - M2: マクロ呼出し・`include!`・型の見えないパス・受け手不明のメソッド呼出しを `unknown`（21件）として報告できた．通常のコメントは取得できない．cfgは評価しない（属性として記録する）．
  - M3: feature・ビルドターゲットは得られるが，項目単位の情報はない．
  - M4: 安定版1.97.1では `-Z unstable-options` が必要として失敗し，`RUSTC_BOOTSTRAP=1` でだけ出力できた．`format_version` は57（E02-03の1.98.0では60）．関数本体と統合テストは含まれない．
  - M5: 名前解決済みの参照とマクロ展開後の型が得られるが，`dyn` 呼出しはtraitメソッドまでしか解決されず，`relationships` は0件，生成コードの定義文書がなく，テストの区別がなく，cfgは1実行1構成だった．CLIのヘルプはサブコマンドに安定性の保証がないと明記する．
  - 決定性: 全方式で，同じ場所での2回の実行は生出力まで一致した．別の絶対パスでは，M3・M4・M5の生出力は絶対パスを含んで不一致となり，正規化後は全方式が一致した．
- 推測: 意味の対応（どの関数がどの要求を実装し，どの腕がどの遷移か）は，構文・意味解析のどちらからも推測では得られない（仕様書§16.1「コード内の呼び出しだけで要求の意味的対応を推測しない」）．したがって正本は宣言（M1）であり，解析は宣言の検査と構造ノードの取得に使うのが妥当である．
- 未確認: ベースラインB（E05-03）での結果，tree-sitter-rust・`ra_ap_syntax` の比較，x86_64 Linuxでの再現，大きなcrateでの時間．

## 決定

### 1. v0の採用方式

v0の抽出器（E11-04，E11-07）は次の3つを組み合わせる．いずれも固定した安定版ツールチェーンだけで動き，不安定なAPI・フラグ（nightly専用の機能，`-Z` フラグ，`RUSTC_BOOTSTRAP`）に依存しない．

| 役割 | 方式 | 得るもの | 辺の `origin`（E11-01の語彙に読み替える） |
|---|---|---|---|
| 意味の正本 | 手書きメタデータ（要求リンク，遷移メタデータ，テストリンク） | `implements`，`verifies`，`declares_transition` 等の意味の辺．書式はE11-06・E23-01で決める | `declared` |
| 構成 | `cargo metadata --format-version 1 --no-deps` | Config（feature），BuildTarget，crate | `extracted`（抽出方法: cargo-metadata） |
| 構造と検査 | `syn`（安定版のライブラリ．版は `Cargo.lock` で固定）による構文解析 | 型・バリアント・関数・impl・trait・テスト関数・`extern "C"`・cfg属性・`match` 腕の位置．宣言の参照先の存在確認と，宣言した遷移に対応する腕の有無の確認 | `extracted`（抽出方法: syn） |

- 構文だけで解けないもの（マクロ呼出し，`include!` と生成コード，受け手の型が分からないメソッド呼出しと `dyn` dispatch，外部crateへの参照，cfgで分岐する項目の構成ごとの有無）は推測で辺を作らず，`unknown` と未解析範囲として報告する（`GRF-02`）．
- cfg/features は評価しない．項目と腕のcfg属性をそのまま保存し，グラフの構成IDと合わせて「どの構成で有効か」を `graph` が判定できない場合は `unknown` とする．複数構成の扱いはE11-07で決める．
- 構文解析のライブラリは `syn` とする．比較していない tree-sitter-rust・`ra_ap_syntax` は却下ではなく未評価であり，E11-07が `syn` で足りないと判断した場合に限り再検討する（ABS-01: 追加crateは価値が確認できるまで増やさない）．`syn` はADR-0005のホスト専用crate（`tools/graph/`）だけが依存し，ターゲット側に入れない．

### 2. 決定性とツールチェーン固定の要件を満たす根拠

- 決定性（`GRF-01`）: 採用した3方式は，スパイクで2つの絶対パス×2回の実行で同じ正規化出力（SHA-256一致）になった．`syn` の出力は生のままcrate相対のパスであり，`cargo metadata` の絶対パスは正規化でcrate相対にする．本番の抽出器は，ノード・辺のソートと絶対パスの除去をIR core（E11-03）の正規化に従って行う．
- ツールチェーン固定（ADR-0006，`OPS-01`）: M1は Rustツールチェーンを使わない．M3は `rust-toolchain.toml` の cargo（1.97.1）の安定した出力形式（`--format-version 1`）を使う．M2は通常のcrateであり，`Cargo.lock` で版を固定し，ツールチェーンの版と独立に更新できる（`rust-version` 1.71）．
- 抽出器の版: `impact` が比較する「抽出器の版」（ADR-0007 決定5・6）には，抽出器自身の版に加えて `syn` の版を含める（E11-04・E11-07に申し送る）．

### 3. v0で採用しない方式と移行条件

| 方式 | v0の扱い | 理由 | 採用・移行を再検討する条件 |
|---|---|---|---|
| rustdoc JSON | 不採用 | 固定した安定版で動かず，`RUSTC_BOOTSTRAP` が必要．形式の版がツールチェーンごとに変わる（57→60）．関数本体と統合テストがない | rustdoc JSONが安定版で出力できるようになり，かつ形式の互換方針が公表された場合．用途は公開APIの変更種の取得に限る（cargo-semver-checksの出力を取り込むF-12はこの方式を直接使わず，ツールの出力を受け取る） |
| rust-analyzer SCIP | 不採用（将来の補助候補） | CLIに安定性の保証がない．`dyn` dispatch・cfg多構成・生成コード・テストの区別は解決しない．実装とtraitの関係（`relationships`）が出なかった | 次のいずれかが成立し，かつ同じツールチェーン版で2場所×2回の決定性が確認できた場合に，`unknown` を減らす補助の抽出（`origin` を別にした辺）として追加を検討する: (a) E12-06の評価で，`unknown` のうち関数間の参照（`method_call_unresolved`，`path_unresolved` 等）が影響分析の再検証範囲を大きく広げていると分かった，(b) 対象コードで `syn` の名前一致が誤った辺を作った事例が見つかった |
| 構文解析だけで意味の辺を推測する（呼出しから `implements` を作る等） | 却下 | 仕様書§16.1が禁じる．宣言（M1）が正本 | なし |

### 4. 移行の条件（v0の方式全体）

次のいずれかが成立したら，本ADRを見直す新しいADRを書く．

1. ベースラインB（E05-03）またはその後の例題で，v0の方式が `unknown` とする範囲のために，影響分析の評価（E12-06）で事前登録した基準を満たせないと分かった．
2. 対象コードがマクロ・生成コードに大きく依存するようになり（例: 遷移表を `build.rs` で生成する），構文解析で構造ノードを得られなくなった．
3. `syn` の版の更新で，抽出結果の差分がツールの更新だけで生じ，`impact` の比較を妨げる事例が繰り返された．

## 影響

- 良い影響: v0の抽出器はnightlyや不安定なCLIに依存せず，ADR-0006の固定と両立する．意味の辺はすべて宣言から作るため，根拠（宣言の位置）と抽出方法を辺ごとに記録しやすい（`GRF-02`）．構文解析で宣言を検査するため，宣言の陳腐化（存在しない関数・腕を指す宣言）を検出できる．
- 悪い影響・リスク: 宣言の記述負担が残る．マクロ・生成コード・`dyn` 呼出しは `unknown` になり，影響分析は保守的に再検証範囲を広げる（`IMP-02`）．`syn` のメジャー版更新で抽出器の修正が要る（スパイクで発生）．
- 後続Issueへの影響: E11-01（辺の `origin` に `declared` と `extracted`，抽出方法に `manual`・`cargo-metadata`・`syn` を表せること，`unknown` の理由の語彙: マクロ未展開・生成コード・受け手不明・外部参照・cfg未評価），E11-04（宣言からの抽出と，構文解析による参照先の存在確認），E11-06（宣言方式．`match` 腕との突き合わせができる形にする），E11-07（`cargo metadata` と `syn` による構造ノード．複数構成の扱い），E11-05（`unknown` と未解析範囲の報告），E12-06（`unknown` の割合と影響を測り，§3の再検討条件を判定する）．

## 仮定

| 仮定 | 確認方法 | 担当 |
|---|---|---|
| スタンドインのcrateで観測した性質がベースラインBでも成り立つ | ベースラインBのマージ後に `spikes/e11-02-graph-extraction/scripts/run-spike.sh` のfixtureをベースラインBに替えて再実行し，§5の表を更新する | E11-07（提案） |
| x86_64 Linuxでも同じ正規化出力になる | CI（ランナー割当後）またはLinux環境で同じスクリプトを実行 | E11-07（提案） |
| `syn` で照明例題の構文をすべて解析できる | 本番の抽出器のテストでベースラインBの全ファイルを解析する | E11-07 |
| 宣言の記述負担が許容できる | E11-06の宣言方式で照明例題の遷移を記述し，記述量を記録する | E11-06 |
| スパイクの再現を別担当が実行できる | Issue Verification Planに従い別担当が実行する（未実施） | レビュー担当 |

## 参考

- [`docs/research/graph-extraction-spike.md`](../research/graph-extraction-spike.md)（本ADRの根拠．試行結果，取得できない情報の一覧，決定性，不安定APIへの依存）
- 証跡: `evidence/experiments/graph-extraction/2026-12-07-e11-02-extraction-spike/record.md`
- スパイクのコード（使い捨て）: `spikes/e11-02-graph-extraction/`
- 仕様書 `docs/katadrive_agent_spec_v0.2.md` §3，§4，§16，§20.3，§21
- [ADR-0002](0002-differentiation-and-reuse.md)，[ADR-0005](0005-workspace-and-abstraction-gate.md)，[ADR-0006](0006-toolchain-and-target.md)，[ADR-0007](0007-engineering-toolchain-architecture.md)
- [`traceability-impact.md`](../research/landscape/traceability-impact.md) §4.7（E02-03）
- rust-analyzer — https://rust-analyzer.github.io/ （確認日2026-12-07）
- SCIP Code Intelligence Protocol — https://github.com/sourcegraph/scip （確認日2026-12-07）
- rustdoc JSON の追跡Issue — https://github.com/rust-lang/rust/issues/76578 （確認日2026-12-07．検索要約）
- cargo-semver-checks — https://github.com/obi1kenobi/cargo-semver-checks （E02-03の記録による）
