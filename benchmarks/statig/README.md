# ベースラインD: 既存状態機械OSS（statig）による照明例題の実装

状態: 初版（2026-12-07）．Issue: E05-04（#62）．要求ID: `EXP-01`，`LGT-001`，`LGT-003`（実装は `LGT-002`・`LGT-004`・`LGT-005` も含む照明例題の全要求を対象にする）．

比較実験の比較対象D（`docs/evaluation/preregistration.md` §2.1「既存の状態機械・組み込みOSS」）として，照明例題（`docs/requirements/lighting.md` 確定版 v1，遷移表 `docs/requirements/lighting-transitions.csv`）を，E02-01で第一候補に選定した状態機械crate **statig 0.4.1** で実装した．研究用のベースラインであり，車両での使用や安全性を意図しない（`lighting.md` §1）．

本書の区分: 「確認」は本Issueで実行・読解して確かめたこと，「推測」は解釈，「未確認」は確かめていないことを表す．

## 1. 構成

| パス | 内容 | 層（参考） |
|---|---|---|
| `Cargo.toml`，`Cargo.lock` | 独立したCargoワークスペース（空の `[workspace]`．ADR-0005 §1）．ルートのワークスペースからは `exclude = ["benchmarks"]` で外れている | — |
| `src/machine.rs` | 照明制御の階層型状態機械（statigの `#[state_machine]`） | 状態機械 |
| `src/controller.rs` | statigの状態機械を「入力1つ→判断1つ」の形に包むラッパー，状態のスナップショットと注入 | ラッパー |
| `src/model.rs`，`src/values.rs` | 入力・イベント・判断・指令・理由コード，範囲検査済みの値型（輝度・照度・指令ID） | 値・型 |
| `src/deadline.rs` | 期限監視（§5.4，§7.4）．通常のRustで書いた（§4.4） | 期限監視 |
| `src/bin/kdh-adapter.rs` | 共通テストハーネスのアダプタ（規約 `KDH/1`，`docs/development/harness.md` §3）．std を使うホスト用の実行ファイル | アダプタ |
| `tests/` | 単体・境界値・遷移表の行単位・プロパティのテスト（§7） | テスト |
| `ci.sh` | CIと同じ検査をローカルで実行するスクリプト（§3） | — |

ライブラリ（`lighting_statig`）は `#![no_std]` で，ヒープ確保を使わない．アダプタと `tests/` だけが std を使う．

## 2. 使用crateの版とライセンス

2026-12-07に crates.io API（`https://crates.io/api/v1/crates/statig`，`.../statig/0.4.1`，`.../statig_macro`）とGitHub API（`https://api.github.com/repos/mdeloof/statig`）で確認した．

| crate | 版 | ライセンス | 用途 | 確認した事項 |
|---|---|---|---|---|
| statig | 0.4.1（`=0.4.1` で固定） | MIT | 状態機械（ライブラリが依存） | 最新版．公開 2025-07-05．以降のリリースなし．リポジトリ `mdeloof/statig` は archived でない（最終push 2025-11-29）．既定のfeatureは `macro` のみ．crate の SHA-256（crates.io の checksum）`03c04b4a9f2d66294d63bdd8df834caad9f8e181997c3cf766b6b4f6d12d4fbc` |
| statig_macro | 0.4.0 | MIT | `#[state_machine]` 手続きマクロ（ホストでだけ動く） | statig 0.4.1 の依存 `^0.4.0` の最新版．checksum `8090ca395ee30c4b38fee68cf4ddf0bcc5f01aa83364cd4c3ec737a1596dab4d` |
| proc-macro-error2 2.0.1，proc-macro-error-attr2 2.0.0，proc-macro2 1.0.107，quote 1.0.47，syn 2.0.119 | 同左 | MIT OR Apache-2.0 | statig_macro の推移的依存（手続きマクロ．ターゲットのバイナリには入らない） | `cargo metadata` |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | 同上 | `cargo metadata` |
| proptest | 1.12.0（`=1.12.0` で固定） | MIT OR Apache-2.0 | プロパティテスト（dev-dependency．ライブラリにはリンクしない） | 公開 2026-10-10 |

