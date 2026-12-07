# kd-lighting-domain: 照明例題のドメイン型と判断関数

状態: 第2版（2026-12-08）．Issue: E07-02（#72，型），E08-02（#75，判断関数 `decide`）．要求ID: `CORE-02`，`CORE-03`，`CORE-04`，`LGT-001`〜`LGT-005`，`RT-01`（研究仮説 `H2`）．

本crate（`examples/cabin-lighting/domain/`，パッケージ `kd-lighting-domain`，層 `domain`）は，照明例題の検証済み値型・直和型・直積型を置く．Issueのマニフェスト上のパス `crates/domain-core/src/`，`crates/domain-core/src/decide.rs`，`crates/domain-core/tests/compile_fail/` は，ADR-0005 §4の読み替えにより本crateの `src/`，`tests/compile_fail/` である．

研究用の仮仕様（`docs/requirements/lighting.md` 確定版 v1）に対する比較実験用の実装であり，車両の機能ではない．安全性・規格への適合を主張しない．

## 1. 根拠とした文書

- 仕様: `docs/requirements/lighting.md` §2，§4，§5（E06-01）
- 構成要素と責務: ADR-0008（`docs/adr/0008-state-model.md`，E08-01）§1〜§3
- 名前: ユビキタス言語 `docs/domain/lighting-ubiquitous-language.md`（E07-01）．本Issueで名前を決めた4行（UL-009，UL-039，UL-122，UL-177）を同じPRで更新した
- crateの置き場所・依存・featureの規則: ADR-0004，ADR-0005（§2のC1，§7，§8.2の基準線B）
- 比較対象: ベースラインB `benchmarks/rust/`（E05-03）
- 工数の記録形式: `docs/evaluation/measurement-protocol.md`（E06-05）

## 2. 構成

| パス | 内容 |
|---|---|
| `src/lib.rs` | `#![no_std]`，`#![forbid(unsafe_code)]`．公開APIの再輸出 |
| `src/value.rs` | 検証済み値型: `Brightness`（0〜100），`AutoBrightness`（20〜80），`OnBrightness`（1〜100），`Lux`（0〜100000），`CommandId`（1〜65535），エラー `OutOfRange` |
| `src/mode.rs` | 直和型 `RequestedMode`（Off／Manual／Auto／Fault）と `FaultReason` |
| `src/event.rs` | 直和型 `LightingEvent`（9種．値は検証前の `u32`） |
| `src/command.rs` | 直和型 `Command`（NoChange／Set／Off）と保留中指令 `PendingCommand` |
| `src/state.rs` | 直積型 `LightingState`（要求モード・確認済み出力・保留中指令・最終環境光・次の指令ID）．`decide` だけが使うcrate内の `with_*` 関数（新しい値を返す） |
| `src/decision.rs` | 判断の直和型 `Decision`（判断種別ごとのバリアント），理由コード型5種，平坦な取り出し（`kind`・`reason`・`command`・`next_state`）（E08-02） |
| `src/decide.rs` | 純粋な判断関数 `decide`（検証と遷移の2段．§10）（E08-02） |
| `tests/values.rs` | 全u8・境界値のテスト（§4） |
| `tests/types.rs` | 直和型・直積型のテスト |
| `tests/compile_fail.rs` | trybuildの実行器．`tests/compile_fail/*.rs` がコンパイルエラーになり，`tests/compile_fail/pass/*.rs` がコンパイルできることを確かめる |
| `tests/compile_fail/` | compile-failの14件と，期待するコンパイラの出力（`.stderr`） |
| `tests/golden.rs` | ゴールデンオラクル（`testdata/golden/s*.jsonl`）の全13シナリオの再生（E08-02） |
| `tests/properties.rs` | proptestによるプロパティテストと全照度の換算検査（E08-02） |
| `tests/purity.rs` | ソースの語句検査（大域状態・時刻・I/O・ヒープ・ループ・再帰・ワイルドカード腕）（E08-02） |
| `tests/decision.rs` | 判断の型（理由コード17種の名前と種別，平坦な取り出し）（E08-02） |

