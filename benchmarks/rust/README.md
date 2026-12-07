# ベースラインB: 通常のRustによる照明例題の実装

状態: 初版（2026-12-07）．Issue: E05-03（#61）．要求ID: `EXP-01`，`LGT-001`〜`LGT-005`（枝番は `docs/requirements/lighting.md` §8）．

本ディレクトリは，比較対象B（追加のフレームワークを使わない通常のRust）による照明例題の実装である．KataDriveのコアAPIが不要かどうかを判断する比較の基準になるため，わざと冗長・脆弱に書かないことを方針とした（`EXP-01`「弱い比較対象を作らない」）．同等性の独立レビューはE05-05で行う（未実施）．

研究用の仮仕様に対する比較実験用の実装であり，車両の機能ではない．安全性・規格への適合を主張しない．

## 1. 根拠とした文書

- 仕様: `docs/requirements/lighting.md`（確定版 v1，E06-01）と遷移表 `docs/requirements/lighting-transitions.csv`
- ゴールデン入力列: `testdata/golden/`（v1.0.0，E06-02）
- シナリオ実行器とアダプタ規約 `KDH/1`: `docs/development/harness.md`（E05-01）
- 工数の記録形式: `docs/evaluation/measurement-protocol.md` と `docs/evaluation/schemas/effort-record.schema.json`（E06-05）
- ワークスペースの扱いと「通常のRust」の範囲（基準線B）: ADR-0005 §1，§4（`docs/adr/0005-workspace-and-abstraction-gate.md`）

KataDrive側の実装（`examples/cabin-lighting/`）は参照していない．ただし実装担当（AIエージェント）はKataDriveの設計文書（ADR等）を読める立場にあった（§9）．

## 2. 構成

| パス | 内容 |
|---|---|
| `Cargo.toml` | パッケージ `baseline-b`．空の `[workspace]` を持つ独立ワークスペース（ADR-0005 §1）．依存なし，dev-dependencyは `proptest` のみ |
| `Cargo.lock` | 依存の固定（`--locked` で使う） |
| `src/lib.rs` | `#![no_std]` のライブラリ．公開APIの再輸出とcompile-failのdoctest |
| `src/values.rs` | 検査済みの値: 輝度 `Brightness`（0〜100），照度 `Lux`（0〜100000），指令ID `CommandId`（1〜65535）．いずれもprivateフィールドのnewtypeで，`TryFrom<u32>` だけで作る |
| `src/state.rs` | 状態: 要求モード `Mode`（OFF・MANUAL・AUTO・FAULTの列挙型．各モードのパラメータを持つ），保留中指令 `Pending`，状態 `State`（privateフィールド，検査付きの構築子） |
| `src/decision.rs` | 純粋な判断関数 `decide(&State, Event) -> Decision`．遷移表の行ID（T-001〜T-069）をmatchの腕に注記 |
| `src/deadline.rs` | 期限監視 `DeadlineMonitor`（明示的な時刻．入力期限500 ms・応答期限200 ms．§5.4，§7.4） |
| `src/bin/baseline-b-adapter.rs` | `KDH/1` アダプタ（std使用．ライブラリには含まれない） |
| `tests/` | 単体・境界値・プロパティ・シナリオ・期限監視のテスト（§5） |
| `check.sh` | 全検査（§4）．CIの検査 `baseline-rust` がこのスクリプトを実行する |

## 3. 設計

通常のRustの書き方（ADR-0005 §4の基準線B）だけを使った: `enum`・`struct`・newtypeと `TryFrom`，網羅的 `match`，`Result`/`Option`，普通の関数とモジュール，`#[derive]` による標準トレイト．マクロ・コード生成・型状態（typestate）・トレイトによる状態の抽象化は使っていない．

| 仕様上の不変条件 | 実装での表し方 |
|---|---|
| 要求モードは4つのうちちょうど1つ，各モードのパラメータ（LGT-001.1，LGT-001.2） | `enum Mode { Off, Manual(Brightness), Auto(Brightness), Fault(FaultReason) }`．パラメータのないMANUALは書けない（compile-failのdoctest） |
| 輝度0〜100，丸め・飽和しない（LGT-002.1，LGT-002.2） | `Brightness(u8)` のフィールドはprivate．`TryFrom<u32>` は101以上を `Err` にする．`Brightness(101)` は書けない（compile-fail） |
| 照度0〜100000（LGT-002.3） | `Lux(u32)` と `TryFrom<u32>` |
| 自動輝度は切り捨てで20〜80（LGT-002.4） | `Brightness::auto_from(Option<Lux>)`．整数演算のみ |
| 指令IDは1〜65535，0を使わない，65535の次は1，65536以上を切り詰めない（LGT-005.2，LGT-005.5） | `CommandId(NonZeroU16)`．`TryFrom<u32>` は0と65536以上を `Err` にする．`next()` は65535から1へ巡回 |
| 保留中指令は最大1件（LGT-005.2） | `State` の `Option<Pending>` |
| 要求モードと確認済み出力を分ける（LGT-005.1） | `State` の `mode` と `confirmed: Option<Brightness>`（`None` は不明） |
| AUTOの自動輝度は20〜80 | `State::from_parts` が範囲外を `Err` にする．`State` のフィールドはprivateで，構造体リテラルでは作れない（compile-fail） |
| エラーと安全側判断の区別（LGT-004.4） | `DecisionKind` の別の値（`Error`，`SafeSide`） |