- 通常の依存（dev-dependencyを除く）は statig とその推移的依存の計8 crate（本crateを除く）である．dev-dependency を含めると55 crate（`cargo metadata` の解決結果．他プラットフォーム用の crate を含む）．`Cargo.lock` の SHA-256 は `6a54c77dabeb5c6250e88ee0cc4a4565e7d66e7d1bb51d1caf15519b609efafd`．
- ライセンスの許可リストによる検査（E27-04）は未整備であり，本Issueでは許可可否を判断していない（未確認）．上表は各crateのメタデータの `license` 欄をそのまま書いた．
- アドバイザリ検査（`scripts/security/audit.py --lockfile benchmarks/statig/Cargo.lock`，cargo-audit 0.22.2，advisory-db `c3bc49d6e15567a54597cb9be2abb292001b7f6e`）の結果は `passed`．警告1件: `RUSTSEC-2026-0173`（proc-macro-error2 は保守終了，`unmaintained`）．§5 の L-08．

## 3. 実行方法

```sh
benchmarks/statig/ci.sh                  # 下の全手順（CIの .github/workflows/baseline-statig.yml と同じ）

# 個別に実行する場合（リポジトリのルートから）
cargo test --manifest-path benchmarks/statig/Cargo.toml --locked
cargo clippy --manifest-path benchmarks/statig/Cargo.toml --all-targets --locked -- -D warnings
cargo build --manifest-path benchmarks/statig/Cargo.toml --lib --locked --target thumbv7em-none-eabihf
cargo build --manifest-path benchmarks/statig/Cargo.toml --locked --bin kdh-adapter
cargo build -p kd-harness --locked --bins
target/debug/kd-harness run --golden testdata/golden -- benchmarks/statig/target/debug/kdh-adapter
```

ツールチェーンはルートの `rust-toolchain.toml`（Rust 1.97.1．ADR-0006）が `benchmarks/statig/` にも適用される．アダプタの挨拶は `KDH 1 statig-lighting decision deadline state inject wide` で，ハーネスの5つの能力を全て宣言する（`not_run`・`not_compared` は生じない）．

## 4. 設計（statigの慣用的な使い方）

「慣用的な使い方」の基準は，E02-01の申し送り（`docs/research/landscape/rust-embedded.md` §7）に従い，statig 0.4.1 のREADMEとリポジトリの examples（タグ `0.4` のコミット `df8d13045b1fe85fff63ab26343cf7948613b770` の `examples/macro/blinky`，`examples/macro/calculator`）と，crate に含まれるテスト（`tests/state_local_storage_macro.rs`，`tests/external_context.rs`）とした．2026-12-07に読んだ．

### 4.1 状態の階層

```text
Top
├── normal（superstate）: OFF・MANUAL・AUTO に共通する行
│   ├── off
│   ├── manual { brightness }   手動輝度（状態ローカル記憶）
│   └── auto   { brightness }   自動輝度（状態ローカル記憶）
└── fault  { reason }           故障理由（状態ローカル記憶．local_storage 属性）
```

- 要求モード（LGT-001）は statig が生成する `State` 列挙型そのものであり，4つの葉状態のちょうど1つを取る．各モードのパラメータは状態ローカル記憶として葉状態が持つ（LGT-001.2）．
- 要求モード以外の状態変数（確認済み出力・保留中指令・最終環境光・次の指令ID．§4）は共有記憶（`Lighting` 構造体）に置いた（LGT-005.1）．
- 遷移表でOFF・MANUAL・AUTOに共通する行（要求，入力期限切れ，一致しない応答，失敗応答・応答期限切れによるFAULTへの遷移，RESETの無視）は superstate `normal` が処理する．葉状態は自分のデータに依存する行だけを処理し，残りを `Super` で親へ渡す: 一致した成功応答（目標出力が葉ごとに違う．T-009・T-026・T-043）と，AUTOのSAMPLE（自動輝度を更新する．T-040）．
- FAULTは `normal` の外に置いた．FAULT中の拒否・指令の抑止（LGT-003）は `fault` の1つの関数にまとまる．
- 判断（理由コードと指令）は context（`Option<Decision>`）に書く．statig のハンドラの戻り値 `Outcome<State>` は遷移先しか表せないためである（L-01）．