遷移関数（`decide`）と判断の型（`Decision`，理由コード）はE08-02で追加した（§10）．

## 3. 型の設計

通常のRust（ADR-0005 §8.2の基準線B: `enum`・`struct`・newtypeと `TryFrom`，`#[derive]` による標準トレイト）だけを使った．マクロ・trait階層・Typestate・外部依存（dev-dependencyを除く）はない．

| 仕様上の不変条件 | 型での表し方 | 確かめるテスト |
|---|---|---|
| 輝度は0〜100．範囲外を丸め・飽和しない（LGT-002.1，LGT-002.2） | `Brightness(u8)` のフィールドは非公開．構築は `TryFrom<u8>`・`TryFrom<u32>` だけで，範囲外は `Err(OutOfRange)` | `values.rs` の全u8検査，compile-fail 2件 |
| 要求モードは4つのうちちょうど1つ，各モードが自分のパラメータを持つ（LGT-001.1，LGT-001.2） | `enum RequestedMode { Off, Manual(Brightness), Auto(AutoBrightness), Fault(FaultReason) }` | compile-fail 6件，`types.rs` |
| AUTOの自動輝度は20〜80（`lighting.md` §4） | 別の値型 `AutoBrightness`．`Auto` は `Brightness` を受け取らない | compile-fail（`mode_auto_with_unchecked_brightness`），全u8検査 |
| 0のSETは存在しない（`lighting.md` §5.3，ADR-0008 D-6） | `Command::Set` の輝度は `OnBrightness`（1〜100，内部は `NonZeroU8`） | compile-fail（`command_set_with_zero_brightness`），全u8検査 |
| 照度は0〜100000（LGT-002.3） | `Lux(u32)` と `TryFrom<u32>` | 境界値テスト，compile-fail 1件 |
| 指令IDは1〜65535，0を使わない，65535の次は1（LGT-005.2，LGT-005.5） | `CommandId(NonZeroU16)`．`TryFrom<u16>`・`TryFrom<u32>`，`next()` | 1〜65535の全値と境界値，巡回，compile-fail 1件 |
| 要求モード・確認済み出力・保留中指令を別に持つ（LGT-005.1，ADR-0008 S-1） | `LightingState` の別のフィールド．確認済み出力は `Option<Brightness>`（`None` = 不明） | `types.rs`（初期状態） |
| 保留中指令は最大1件（LGT-005.2，S-3） | `Option<PendingCommand>` | （構造による） |
| 状態をドメインの外で組み立て・変更しない（ADR-0008 S-8） | `LightingState` のフィールドは非公開，setterなし．公開の構築は `initial()`（と `Default`）だけ | compile-fail 2件 |
| 範囲外の値もイベントとして照明制御へ届く（ADR-0008 E-1） | `LightingEvent` の値は検証前の `u32` | `types.rs` |

ADR-0008が本Issueに委ねた選択:

- **S-5（指令IDの型）**: `NonZeroU16` を包む `CommandId` を採った．
- **D-6（SETの輝度から0を除く方法）**: 型で除く方を採り，値型 `OnBrightness`（1〜100）を追加した．判断関数の不変条件とテストで保証する案に比べ，E08-02の実装の誤りで0のSETを作れない．費用は値型1つ（`src/value.rs` の約45行．docコメントを含む）と，判断関数で `Brightness` から変換する1箇所である（E08-02）．
- **S-2（確認済み出力）**: ADR-0008のスケッチは専用の列挙型 `ConfirmedOutput { Unknown, Known(Brightness) }` だったが，用語集UL-029・UL-030の提案どおり `Option<Brightness>` とした．どちらも「不明」と「0」を区別できる直和型であり，型を増やす利点が見当たらなかったため（判断）．
- 状態の検証付き構築関数（ADR-0008 仮定A-3）は作っていない．E15-01・E16-01で必要になった時点で追加する．