判断関数の構成: `decide` は状態をコピーし，イベントごとの `match` で遷移表の状態更新を適用し，その後に指令列の `CMD(t)`（§5.3の規則1〜3）を判定する．遷移表の「条件は遷移前の状態で判定し，状態更新の後にCMD(t)を判定する」順序（§6.1）をそのまま関数の順序にした．イベントの値（輝度・照度・指令ID）は `u32` のまま受け取り，範囲の検査を判断の一部として行う（範囲外は `ERROR`．仕様§5.2，§7.1）．

期限監視: `alloc` を使わないため，応答期限は固定長の配列（`ACK_SLOTS` = 4）で保持する．正しい照明制御から通知を受ける限り保留中指令は最大1件なので，同時に使う枠は1つである．枠が足りない場合は `MonitorError::TooManyPendingAcks` を返す（握りつぶさない）．同じ時刻に複数の期限が切れた場合は期限の時刻順に返し，同時刻では入力期限を先に返す（仕様は同時刻の順序を定めていない．推測による選択）．時刻の巻き戻りは `MonitorError::TimeWentBackwards` とし，期限切れを生成しない（§5.2）．

アダプタ: `KDH/1` の行を解釈してライブラリを呼び，結果を行に書くだけで，判断はしない．値を切り詰めない．`u32` に収まらない値は `ERROR` 応答にする（ゴールデンの最大値は4294967295で，`u32` に収まる）．挨拶で宣言する能力は `decision deadline state inject wide` である．

## 4. 実行方法

前提: リポジトリのルートの `rust-toolchain.toml` の版（Rust 1.97.1）と，ターゲット `thumbv7em-none-eabihf`．`check.sh` はターゲットがなければ `rustup target add` で追加する．

```sh
benchmarks/rust/check.sh          # 全検査（下表の1〜6）
scripts/ci/check.sh baseline-rust # CIと同じ入口（ログは target/ci-logs/baseline-rust.log）
```

| 段 | コマンド（`--manifest-path benchmarks/rust/Cargo.toml` を省略） | 確かめること |
|---|---|---|
| 1 | `cargo fmt --check` | 書式 |
| 2 | `cargo clippy --all-targets --locked -- -D warnings` | clippyの警告ゼロ（既定のlint群．`unsafe_code` はforbid） |
| 3 | `cargo test --locked` | §5の全テスト（doctestのcompile-failを含む） |
| 4 | `cargo build --lib --locked --target thumbv7em-none-eabihf` | stdのないターゲットでライブラリがビルドできる（no_std） |
| 5 | ソースの検査と `cargo tree -e normal,build --target thumbv7em-none-eabihf` | ライブラリ（`src/bin` を除く）が `alloc`・`std` を名指ししない，`#![no_std]` がある，通常・ビルド依存がない |
| 6 | `kd-harness run --golden testdata/golden -- benchmarks/rust/target/debug/baseline-b-adapter` | ゴールデン全16シナリオが `passed` |

段5は文字列の検査であり，`alloc` を使わないことの証明ではない．`core` の型だけで書いたことは，`extern crate alloc` なしで段4のビルドが通ることでも確かめている（`#![no_std]` のクレートは `extern crate alloc` を書かない限り `alloc` の型を使えない）．

## 5. テスト（テスト階層の記録）

E24-01がKataDriveのコアに求める区分（unit・境界値・property・compile-fail）に合わせて記録する．E24-01は未着手（2026-12-07時点）のため，区分名はE24-01のIssue本文（Scope）から取った．加えて，区分外のシナリオテストとゴールデン一致を併記する．