### 4.2 範囲外の値（ERROR）は状態機械の前で判定する

入力（`Input`．値は未検査の `u32`）を `TryFrom` で検査済みのイベント（`Event`．`Brightness`・`Lux`・`CommandId` を持つ）へ変換し，変換できない場合は状態機械へ渡さず ERROR（INVALID_BRIGHTNESS・INVALID_SAMPLE・INVALID_COMMAND_ID）を返す．遷移表のERRORの行は全状態で同じ条件・同じ結果（状態を変えない，指令なし）であり（LGT-004.4），状態に依存しないためである．状態機械のハンドラは検査済みの値だけを受け取る．

### 4.3 ラッパー（`Controller`）

statig の状態機械は `handle(&event)` で状態を進め，結果を返さない．比較の入出力（判断種別・理由コード・指令・次状態）を得るために，次の薄いラッパーを書いた．記述量はラッパーとして別に数える（§8．E02-01の申し送り）．

- `handle(Input) -> Decision`: ERRORの判定（§4.2），`handle_with_context` の呼出し，context からの判断の取出し．
- `snapshot()`: `State`（要求モード）と共有記憶から，§4の状態全体を組み立てる．
- `from_snapshot()`: 状態の注入（ゴールデンのS12）．statig の `UninitializedStateMachine::{state_mut, inner_mut}`（安全な関数）で初期化前の状態を書き換えてから `init` する（L-06）．

### 4.4 期限監視は通常のRust

期限監視（§5.4，§7.4）は statig を使わず，通常のRustの構造体で書いた．期限監視は「明示的に与えられた時刻で期限の経過を判定するタイマーの集合」であり，イベントに応じてモードを切り替える状態機械ではないと判断したためである（推測を含む設計判断）．statig で書くことも可能だが，状態を「入力期限の監視中／生成済み」の2つと応答期限の表に分けることになり，記述量が増えると見込んだ（未検証）．応答期限は最大4件まで同時に監視する（`MAX_ACK_DEADLINES`．照明制御は保留中指令を1件に限るので通常は1件．超えた場合は誤りを返す）．同じ時刻に複数の期限が来た場合の順序は期限の時刻順とし，同時刻では入力期限を先にした（仕様に同時刻の定めはない．未確認の前提）．

ベースラインA・B・C も期限監視を持つ必要があるため，比較の際は §8 の表で期限監視を状態機械と分けて数える．

## 5. 実装で遭遇した制約

statig 0.4.1 を使ったことで生じた制約と回避策．「確認」はコンパイル・実行・ソースの読解のいずれかで確かめた．