整数の幅（イベントの `u32`）は暫定であり，E07-03・E16-01で決める．照度から自動輝度への換算（`lighting.md` §5.2）はE08-02で `AutoBrightness::from_lux` として追加した．演算のオーバーフロー方針は暫定であり，E07-03で決める．

## 4. テスト

| 区分 | ファイル | 件数 | 内容 |
|---|---|---|---|
| 全u8・境界値 | `tests/values.rs` | 7 | `Brightness` の全u8（0〜100だけ成功，値が変わらない）と `u32` の境界（256・65536・`u32::MAX` 等を切り詰めない），`AutoBrightness`・`OnBrightness` の全u8，`Lux` の境界，`CommandId` の1〜65535の全値・0・65536以上・巡回 |
| 直和型・直積型 | `tests/types.rs` | 6 | 初期状態，各モードのパラメータと目標出力，モードの排他性，保留中指令，指令の種類，範囲外の値を運ぶイベント |
| compile-fail | `tests/compile_fail.rs`（trybuild） | 14＋1 | 下表の14件がコンパイルエラーになり，エラーが `.stderr` と一致する．対照の `pass/valid_construction.rs` がコンパイルできる |

compile-failの14件（公開APIから不正な値・組を作る試み）:

| ファイル | 試みる不正 | 期待するエラー |
|---|---|---|
| `brightness_literal_out_of_range.rs` | `Brightness(101)` | E0423（非公開フィールド） |
| `brightness_field_write.rs` | 検証済みの輝度のフィールドに101を書く | E0616 |
| `auto_brightness_literal_out_of_range.rs` | `AutoBrightness(90)` | E0423 |
| `command_id_literal_zero.rs` | `CommandId(0)` | E0423 |
| `lux_literal_out_of_range.rs` | `Lux(100_001)` | E0423 |
| `mode_manual_without_brightness.rs` | パラメータのないMANUAL | E0308 |
| `mode_manual_with_raw_integer.rs` | `RequestedMode::Manual(101)`（未検証の整数） | E0308 |
| `mode_auto_with_unchecked_brightness.rs` | AUTOに輝度90（`Brightness`）を渡す | E0308（`AutoBrightness` が必要） |
| `mode_off_with_brightness.rs` | パラメータを持つOFF | E0618 |
| `mode_fault_without_reason.rs` | 故障理由のないFAULT | E0308 |
| `mode_fault_with_brightness.rs` | FAULTに輝度を渡す | E0308 |
| `command_set_with_zero_brightness.rs` | 輝度0のSET | E0308（`OnBrightness` が必要） |
| `state_struct_literal.rs` | 構造体リテラルで状態を組み立てる | E0451 |
| `state_field_write.rs` | 状態の要求モードを外から書き換える | E0616 |

`.stderr` はコンパイラの版に依存する．`rust-toolchain.toml` の版（1.97.1）で生成した．ツールチェーンを更新した場合は `TRYBUILD=overwrite cargo test -p kd-lighting-domain --test compile_fail` で再生成し，差分をレビューする．

対照（`pass/`）を置いたのは，compile-failのファイルが無関係の誤り（例: 名前の綴り）で失敗しても成功と判定されることを防ぐためである．`.stderr` との一致も同じ目的である．

### 実行方法

```sh
cargo test -p kd-lighting-domain --locked                                       # 全テスト（compile-failを含む）
cargo build -p kd-lighting-domain --target thumbv7em-none-eabihf --locked        # no_std（stdのないターゲット）でのビルド
cargo clippy -p kd-lighting-domain --all-targets --locked -- -D warnings
```

CIでは `scripts/ci/check.sh test`（`cargo test --workspace --locked`）がcompile-failテストを含めて実行する．MCUターゲット向けのビルドをCIで行う検査はE10-01の範囲である（ADR-0005 §5）．

## 5. ベースラインBとの型定義の差分

比較対象は `benchmarks/rust/src/values.rs`，`state.rs`，`decision.rs` の型定義（コミット `0ade787` 時点）である．Issueのリスクのとおり，大部分は同じであり，それを隠さず記録する．

### 5.1 同じもの