| 区分 | ファイル | テスト数 | 内容 |
|---|---|---|---|
| unit（要求ごと・遷移表の行ごと） | `tests/transitions.rs` | 20 | 遷移表の全69行に手書きの期待値（判断種別・理由・指令・次状態）を1件ずつ持つ．要求IDごとのテスト（19件）は，遷移表がその要求IDに結び付けた行を全て実行する．残る1件は69行が漏れなく1件ずつあり，判断種別と理由コードが遷移表と一致することを確かめる |
| unit | `src/values.rs`（`#[cfg(test)]`） | 2 | 輝度の範囲，指令IDの巡回 |
| unit（期限監視） | `tests/deadline.rs` | 7 | 起点の更新規則，応答による停止，期限の順序，時刻の巻き戻り（境界値を含む．下の行） |
| 境界値 | `tests/boundary.rs` | 7 | 輝度0・1・99・100・101・255・256・65535・65536・`u32::MAX` と0〜255の全値，照度0・100000・100001，換算の境界（0・16・17・999・1000・100000 lx，未受信），指令ID 0・1・65535・65536・65537，65535→1の巡回，復帰条件の各成分 |
| 境界値（期限） | `tests/deadline.rs` | （上に含む） | 入力期限499・500 ms，応答期限199・200 ms，200 msちょうどの応答 |
| property | `tests/properties.rs` | 5 | proptestによる．自動輝度の範囲と単調性（全照度），範囲内の輝度だけ受理，任意の有効状態×任意のイベントで判断の不変条件（決定性，ERROR・REJECTED・IGNOREDで状態不変，保留中に新しい指令を出さない，確認済み出力は一致した応答でのみ変わる，FAULTの出入りの条件，FAULT中はREQ_OFFだけが指令を出す，INPUT_TIMEOUTは消灯目標），初期状態からの任意のイベント列で同じ不変条件，FAULT中の点灯要求の拒否 |
| compile-fail | `src/lib.rs`（doctest） | 3 | 範囲外の輝度の直接構築，パラメータのないMANUAL，構造体リテラルによる状態の構築が，いずれもコンパイルできない |
| シナリオ（区分外） | `tests/scenarios.rs` | 3 | 判断関数と期限監視を仮想時計で組み合わせる: 無応答の機器で照度が変わり続けても最初の指令から200 msでFAULT（LGT-005.6），入力期限切れ後に自動で点灯へ戻らない（LGT-004.3），FAULT中の消灯失敗後のINPUT_TIMEOUTで指令が出ない（LGT-003.4） |
| ゴールデン一致（区分外） | `check.sh` 段6 | 16シナリオ | `kd-harness` による（§6） |

合計47件（ゴールデンを除く）．各テストの名前またはdocコメントに要求IDを書いた．

プロパティテストの再現: proptestは失敗した入力を縮小し，その乱数の種を `benchmarks/rust/proptest-regressions/` に保存して，次の実行で最初に再生する（proptestの既定の動作．2026-12-07時点で失敗はなく，ファイルはない）．乱数の種を固定して実行する場合は環境変数 `PROPTEST_RNG_SEED` を使う（未確認: 本書の作成時には試していない）．各プロパティの試行回数はproptestの既定（256件）である．

### 5.1 意図的な欠陥の検出

テストが実装の写しになっていないことの確認として，7種類の欠陥を1つずつ入れ，テストとゴールデンで検出されることを確かめた（`evidence/test/2026-12-07-e05-03-baseline-b/out/mutants.md`）．全7種がテストで検出された．ゴールデンは6種を検出し，「復帰条件の保留中指令の検査を外す」欠陥は検出しなかった（ゴールデンに，確認済み出力が0のまま保留中指令があるFAULTでRESETする手順がないため．推測を含む．オラクルの変更はE06-02の範囲であり，本Issueでは行わない）．

## 6. ゴールデン一致

2026-12-07のローカル実行で，全16シナリオ（判断13，期限監視3）が `passed`，`not_run`・`not_compared` はない（能力 `state`・`inject`・`wide` を宣言したため，状態の7項目も比較され，S12の状態注入とS13の範囲外値も実行された）．報告のJSONは `evidence/test/2026-12-07-e05-03-baseline-b/out/golden.json` にある．

## 7. 依存

| 種類 | crate | 版 | ライセンス | 用途 |
|---|---|---|---|---|
| 通常の依存 | なし | － | － | － |
| dev-dependency | `proptest` | 1.12.0（`=` で固定．既定のfeatureを外し `std` のみ） | MIT OR Apache-2.0（`cargo info proptest` の表示．2026-12-07確認） | プロパティテスト |

`proptest` が引き込む推移的な依存（`rand` 等）もテスト用途だけである（`cargo tree -e normal,build` に現れない）．`Cargo.lock` に固定した．

## 8. 工数

E06-05の形式（`katadrive.effort-record` 1.0.0）で記録した: `evidence/test/2026-12-07-e05-03-baseline-b/raw/effort-record.json`（`data_status: "reference"`，`task: "initial_implementation"`，`actor_type: "ai"`）．AIエージェントの壁時計時間であり，人時ではない（measurement-protocol §6.1）．人間の実装工数の推定に使わない．

## 9. 既知の制限・未確認事項

- **中立性．** 実装担当は同じリポジトリでKataDriveの設計文書を読めるAIエージェントである（IssueのRisks）．KataDriveの設計に寄せた書き方をしていないか，逆に弱く書いていないかは，E05-05の独立レビューで確認する（未実施）．
- **ベースラインAとの比較．** ベースラインA（C，E05-02）とD（E05-04）は本Issueの時点で存在せず，同等性は確認していない．
- **ターゲット上の実行．** 段4はビルドのみで，MCU上で実行していない．性能（実行時間・ROM・RAM・スタック）は測っていない（E06-06，E17の範囲）．
- **GitHub Actions．** `ci-baseline-rust.yml` は追加したが，2026-12-07時点でこのアカウントのジョブにランナーが割り当てられず，GitHub上では未実行である．同じコマンドのローカル実行の記録は `evidence/test/2026-12-07-e05-03-baseline-b/record.md` にある．
- **期限監視の同時刻の順序．** 同時刻に複数の期限が切れた場合の順序は仕様にない．ゴールデンにも該当する手順はない．
- **`proptest` の版の新しさ．** 1.12.0の公開日は確認していない（未確認）．