| ID | 制約 | 確認方法 | 影響と回避策 |
|---|---|---|---|
| L-01 | ハンドラは `Outcome<State>`（`Handled`・`Super`・`Transition`）しか返せず，判断や指令を返す経路がない | 確認（README，`src/outcome.rs`） | 判断を context（`Option<Decision>`）に書き，ラッパーで取り出す（§4.3）．全てのイベントで判断が書かれることは型で保証されず，ラッパーの `expect` と遷移表の全行テスト（§7）で確かめる．`decide(state, event) -> Decision` の純粋関数の形にはならない（E02-01の推測を確認） |
| L-02 | `init`（遅延初期化を含む）で初期状態の entry action が実行される | 確認（`src/blocking/inner.rs` の `init_with_context`） | 指令の決定（CMD(t)）を entry action に置くと，起動時にOFF指令（指令ID 1）が出てしまい，仕様（§4: 起動時は指令なし）とゴールデンのS01に反する．指令はハンドラ内で決定した．statig の特徴である entry/exit action は使っていない |
| L-03 | マクロが生成する `State`・`Superstate` 列挙型と各バリアントに文書コメントを付ける方法がない | 確認（`missing_docs` の警告） | `machine` モジュールだけ `#[allow(missing_docs)]` とした |
| L-04 | ハンドラの引数（イベント・状態ローカル記憶）は参照で受け取る必要がある（値で受けると `input must be passed as a reference` でコンパイルエラー） | 確認（コンパイル） | clippy pedantic の `trivially_copy_pass_by_ref`（小さな `Copy` 型の参照渡し）を `impl` ブロックで許可した |
| L-05 | 生成される状態のコンストラクタ（`State::off()` 等）の可視性はハンドラ関数と同じ（非公開）．バリアント名はハンドラ名をPascalCaseにした暗黙の名前（`off` → `State::Off {}`） | 確認（コンパイルエラー E0624） | ラッパーではバリアントを直接構築した（`State::Manual { brightness }`）．ハンドラ名を変えるとラッパーのバリアント名も変わる |
| L-06 | 状態が `State`（要求モード）と共有記憶に分かれ，全体を1つの値として取り出す・注入するAPIはない．`InitializedStateMachine`・`StateMachine` の `inner_mut`・`state_mut` は `unsafe fn` | 確認（`src/blocking/state_machine.rs`） | スナップショットの組立てと注入をラッパーで書いた．本crateは `unsafe_code = "forbid"` のため，注入は初期化前の `UninitializedStateMachine` の安全な `state_mut`・`inner_mut` で行う |
| L-07 | superstate は子の状態ローカル記憶を同じ名前の引数で借用できるが，その記憶を持たない子（OFF）がある場合は使えない | 確認（`normal` に `brightness` 引数を足すとコンパイルエラー E0425） | 一致した成功応答（目標出力が葉ごとに違う）を3つの葉でそれぞれ処理した（同形の3行．共通処理は `Lighting::confirm`） |
| L-08 | 手続きマクロの推移的依存 proc-macro-error2 2.0.1 に，将来のRustでエラーになる記述がある（`cargo` の future-incompat 警告．rust-lang/rust#127909）．RustSec で保守終了（RUSTSEC-2026-0173） | 確認（`cargo report future-incompatibilities`，cargo-audit） | ビルドは警告で通る．マクロはホストでだけ動き，ターゲットのバイナリには入らない．将来のRustで statig_macro がビルドできなくなる可能性がある（推測）．`macro` feature を外してトレイトを手書きする方法（README「Implementation」節，examples の `no_macro`）はあるが，慣用的な使い方から外れるため採らなかった |
| L-09 | `before_transition` フックの引数が（遷移先，遷移元）の順で渡される（`after_transition` は（遷移元，遷移先）） | 確認（`src/blocking/inner.rs` の読解と，最小の例で `before_transition source=B target=A` を出力．証跡 `raw/hook-order-check.rs`） | 本実装はフックを使わないため影響なし．フックで遷移を記録する場合は注意が要る．上流に既知の問題として報告されているかは未確認（第三者への連絡はしていない） |
| L-10 | 最終リリースが 2025-07-05（0.4.1）で，以後のリリースがない | 確認（crates.io API） | 保守状況の判断は E05-05・E07-05 に委ねる |
| L-11 | 状態のどのハンドラも処理しないイベントは暗黙の `Top` で「処理済み」になり，エラーにならない | 確認（README「Implementation」節） | 葉状態は `_ => Super` とし，`normal` と `fault` で `Event` を網羅的に `match` した．網羅性はコンパイラが確かめる |
| L-12 | statig 0.4.1 の内部に `unsafe` ブロックがある（`src/blocking/superstate.rs` の2箇所．superstate の判別子（`Discriminant`）を寿命の異なる型へ `transmute` して比較する）．公開APIの `unsafe fn` は `inner_mut`・`state_mut`（blocking で4つ） | 確認（ソースを `grep` で読んだ．2026-12-07） | 本crateは `unsafe_code = "forbid"` だが，依存の `unsafe` は禁止されない．superstate を持つ状態間の遷移でこの経路を通る（推測．呼出し関係はソースの読解による）．健全性は評価していない（未確認）．比較の際，ベースラインBとの差（依存に `unsafe` を含むか）として記録する |