| 項目 | 両者の定義 |
|---|---|
| 輝度 | 非公開の `u8` を包むnewtype．0〜100．`TryFrom` で検証し，範囲外は単位型のエラー `OutOfRange`．`OFF` 定数，`percent()`，`is_off()` |
| 照度 | 非公開の `u32` を包むnewtype．0〜100000．`TryFrom<u32>` |
| 指令ID | 非公開の `NonZeroU16` を包むnewtype．`FIRST`・`LAST`，`get()`，`next()`（65535の次は1），`TryFrom<u32>` で0と65536以上を拒否 |
| 要求モード | 4バリアントの列挙型．Off（パラメータなし），Manual（`Brightness`），Fault（`FaultReason`）．目標出力を返す関数（OFF・FAULTは0） |
| 故障理由 | 2バリアントの列挙型（ActuatorFailed，ActuatorNoResponse） |
| 状態 | 5つの非公開フィールドの直積．確認済み出力は `Option<Brightness>`，保留中指令は `Option<…>`（最大1件），最終環境光は `Option<Lux>`．`initial()` と `Default`，各フィールドのgetter |
| イベント | 9バリアントの列挙型．値は検証前の `u32` |
| 指令 | NoChange／Set（指令IDと輝度）／Off（指令ID）の3バリアント |
| 使った言語機能 | `enum`・`struct`・newtype・`TryFrom`・`#[derive]`．`no_std`，`unsafe` なし，通常の依存なし |

### 5.2 異なるもの

| # | 項目 | ベースラインB | 本crate | 理由 |
|---|---|---|---|---|
| 1 | AUTOのパラメータ | `Auto(Brightness)`．20〜80の検査は `State::from_parts` の実行時検査（`StateError::AutoBrightnessOutOfRange`） | `Auto(AutoBrightness)`．20〜80を値型で表す | 範囲外のAUTOを構築できないことをコンパイル時に示す（CORE-02，受入条件2）．`StateError` が不要になる |
| 2 | SETの輝度 | `Brightness`．1〜100はdocコメントと判断関数の実装で守る | `OnBrightness`（1〜100） | ADR-0008 D-6の選択．0のSETを型で除く |
| 3 | 状態の構築 | `State::from_parts`（公開．状態注入に使う）と，`pub(crate)` の変更関数（`set_mode` 等，`issue`） | `initial()` のみ．変更関数なし | ADR-0008 S-8．変更関数は遷移関数とともにE08-02が足す．状態注入用の構築関数はA-3によりE15-01・E16-01で決める |
| 4 | 輝度の構築元 | `TryFrom<u32>` のみ | `TryFrom<u8>` と `TryFrom<u32>`．`From<Brightness> for u8` | 受入条件1（全u8の検査）を型の変換として直接書くため．`u32` はイベントの値の検証に使う |
| 5 | 指令IDの構築元 | `TryFrom<u32>` のみ | `TryFrom<u16>` と `TryFrom<u32>` | 1〜65535の全値を `u16` で検査するため |
| 6 | 名前 | `Mode`，`State`，`Event`，`Pending { id, target }`，`State::confirmed()`，`last_lux()`，`next_id()`，`Mode::target()` | `RequestedMode`，`LightingState`，`LightingEvent`，`PendingCommand { id, brightness }`，`confirmed_output()`，`last_lux()`，`next_command_id()`，`target_output()` | 用語集（E07-01，ADR-0005 §6）の英語名に合わせた．意味は同じ |
| 7 | イベントの値の書き方 | タプルバリアント（`ReqManual(u32)` 等） | 名前付きフィールド（`ReqManual { brightness }`，`Sample { lux }`，`AckOk { command_id }` 等） | 用語集UL-002・UL-012・UL-058〜060の提案．3種のACKで値の意味（指令ID）を名前で示す |
| 8 | 保留中指令のフィールド | 公開フィールド | 非公開フィールドと `new`・getter | 他の型と可視性の方針を揃えた．保留中指令の組合せに制約はないため，効果は小さい（判断） |
| 9 | エラー型 | `Display` のみ | `Display` と `core::error::Error` | `?` で他のエラーへ変換しやすくする．動作上の違いはない |
| 10 | 仕様名の文字列 | `Mode::name()`，`FaultReason::name()`，`EventType`，`Event::event_type()` | なし | アダプタ・期限監視が使う補助であり，本Issueの範囲（型の定義）外．必要なIssue（E08-02，E09-02，E15-01）で追加する |
| 11 | 判断の型 | `Decision`（4フィールドの直積），`DecisionKind`，`Reason`，`Command::id()` | なし | 判断の型はADR-0008 §3（判断種別ごとの直和型）に従いE08-02で実装する |
| 12 | compile-failの書き方 | docテストの `compile_fail` 3件（何らかのエラーで失敗すれば成功） | trybuildの14件と期待するエラー出力の照合，対照のコンパイル成功1件 | docテストの `compile_fail` はエラーの種類を確かめないため，無関係の誤りでも成功する．費用として，dev-dependency（`trybuild`）と推移的依存が `Cargo.lock` に増え，`.stderr` がコンパイラの版に依存する |