statig を使わない場合と比べた記述量の差は，ベースラインB（E05-03）の実装が揃った時点で比べる（本Issueでは比べていない）．

## 6. no_std 対応の確認

- 確認: statig 0.4.1 の `src/lib.rs` は無条件に `#![no_std]` である（ソースを読んだ）．
- 確認: 本crateのライブラリは `#![no_std]` で，`alloc` を使わない．`cargo build --lib --locked --target thumbv7em-none-eabihf`（Rust 1.97.1）が成功した（証跡 `logs/ci.log`）．
- 未確認: MCU実機での実行，ROM・RAM・スタックの使用量（E06-06・E17で扱う）．

## 7. テスト

E24-01 が KataDrive に求めるテスト階層（unit・境界値・property・compile-fail）と同じ区分で記録する．全て `cargo test --locked` で実行される．

| 区分 | ファイル | 件数 | 内容 |
|---|---|---|---|
| unit（要求ごと） | `tests/requirements.rs` | 15 | テスト名の先頭が要求ID（`lgt_003_1_...` は LGT-003.1）．LGT-001.1〜LGT-005.6 と LGT-004.4 |
| unit（遷移表の行単位） | `tests/transition_table.rs` | 1（69行・計5,904ケース） | 遷移表のCSVを読み，各行の条件を満たす事前状態と入力（範囲内・境界・範囲外）を組み合わせ，判断種別・理由コード・指令・次状態の全項目を，CSVの列から導いた期待値と比べる．期待値の導出は実装と独立にテスト側で書いた．全69行が1回以上踏まれることも確かめる |
| 境界値 | `tests/boundaries.rs`，`tests/deadline.rs` | 6＋7 | 輝度 0・100・101・255・256・`u32::MAX` と0〜255の全値，照度 0・16・17・999・1000・100000・100001，指令ID 0・1・65535・65536・65537 と巡回 65535→1，期限 499/500 ms・199/200 ms |
| property | `tests/properties.rs` | 3 | proptest．任意の入力列で，ERROR・REJECTED・IGNOREDが状態を変えない，保留中は新しい指令を出さない，確認済み出力は一致した応答でだけ変わる，FAULTから出るのは復帰条件付きRESETだけ，FAULT中に指令を出すのはREQ_OFFだけ，自動輝度は20〜80，決定性．失敗時は最小化した入力とseedを `tests/properties.proptest-regressions` に残し，次回の実行で再実行する |
| compile-fail | `src/lib.rs`，`src/values.rs` の doctest（`compile_fail`） | 4 | 理由なしのFAULT状態，検査なしの輝度・指令IDの構築，生の整数を輝度とするSET指令がコンパイルできないこと．`compile_fail` はどのコンパイルエラーでも成功するため，1行に限り，意図した理由（E0063・E0423・E0308）で失敗することを別に確かめた（証跡 `record.md`） |
| ゴールデンシナリオ | `kd-harness run`（`ci.sh`） | 16シナリオ・215ステップ | `testdata/golden/` の全シナリオ（判断13，期限監視3） |

`tests/properties.proptest-regressions` の1件は，テスト自身の誤り（一致した応答で保留中指令が解消された直後の指令発行を「保留中の発行」と誤って判定した）を修正する前に記録されたものである．実装の誤りではない．proptest の推奨に従い保存する．

意図的な欠陥の検出（E24-01 の検証計画と同じ方法）: 6種類の欠陥を1つずつ入れた実装で，テストがそれぞれ失敗することを確かめた（証跡 `mutants.py`，`logs/mutant-*.log`）．復帰条件から保留中指令の確認を外した欠陥（m1）は，テストでは検出されたが，ゴールデンの全16シナリオは合格した．ゴールデンに「FAULTで確認済み出力0かつ保留中指令ありのRESET」が含まれないためである（事実．E06-02への申し送り）．

## 8. 記述量

`rustfmt` 済みのソースで，空行とコメント行（`//` で始まる行．文書コメントを含む）を除いた行数（証跡 `out/loc.txt`．数え方は単純な行数で，論理的な複雑さは表さない）．

| 区分 | ファイル | コード行 |
|---|---|---|
| 状態機械（statig） | `src/machine.rs` | 224 |
| ラッパー | `src/controller.rs` | 91 |
| 値・型・イベント・判断 | `src/values.rs`，`src/model.rs`，`src/lib.rs` | 77＋145＋11 |
| 期限監視（通常のRust） | `src/deadline.rs` | 129 |
| アダプタ（KDH/1） | `src/bin/kdh-adapter.rs` | 246 |
| テスト | `tests/` | 1046 |

## 9. 実装工数

E06-05の形式（`katadrive.effort-record` 1.0.0）で記録した: `evidence/test/2026-12-07-e05-04-statig-baseline/raw/effort-record.json`（`data_status: "reference"`，`task: "initial_implementation"`，実施者種別 `ai`）．AIエージェントの壁時計時間であり，人時ではない（measurement-protocol.md §6.1）．区間はセッション記録のツール呼出しの時刻から再構成した（同 §6.4）．

| 区分 | AI壁時計時間（時間） |
|---|---|
| 実装（読解・設計を含む） | 0.118 |
| 学習（statig） | 0.024 |
| テスト作成 | 0.066 |
| 設定（CI・検査スクリプト） | 0.017 |
| 文書更新（本書） | 0.033 |
| 証跡収集 | 0.087 |
| 合計（`task_start` から `handoff_ready` まで） | 0.345 |

- 全テストの初回成功（`tests_all_passed`）は開始から約11.5分，全テストとゴールデンの一致（`oracle_matched`）は約13分．人の介入は0件．トークン数はセッション記録から集計した（記録の `ai_usage`）．
- 検査: `python3 scripts/evaluation/validate_effort_record.py --summary <記録>` が `OK`．
- 参考値である（`data_status: "reference"`）．実装者はゴールデンの期待値を読みながら実装しており，情報遮断の条件は適用していない．AIの1回の実行であり，人間の開発者の工数を推定する根拠にしない（measurement-protocol.md §6.1）．PR作成などの `handoff_ready` 以後の作業は含まない．

## 10. 既知の制限・未確認事項

- 実装とテストとアダプタは同じ作成者（同じAIエージェントのセッション）が書いた．テストの期待値（遷移表の解釈）を実装と独立に書いたが，作成者の独立性はない．ベースラインの同等性・慣用性の独立レビュー（E05-05．BEQ-05〜BEQ-07，BEQ-10，BEQ-11）は未実施である．
- 作成者はKataDriveの計画文書を読んでいる（中立性のリスク．E05-03のRisksと同じ）．
- 「慣用的な使い方」は statig の README・examples・テストとの照合による本書作成者の判断であり（推測），E05-05 で確認する．
- Lint は clippy の pedantic を有効にし `-D warnings` とした．許可した Lint は `doc_markdown`（仕様の識別子），`missing_docs`（L-03），`trivially_copy_pass_by_ref`（L-04），テストの補助関数の `unnecessary_wraps` の4つ．比較対象間の Lint 設定の揃え方（EQ-8，BEQ-07）は E05-05・E19-07 で決める．
- GitHub Actions 上のCI（`.github/workflows/baseline-statig.yml`）は，このアカウントでランナーが割り当てられないため未実行である（2026-12-07時点）．同じコマンド（`benchmarks/statig/ci.sh`）をローカルで実行した記録が証跡にある．
- 期限監視の同時刻の順序（§4.4），4件を超える応答期限の扱いは仕様に定めがなく，本実装の選択である．
- アダプタの `NOTIFY` は `ACK_OK`・`ACK_FAIL` のときだけ応答期限を止める（§7.4）．イベント名以外の情報（判断種別など）からは止めない．