差分の評価（記述量・変更箇所・検出できる誤りの比較）はE07-05で行う．上の表は事実の記録であり，どちらが優れるかの判定ではない．

## 6. 依存

| 種類 | crate | 版 | ライセンス | 用途 |
|---|---|---|---|---|
| 通常の依存 | なし | － | － | － |
| dev-dependency | `trybuild` | 1.0.126（`=` で固定） | MIT OR Apache-2.0（`cargo info trybuild` の表示．2026-12-08確認） | compile-failテスト（https://github.com/dtolnay/trybuild ，確認日 2026-12-08．リポジトリの本文は読んでいない） |

`trybuild` はホスト用のテストcrateであり，ADR-0004 DR-09で `domain` のdev-dependencyとして許される．`cargo tree -p kd-lighting-domain -e normal,build` には現れない（証跡 §8）．

## 7. 工数

E06-05の形式（`katadrive.effort-record` 1.0.0）で記録した: `evidence/test/2026-12-08-e07-02-domain-types/raw/effort-record.json`（`data_status: "reference"`，`task: "initial_implementation"`，`actor_type: "ai"`）．AIエージェントの壁時計時間であり，人時ではない（measurement-protocol §6.1）．変更したファイルは同じディレクトリの `record.md` に列挙した．

## 8. 証跡

`evidence/test/2026-12-08-e07-02-domain-types/record.md`（実行したコマンド・終了コード・ログ・意図的な欠陥の検出結果）．

## 9. 既知の制限・未確認事項

- compile-failテストは「公開APIのうち試した14通り」で不正値を作れないことを示すものであり，全ての経路を網羅した証明ではない．別担当による探索（IssueのVerification Plan）は未実施である．
- `.stderr` は `aarch64-apple-darwin` 上のrustc 1.97.1で生成した．他のホスト（CIのLinux）で同じ出力になることは，GitHub上のCIが未実行（ランナー未割当）のため未確認である．
- （E07-02時点の記載）照度から自動輝度への換算，状態の遷移，判断の型は未実装だった．E08-02で実装した（§10）．
- `AutoBrightness`・`OnBrightness` の追加が遷移関数に与えた影響は§10.4に記録した．

## 10. 判断関数 `decide`（E08-02）

根拠: `docs/requirements/lighting.md` §5〜§6，遷移表 `docs/requirements/lighting-transitions.csv`（69行），ADR-0008 §3〜§5．

### 10.1 形

```rust
pub fn decide(state: &LightingState, event: LightingEvent) -> Decision;
```

- `Decision` は判断種別ごとのバリアント（`Accepted`・`SafeSide` は次状態・指令・理由，`Rejected`・`Ignored`・`Error` は理由だけ）を持つ直和型である（ADR-0008 D-1，D-2）．REJECTED・IGNORED・ERRORで状態を変えたり指令を出したりする値は構築できない．
- 比較・記録用の平坦な取り出し: `kind()`，`reason()`（17種の `Reason`．`name()` で仕様名），`command()`，`next_state(&current)`，`Command::id()`（期限監視へ渡す指令ID，`lighting.md` §7.4）（D-3）．
- 内部は2段である（ADR-0008 X-1）．`validate(LightingEvent) -> Result<ValidEvent, InputError>` が値の範囲を最初に検査し，`Err` だけがERRORになる（遷移表のpriority 1．FAULT中の範囲外の輝度もERROR）．`transition(&LightingState, ValidEvent) -> Transition` はERRORのバリアントを持たない型を返すため，遷移の段で入力エラーを作れない．
- 遷移はイベントごとの `match` の中で要求モードの4バリアントを明示的に扱う．各腕に遷移表の行ID（`T-001`〜`T-069`）を注記した．`CMD(t)`（§5.3の規則1〜3）は状態更新の後の状態で判定する．
- 時刻は判断関数の入力ではない．期限切れは期限監視が生成するイベント（INPUT_TIMEOUT・ACK_TIMEOUT）として受ける（ADR-0004 §4，ADR-0008 S-7）．

### 10.2 ワイルドカード腕の禁止（CORE-03，ADR-0008 D-5）

確認方法として次の2つを置いた．

| 方法 | 内容 | 負例での確認 |
|---|---|---|
| Lint | `Cargo.toml` の `[lints.clippy]` で `wildcard_enum_match_arm` と `match_wildcard_for_single_variants` を `deny`．CIの `cargo clippy --workspace --all-targets -- -D warnings`（`scripts/ci/check.sh clippy`）で検査される | `_ =>` を挿入した3通りでclippyが失敗し，元のファイルでは成功する（証跡 `out/wildcard-negative.md`） |
| 語句検査 | `tests/purity.rs` が `src/` の全ファイルに `_ =>` がないことを検査する．Lintが対象としない `Option` 等の `match`（ガード付きの腕の後の `_` など）も検出する | 語句の有無の検査であり，構文解析ではない |

E07-02の `src/value.rs` にあった `Option` への `_ =>` 1箇所を `Some(_) | None` に書き換えた（動作は同じ）．

### 10.3 純粋性・RT-01

- `#![no_std]`，通常・ビルド依存なし，`#![forbid(unsafe_code)]`（`static mut` は `unsafe` なしに読み書きできない）．状態は参照で受け取り，新しい値を返す．
- `tests/purity.rs` は `src/` に大域状態（`static`，`Atomic`，`Cell` 等）・時刻（`Instant`，`SystemTime`，`Duration`）・I/O（`print!` 等）・ヒープ（`Box`，`Vec` 等）の語句がないこと，判断のコードに `&mut` がないこと，`decide.rs` にループ（`loop`・`while`・`for`）と自己呼出しがないことを検査する．語句検査であり，禁止依存の検査（E09-03）を置き換えるものではない．
- 1回の呼出しが返す指令は高々1つで，再送しない（ADR-0008 D-4）．

### 10.4 E07-02の型の選択が遷移関数に与えた影響

- `OnBrightness`（1〜100）: `CMD(t)` でSETとOFFを分ける判定が `OnBrightness::try_from(target)` の `Ok`／`Err` そのものになった（0のときOFF）．0のSETを作る経路がない．追加の記述は `match` 1つである．
- `AutoBrightness`（20〜80）: 換算 `AutoBrightness::from_lux` の戻り値が直接 `RequestedMode::Auto` に入るため，範囲の再検査や `expect` が不要だった．
- 状態のフィールドが非公開であるため，`decide` のためにcrate内の `with_*` 関数を5つ追加した（`src/state.rs`）．
- `AutoBrightness::from_lux` を公開したため，rustcがcompile-failケース `auto_brightness_literal_out_of_range` で `from_lux` を候補に示すようになり，その `.stderr` を再生成した（エラーコードはE0423のまま）．

### 10.5 テスト

| 区分 | ファイル | 件数 | 内容 |
|---|---|---|---|
| ゴールデン | `tests/golden.rs` | 1（13シナリオ，180ステップ） | 判断種別・理由コード・指令・次状態の全項目を `expect` と比較する．期限監視のオラクル（`m*.jsonl`）は判断関数の対象外 |
| プロパティ | `tests/properties.rs` | 10＋1 | 同一入力で同一結果（CORE-04．同じ状態への2回の呼出し・コピーへの呼出し・同じイベント列の2回の再生），ERROR・REJECTED・IGNOREDで状態と指令が変わらない（LGT-004.4），保留中は新しい指令を出さない（LGT-005.2），一致した応答はIGNOREDにならない（LGT-005.6），確認済み出力は一致した応答でのみ変わる（LGT-005.1，LGT-005.4），FAULTの規則（LGT-003.1〜003.4），INPUT_TIMEOUT（LGT-004.1），SET・OFFと目標の対応．各2048ケース．加えて全照度0〜100000の換算（LGT-002.4） |
| ソース検査 | `tests/purity.rs` | 4 | §10.2，§10.3 |
| 判断の型 | `tests/decision.rs` | 3 | 理由コード17種の名前と種別が `lighting.md` §5.5の表と一致する，平坦な取り出し |

状態の注入: S12（指令IDの巡回）は `initial_state` に次の指令ID 65535を要求する（`requires_state_injection`）．本crateは状態を部分から構築する公開関数を持たない（ADR-0008 S-8，A-3）ため，`tests/golden.rs` は初期状態から `decide` だけでイベント列（REQ_MANUAL 1／ACK_OK／REQ_OFF／ACK_OK の繰り返し）を再生して同じ状態に到達させ，`initial_state` と一致することを確かめてからシナリオを実行する．

proptestの状態は，初期状態からの任意のイベント列（最大40個）の結果として生成する．このため到達可能な状態だけが対象であり，到達不能な状態での振る舞いは検査していない．

### 10.6 依存（E08-02で追加）

| 種類 | crate | 版 | ライセンス | 用途 |
|---|---|---|---|---|
| dev-dependency | `proptest` | 1.12.0（`=` で固定，`default-features = false`，`std`） | MIT OR Apache-2.0（レジストリのCargo.tomlの `license` 欄．2026-12-08確認）．ベースラインB `benchmarks/rust/Cargo.toml` と同じ版・feature | プロパティテスト |
| dev-dependency | `serde_json` | 1.0.157（`=` で固定．ワークスペースの `Cargo.lock` に既存） | MIT OR Apache-2.0（同上） | ゴールデン（JSON Lines）の読み込み |

どちらもホスト用のテストcrateであり，ADR-0004 DR-09で `domain` のdev-dependencyとして許される．`cargo tree -p kd-lighting-domain --target thumbv7em-none-eabihf -e normal,build` は自身の1行だけである（証跡）．proptestの推移的依存に `rand`・`getrandom`・`libc` が含まれるが，dev-dependency経由であり，DR-03の検査対象（`-e normal,build`）には現れない．

### 10.7 工数と証跡

- 工数: `evidence/test/2026-12-08-e08-02-decide/raw/effort-record.json`（E06-05の形式，`actor_type: "ai"`，`task: "initial_implementation"`）．AIエージェントの壁時計時間であり，人時ではない．変更ファイルは同じディレクトリの `record.md` に列挙した．
- 証跡: `evidence/test/2026-12-08-e08-02-decide/record.md`．

### 10.8 既知の制限・未確認事項

- ゴールデンの一致は，オラクル（E06-02）と同じ解釈で実装したことを示す．オラクル自体の誤りは検出しない．
- ワイルドカード腕の語句検査は構文解析ではない．Lintは `Option` へのガード付き `match` の `_` を検出しない（本PRの確認で `src/value.rs` の1箇所がLintを通過していた）．
- 禁止依存の検査（E09-03）は未実装である．§10.3の語句検査とno_stdビルドで代替している．
- 実行は1つのホスト（macOS，arm64）だけである．GitHub上のCIはランナーが割り当てられず未実行である．

