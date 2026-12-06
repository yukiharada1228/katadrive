# Rust組み込み・状態機械エコシステムの調査

状態: 調査（Issue E02-01）．確認日 2026-12-07．KataDriveのコード・ベンチマークは作っていない．記述量の比較は机上見積もりであり，実装による計測はE05-04で行う．

関連: 仕様書 `docs/katadrive_agent_spec_v0.2.md` §1（非目標），§2（調査対象），§3（構成案），§5（照明例題），§20.3（採用判断）．初期調査 `docs/research/competitive-landscape.md` §1．要求ID: RES-01，ABS-01，NG-02．

## 1. 結論の要約

- ハードウェア抽象（embedded-hal），MCU上の並行実行（RTIC，Embassy），状態機械の記述（statig，smlang，rust-fsm 等）は既存crateが提供している．KataDriveはこれらを再発明しない（NG-02）．
- 照明例題のドメインコア（排他的な状態，検証済みの輝度，純粋な遷移関数）は，crateを足さずに通常のRust（`enum`，newtype＋`TryFrom`，`match`）で書ける．状態機械crateの利点（階層状態，entry/exit，図の生成）は，照明例題の規模では必須ではないと推測する．
- 仕様書§3の `crates/` 配下7項目のうち，既存crateか通常Rustで代替できないと判断したのは `platform-autosar` のみ（本調査の対象crateの範囲で．AUTOSAR連携はE02-02の範囲）．`ffi` と `platform-host` は「一部代替可」で，仕組みは既存だが例題固有の境界・シナリオは書く必要がある．
- ベースラインD（E05-04）の候補として **statig 0.4.1** を第一候補，**smlang 0.8.0** を代替候補に選定する．

## 2. 調査方法と根拠の区分

- **確認（レジストリ）**: crates.io API（`https://crates.io/api/v1/crates/<name>`）を2026-12-07に取得し，最新安定版・その版のライセンス・公開日・features・カテゴリを読んだ．
- **確認（リポジトリ）**: GitHub REST API（`repos/<owner>/<repo>`）で archived 属性と最終push日時を，raw.githubusercontent.com で README・`Cargo.toml`・`lib.rs`・CHANGELOG の該当箇所を，static.crates.io で版ごとのREADME（statig 0.3.0／0.4.1，smlang 0.8.0）を2026-12-07に読んだ．raw.githubusercontent.com のREADMEは既定ブランチのもので，最新リリースのタグ時点と一致するかは，crates.io掲載版のREADMEを読んだ statig・smlang 以外は確かめていない（差がある場合は本文に書いた）．
- **推測**: 上記の事実から筆者が導いた判断．照明例題の記述量見積もりはすべて推測である．
- **未確認**: 本調査で一次資料を読んでいない事項．

注: GitHub のライセンス自動判定（`license.spdx_id`）は，デュアルライセンスのリポジトリで `Apache-2.0` のみを返していた．本書のライセンス欄は crates.io の版ごとのライセンス表記（Cargo.tomlの `license`）を正とした．ライセンスの法的評価（依存の承認可否）は本Issueの範囲外である．

## 3. 対象crateの版・ライセンス・保守状況

「最終リリース日」は crates.io 上の最新安定版の公開日．「最終push」はリポジトリの最終push（ブランチを問わない）．確認日はすべて 2026-12-07．

| crate | 版（最新安定） | ライセンス（crates.io） | 最終リリース日 | 確認日 | リポジトリ | archived | 最終push | 出典 |
|---|---|---|---|---|---|---|---|---|
| embedded-hal | 1.0.0 | MIT OR Apache-2.0 | 2024-01-09 | 2026-12-07 | rust-embedded/embedded-hal | false | 2026-05-26 | [crates.io](https://crates.io/crates/embedded-hal)，[GitHub](https://github.com/rust-embedded/embedded-hal) |
| embedded-hal-async | 1.0.0 | MIT OR Apache-2.0 | 2024-01-09 | 2026-12-07 | rust-embedded/embedded-hal | false | 2026-05-26 | [crates.io](https://crates.io/crates/embedded-hal-async) |
| embedded-hal-nb | 1.0.0 | MIT OR Apache-2.0 | 2024-01-09 | 2026-12-07 | rust-embedded/embedded-hal | false | 2026-05-26 | [crates.io](https://crates.io/crates/embedded-hal-nb) |
| rtic | 2.4.0 | MIT OR Apache-2.0 | 2026-10-21 | 2026-12-07 | rtic-rs/rtic | false | 2026-12-02 | [crates.io](https://crates.io/crates/rtic)，[rtic.rs](https://rtic.rs/)，[GitHub](https://github.com/rtic-rs/rtic) |
| rtic-monotonics | 3.1.0 | MIT OR Apache-2.0 | 2026-11-25 | 2026-12-07 | rtic-rs/rtic | false | 2026-12-02 | [crates.io](https://crates.io/crates/rtic-monotonics) |
| embassy-executor | 0.10.0 | MIT OR Apache-2.0 | 2026-03-20 | 2026-12-07 | embassy-rs/embassy | false | 2026-12-06 | [crates.io](https://crates.io/crates/embassy-executor)，[embassy.dev](https://embassy.dev/)，[GitHub](https://github.com/embassy-rs/embassy) |
| embassy-time | 0.5.1 | MIT OR Apache-2.0 | 2026-03-20 | 2026-12-07 | embassy-rs/embassy | false | 2026-12-06 | [crates.io](https://crates.io/crates/embassy-time) |
| embassy-sync | 0.8.0 | MIT OR Apache-2.0 | 2026-03-20 | 2026-12-07 | embassy-rs/embassy | false | 2026-12-06 | [crates.io](https://crates.io/crates/embassy-sync) |
| statig | 0.4.1 | MIT | 2025-07-05 | 2026-12-07 | mdeloof/statig | false | 2025-11-29 | [crates.io](https://crates.io/crates/statig)，[GitHub](https://github.com/mdeloof/statig) |
| smlang | 0.8.0 | MIT OR Apache-2.0 | 2024-08-09 | 2026-12-07 | korken89/smlang-rs | false | 2025-01-31 | [crates.io](https://crates.io/crates/smlang)，[GitHub](https://github.com/korken89/smlang-rs) |
| rust-fsm | 0.8.0 | MIT | 2025-07-21 | 2026-12-07 | eugene-babichenko/rust-fsm | false | 2025-07-21 | [crates.io](https://crates.io/crates/rust-fsm)，[GitHub](https://github.com/eugene-babichenko/rust-fsm) |
| finny | 0.3.0 | MIT OR Apache-2.0 | 2026-09-30 | 2026-12-07 | hashmismatch/finny.rs | false | 2026-09-30 | [crates.io](https://crates.io/crates/finny)，[GitHub](https://github.com/hashmismatch/finny.rs) |
| typestate | 0.8.0（0.9.0-rc2 が 2021-09-02 に公開） | MIT OR Apache-2.0 | 2021-07-16 | 2026-12-07 | rustype/typestate-rs | **true** | 2023-07-04 | [crates.io](https://crates.io/crates/typestate)，[GitHub](https://github.com/rustype/typestate-rs) |
| sm | 0.9.0 | MIT OR Apache-2.0 | 2019-11-09 | 2026-12-07 | rustic-games/sm | **true** | 2020-12-10 | [crates.io](https://crates.io/crates/sm)，[GitHub](https://github.com/rustic-games/sm) |
| heapless | 0.9.4 | MIT OR Apache-2.0 | 2026-11-18 | 2026-12-07 | rust-embedded/heapless | false | 2026-12-01 | [crates.io](https://crates.io/crates/heapless)，[GitHub](https://github.com/rust-embedded/heapless) |
| cbindgen | 0.29.4 | MPL-2.0 | 2026-06-09 | 2026-12-07 | mozilla/cbindgen | false | 2026-08-22 | [crates.io](https://crates.io/crates/cbindgen)，[GitHub](https://github.com/mozilla/cbindgen) |
| veecle-os | 0.1.0 | Apache-2.0 | 2025-09-16 | 2026-12-07 | veecle/veecle-os | false | 2026-08-10 | [crates.io](https://crates.io/crates/veecle-os)，[GitHub](https://github.com/veecle/veecle-os) |

保守状況の読み方（推測）: 最終リリースからの期間とarchived属性だけで保守の質は判断できない．embedded-hal は 1.0 で安定化した後リリースが少ないが，リポジトリは更新が続いている．typestate と sm は archived であり，新規採用の候補から外す．

## 4. 各crateの対象層・no_std・実行時の性質

| crate群 | 対象層 | no_std | 実行時の性質・特記 | 根拠 |
|---|---|---|---|---|
| embedded-hal 1.0 | HALのtrait（`delay`，`digital`，`i2c`，`pwm`，`spi`）．実装はチップ別HALが提供 | 対応（`lib.rs` が `#![no_std]`） | traitのみ．PWMは `SetDutyCycle`（`max_duty_cycle`，`set_duty_cycle` など）．照明の出力先として使える | 確認（リポジトリ `embedded-hal/src/lib.rs`，`pwm.rs`） |
| embedded-hal-async / -nb | 上記のasync版・`nb` 版 | 対応（crates.ioカテゴリ「No standard library」） | — | 確認（レジストリ） |
| RTIC 2.x | 割り込み駆動の並行実行フレームワーク．タスク，メッセージ受け渡し，タイマキュー，優先度ベースの資源共有 | 対応（カテゴリ） | READMEは，単一スタックで動的確保に依存しないこと，コンパイル時のデッドロック回避，Cortex-Mの全面対応とRISC-Vの大半の対応を主張している．バックエンドは features で `thumbv6`〜`thumbv8main`，RISC-V系を選ぶ．ホストPC上での実行は対象外と推測 | 確認（README，レジストリ）．主張はプロジェクト自身のもの |
| Embassy（executor/time/sync） | asyncの実行器，時刻，同期プリミティブ．チップ別HAL（stm32，nrf，rp 等）も同リポジトリ | 対応（カテゴリ．embassy-syncは「no-std, no-alloc」と記載） | executor は `platform-std` feature を持ち，ホスト上でも動かせる．embassy-time は `mock-driver` feature を持つ（仮想時刻に使える可能性．詳細は未確認） | 確認（レジストリのfeatures，README） |
| statig 0.4.1 | 階層型状態機械（HSM）．superstate，entry/exit action，状態ローカル記憶，共有記憶，context，introspection | 対応（`lib.rs` が無条件に `#![no_std]`．READMEは「ROM上に定義しヒープ確保なし」と記載） | `#[state_machine]` マクロは任意（`macro` feature，既定で有効）．マクロなしの記述例もある．`async` feature は0.4.1で追加依存なし（`async = []`） | 確認（README，crates.io の0.4.1 features・依存一覧） |
| smlang 0.8.0 | 遷移表DSL（`*Src + Event [guard] / action = Dst`）を手続きマクロで展開 | 対応（README見出し「no_std State Machine Language DSL」） | guard式（`&&`，`||`，`!`），状態・イベントへのデータ付与，entry/exit関数，async guard/action，ログ用フック，`graphviz` feature．入力状態のワイルドカード（`_ + ToState4 = State4`）とパターン（`State1 \| State3 + ToState2 = State2`）を書け，マクロが状態ごとの遷移に展開する．ワイルドカードの内部遷移（`_ + Event2 / event2_action`）も書ける．README上に階層状態（superstate，親状態のentry/exit）の記述は見当たらない | 確認（README，CHANGELOG．入力状態のパターンとワイルドカードは v0.5.0，ワイルドカードより前に明示した入力状態を優先する機能は v0.6.0，ワイルドカードの内部遷移は v0.8.0 で追加と記載．crates.io の0.8.0 READMEにも同じ記述がある） |
| rust-fsm 0.8.0 | 有限状態機械（Mealy型．遷移ごとに出力を定義できる）のDSLと実行器 | `default-features = false` で対応（`std` はErrorトレイトのみに影響とREADMEに記載） | `diagram` feature でMermaid図をdocに生成．利用者定義の状態・入力・出力型も使える．データを持つ状態（例: `Manual(Brightness)`）の扱いは未確認 | 確認（README） |
| finny 0.3.0 | 手続き的ビルダーAPIによるHSM（サブマシン，guard，action，タイマ） | READMEに「no_std support」，カテゴリに「No standard library」 | async機能は tokio 前提とREADMEに記載 | 確認（README，レジストリ） |
| typestate 0.8.0 | typestateパターンを生成する手続きマクロDSL | 未確認（`std` featureあり） | リポジトリはarchived．学術論文（SBLP'21）に基づく | 確認（README，GitHub API） |
| sm 0.9.0 | 静的な状態機械ライブラリ | カテゴリに「No standard library」 | リポジトリはarchived，最終リリース2019年 | 確認（レジストリ，GitHub API） |
| heapless 0.9.4 | 動的確保なしのコレクション（`Vec`，`String` 等） | 対応（カテゴリ） | ドメインコアで可変長データが必要な場合の候補 | 確認（レジストリ） |
| cbindgen 0.29.4 | RustからCヘッダを生成するビルドツール | ホスト専用（ターゲットには入らない） | ライセンスはMPL-2.0．生成物への影響の評価は未確認（ライセンス審査の対象） | 確認（レジストリ）．法的評価は未確認 |
| veecle-os 0.1.0 | アクターベースのランタイム．features に `osal-embassy`，`osal-freertos`，`osal-std`，`data-support-can`，`data-support-someip` | 未確認（`alloc` featureあり） | 実行基盤層でありKataDriveの判断ロジック層とは層が異なる | 確認（レジストリのfeatures） |

### 既存文書との差分

- `competitive-landscape.md` §1 は statig について「async機能はstd限定」と書いている．今回の確認では，0.4.1 の `async` feature は追加依存を持たず，`lib.rs` は無条件に `#![no_std]` である．0.4.1 では「std限定」は裏付けられなかった．差分の由来は版の違いと推測する: crates.io に掲載された statig 0.3.0 のREADMEは機能一覧に「Support for async actions and handlers (only on std).」，Async節に「only available on std for now」と書いているが，0.4.1 のREADMEではこの記述が消え，「requires the async feature to be enabled」のみになっている（いずれも [0.3.0 README](https://static.crates.io/readmes/statig/statig-0.3.0.html)，[0.4.1 README](https://static.crates.io/readmes/statig/statig-0.4.1.html) を2026-12-07に確認）．既存文書がどの版を見たかは記録がなく未確認．なお async の状態機械を no_std ターゲットで実際にビルドしたわけではない（未確認）．
- 同 §1 で「未確認」だった embedded-hal，RTIC，Embassy のライセンスは，いずれも MIT OR Apache-2.0 と確認した（crates.io）．smlang も MIT OR Apache-2.0 と確認した．

## 5. 照明例題の机上比較

対象は仕様書§5の照明例題のうち，状態機械に関わる LGT-001（排他的な指令状態），LGT-003（Fault中の要求拒否と条件付きリセット），LGT-004（期限切れ時の消灯指令）とする．以下の記述量はすべて**推測**（コードを書いて数えていない）．E05-03（通常Rust）とE05-04（既存OSS）で実測する．

### 5.1 通常のRust（ベースラインB相当）

```rust
// 机上スケッチ．コンパイルしていない．
pub enum Mode { Off, Manual(Brightness), Auto(Brightness), Fault(FaultReason) }

pub fn decide(state: State, event: Event) -> Decision {
    match (state.mode, event) {
        (Mode::Fault(_), Event::Request(_)) => Decision::reject(state),        // LGT-003
        (Mode::Fault(_), Event::Reset) if state.recovery_ok() => Decision::to_off(state),
        (_, Event::Timeout) => Decision::off_command(state),                    // LGT-004
        (_, Event::Request(Request::Manual(b))) => Decision::set(state, Mode::Manual(b)),
        // …
    }
}
```

- 状態・イベント・指令はすべて `enum`．輝度の範囲検証は `TryFrom<u8>`．遷移は1つの純粋関数で，入力 `(State, Event)` から出力 `Decision` を返す．
- 仕様書§5の `decide(state, event) -> Decision` の形がそのまま書ける．差分テスト（LGT-006）・ゴールデン比較は関数呼び出しで済む．
- 遷移表の網羅性は `match` の網羅検査が支える．階層状態（「Fault以外ならTimeoutで消灯」）はワイルドカード腕で表すため，腕の順序に意味が生じる．

### 5.2 statig

- 各状態をメソッド（`#[state] fn fault(reason: &FaultReason, event: &Event) -> Outcome<State>`）で書き，`Mode` 相当は状態ローカル記憶として状態に持たせる．「Fault以外でTimeoutなら消灯」は superstate（例: `normal`）に置ける．
- 指令（`Command`）は `Outcome` に含まれないため，共有記憶か context に書き出す必要がある（推測．READMEの shared storage / context の説明に基づく）．したがって `decide(state, event) -> Decision` という純粋関数の形にはならず，状態機械オブジェクトへの `handle(&event)` と出力の取り出しになる．
- ゴールデン比較・差分テストでは，ラッパー関数で「状態機械を進めて出力を読む」形に包む必要がある（推測）．状態機械オブジェクトを複製・比較できるか（`Clone`/`PartialEq`）は未確認．
- 記述量の見込み（推測）: 状態ごとの関数とsuperstateの分だけ通常Rustより行数は増えるが，階層の意図（Timeoutの共通処理）は明示的になる．

### 5.3 smlang

```text
// 机上スケッチ．DSLの文法はREADMEに基づくが，コンパイルしていない．
statemachine! {
    transitions: {
        *Off + Request(Req) [is_manual] / start_manual = Manual(Brightness),
        Off | Manual(Brightness) | Auto(Brightness) + Timeout / emit_off = Off,  // 共通遷移（データ付き状態のパターンは未確認）
        Fault(FaultReason) + Reset [recovery_ok] / clear = Off,
        // Fault + Request は遷移を定義しない（拒否）
    }
}
```

- 遷移表がそのままDSLになり，仕様の表との対応は読みやすい（推測）．guard と action は生成された `StateMachineContext` トレイトのメソッドとして別に実装する．
- 階層状態（superstate，親状態のentry/exit）の記述はREADMEに見当たらない．一方，共通遷移は入力状態のワイルドカードとパターンで1行に書ける（READMEで確認）．例えば「Fault以外でTimeoutなら消灯」は `Off | Manual | Auto + Timeout / emit_off = Off`，または Fault の行を先に明示したうえでの `_ + Timeout / emit_off = Off`（明示した入力状態をワイルドカードより優先する機能は v0.6.0 で追加とCHANGELOGに記載）で表せる見込み（推測）．データを持つ状態（`Manual(Brightness)`）をパターンに並べたときの action の引数の扱いは未確認．
- したがって smlang と statig の差は「共通遷移を書けるか」ではなく，「共通処理を親状態として構造化し，entry/exit を持たせられるか」にある（推測）．ワイルドカードはマクロが状態ごとの遷移に展開する記法であり，階層状態の代わりにはならない．
- 未定義の遷移はエラーとして返る（README の記述から推測．エラー型の詳細は未確認）．これを「拒否」の表現に使えるかはE05-04で確かめる．

### 5.4 rust-fsm

- Mealy型で遷移ごとに出力を書けるため，`Command` を遷移の出力として表せる（README の `[SetupTimer]` の例）．
- 状態がデータ（輝度，故障理由）を持てるかは未確認．持てない場合，輝度は状態機械の外に置くことになり，LGT-001の「状態と輝度の組を型で排他にする」性質が弱まる（推測）．

### 5.5 typestate系

- 状態を型パラメータで表し，不正な遷移をコンパイルエラーにする．照明例題では状態がイベント（実行時の入力列）によって決まるため，実行時の分岐で状態を選ぶ必要があり，typestateの利点は限られる（推測）．
- 代表crate（typestate，sm）はarchivedである．typestateパターン自体は通常Rustのジェネリクスと `PhantomData` で書ける（言語機能として確認．照明例題への適用は推測）．

### 5.6 比較のまとめ（推測）

| 手法 | 状態のデータ保持 | 指令の出力 | 階層状態 | 共通遷移の書き方 | `decide(state, event)` 形 | 追加依存 | 記述量の見込み |
|---|---|---|---|---|---|---|---|
| 通常Rust | `enum` のバリアント | 戻り値 | なし（言語機能としては持たない） | `match` のワイルドカード・orパターン | そのまま | なし | 基準 |
| statig | 状態ローカル記憶 | 共有記憶/contextへ書き出し | あり（superstate，entry/exit） | superstate に置く | ラッパーが必要 | statig（＋任意でマクロ） | 基準よりやや多い |
| smlang | 状態データ | action（context経由） | なし（READMEに記述なし） | 入力状態のワイルドカード（`_`）・パターン（`A \| B`） | ラッパーが必要 | smlang（手続きマクロ） | 遷移表は短いが guard/action 実装が別に要る |
| rust-fsm | 未確認 | 遷移の出力（Mealy） | なし（READMEに記述なし） | READMEにワイルドカードの記述なし（未確認） | ラッパーが必要 | rust-fsm（DSL） | 未確認 |
| typestate系 | 型パラメータ | 戻り値 | — | — | 実行時入力には不向き | 不要（パターンとして） | 照明例題には不向き |

## 6. KataDriveコアの候補機能と既存での代替可否

仕様書§3の構成案のうち `crates/` 配下の各項目について判定する．判定は「代替可（既存crateまたは通常Rustで足りる）」「一部代替可（仕組みは既存だが例題固有の部分を書く必要がある）」「代替不可（本調査の対象crateでは足りない）」の3値．判定は推測を含み，E02-05（build/reuse/integrate判断）とE07-05（独自APIの削減判断）で見直す．

| §3の項目 | 仕様書上の役割 | 判定 | 根拠 |
|---|---|---|---|
| `crates/domain-core` | no_std，型・純粋関数の最小補助 | **代替可**（通常Rust．必要時のみ heapless） | 状態の排他（`enum`），範囲検証（newtype＋`TryFrom`），純粋な遷移（`fn decide`）は言語機能で書ける（§5.1）．可変長データが要る場合は heapless（no_std，§3）．KataDrive独自の「補助」crateを置く根拠は現時点で見当たらない．照明例題のドメインコード自体は例題側のアプリケーションコードとして書く |
| `crates/workflow` | 必要性が実証された場合のみ型付き合成 | **代替可**（通常Rustの関数合成．状態機械が必要なら statig/smlang） | 判断の合成は関数呼び出しと `Result`/`Option` の組み合わせで書ける．階層状態・entry/exit が必要になれば statig（§4）が提供する．仕様書自身が「必要性が実証された場合のみ」としており，ABS-01により比較実験（E05，E07-05）の前に導入しない |
| `crates/ports` | 必要最小限の契約，汎用HALを再発明しない | **代替可**（HAL層は embedded-hal．アプリ固有の出力Portは通常Rustの trait） | 照明の出力は embedded-hal 1.0 の `pwm::SetDutyCycle` や `digital` で表せる（§4）．アプリケーションが所有する出力契約（例: 指令を受けて確認状態を返す）は例題固有の数行の trait であり，汎用crateにする理由はない（推測） |
| `crates/ffi` | C ABI境界，unsafeを局所化 | **一部代替可** | C ABI は言語機能（`extern "C"`，`#[repr(C)]`），ヘッダ生成は cbindgen（MPL-2.0，ホスト専用ツール）で既存．ただし照明例題の入出力をC側へ渡す具体的な境界型と，境界での検証（範囲外輝度の拒否など）は例題ごとに書く必要がある．汎用のFFIフレームワークを作る必要はない（推測） |
| `crates/platform-host` | シナリオ実行・ログ・仮想時刻 | **一部代替可** | 仮想時刻は embassy-time の `mock-driver` feature が候補（詳細は未確認）．ただし§5.1の純粋関数設計なら時刻は入力イベント（`Timeout`，`Sample`）として与えられるため，仮想時刻crateは不要な可能性がある（推測）．ゴールデン入力列の実行器は言語非依存のハーネスとしてE05-01で作る計画であり，既存crateでは代替できない部分が残る |
| `crates/platform-mcu` | 具体ターゲット1種 | **代替可**（Embassy または RTIC＋チップ別HAL） | 実行器・時刻・割り込み・HALは Embassy（stm32/nrf/rp 等のHALを含む）と RTIC（Cortex-M，RISC-V）が提供する（§4）．KataDriveが書くのは例題を既存実行基盤へ接続するアプリケーションコードのみ（NG-02）．ターゲット選定はE04-03 |
| `crates/platform-autosar` | ライセンス確認後，特定RTE向け統合 | **代替不可**（本調査の対象crateの範囲では） | 調査した crate にAUTOSAR Classic RTEへの接続を提供するものはない．RTE連携の既存方式（C shim，商用統合）はE02-02の範囲．veecle-os は実行基盤層で，AUTOSAR RTE連携を提供するかは未確認 |

参考（判定対象外）: `tools/` 配下（グラフ，影響分析，生成，CLI，追跡，検証，バインディング生成）は状態機械・組み込みcrateの範囲外であり，E02-03（追跡・影響分析ツール）とE02-04で調査する．なお smlang の `graphviz`，rust-fsm の `diagram`，typestate の `export-plantuml` 等，状態図を生成する機能は既存crateにもある．`tools/generate` の状態図生成と重なる部分があることをE02-03/E02-05へ申し送る．

### 「通常Rustで十分」と判断できる機能（推測を含む）

1. 排他的な状態の表現: `enum`（LGT-001）．不正な組み合わせを型で表せないようにするのに追加crateは不要
2. 値の範囲検証: newtype（非公開フィールド）＋ `TryFrom`（LGT-002）
3. 純粋な遷移関数: `fn decide(State, Event) -> Decision` と `match` の網羅検査（LGT-003，LGT-004）
4. 外部への出力契約: 通常の trait．HAL相当は embedded-hal を使う
5. エラーと判断の区別: `Result` と ドメイン型（`Command::Off` 等）の使い分け
6. 静的な状態の型付け（必要な場合）: ジェネリクス＋ `PhantomData`．typestate系crateは不要
7. C ABI: `extern "C"` と `#[repr(C)]`．ヘッダ生成のみ既存ツール（cbindgen）

既存crateの採用を検討する価値があるもの（比較実験で判断）: 階層状態・entry/exit（statig），遷移表の宣言的記述と図の生成（smlang，rust-fsm），MCU上の実行基盤（Embassy，RTIC）．

## 7. ベースラインD（E05-04）の候補選定

| 順位 | crate | 選定理由 | 懸念 |
|---|---|---|---|
| 第一候補 | statig 0.4.1 | no_std・ヒープ確保なし（READMEとlib.rsで確認），MIT，archivedでない，ダウンロード数が状態機械crateの中で多い（crates.io 累計約478万．参考値），階層状態とentry/exitを持ち，通常Rustとの差が最も出やすい | 最終リリースは2025-07-05で，それ以降のリリースはない．指令の出力が戻り値でなく共有記憶/context経由になる（§5.2）．`decide` 形へのラッパーの書き方がベースラインの公平性に影響する |
| 代替候補 | smlang 0.8.0 | no_std，MIT OR Apache-2.0，遷移表DSLで仕様の表と対応しやすい．statigと異なる設計（表駆動）を比較できる | 最終リリースは2024-08-09，最終pushは2025-01-31で，更新が止まっている可能性がある．階層状態（superstate，entry/exit）がない．共通遷移は入力状態のワイルドカード・パターンで書けるため，statig との比較点は「共通遷移を書けるか」ではなく「階層として構造化できるか」になる（§5.3） |

候補から外したもの: typestate，sm（archived），finny（async が tokio 前提とREADMEに記載．ダウンロード数が少ない），rust-fsm（状態データの扱いが未確認．E05-04の開始時に再確認すれば代替候補になり得る）．

E05-04への申し送り:

- 着手時に版・ライセンス・最終リリース日を再確認する（保守状況は変化する）
- `#![no_std]` ターゲット（例: `thumbv7em-none-eabihf`）でのビルドを実際に確かめる（本調査では未実施）
- 「慣用的な使い方」の基準として，READMEとリポジトリの examples に沿う．ラッパーの行数は記述量に含めて別計上する

## 8. 未確認事項・既知の制限

- 記述量の比較（§5）は机上見積もりであり，コードを書いていない．実測はE05-03・E05-04
- READMEは既定ブランチのものを読んだ．最新リリースのタグ時点の内容と一致するかは，statig の features・依存一覧（crates.io の0.4.1データで確認）と statig 0.3.0／0.4.1・smlang 0.8.0 のREADME（crates.io掲載版で確認）を除き確かめていない
- smlang の入力状態パターンにデータを持つ状態を並べたときの action の引数の扱いは未確認
- RTIC・Embassy の主張（デッドロック回避，低消費電力など）はプロジェクト自身の記述であり，第三者の検証を確認していない．本プロジェクトはWCETや安全性について何も主張しない
- embassy-time の `mock-driver` が仮想時刻として使えるかは未確認
- rust-fsm の状態データ，statig の状態機械オブジェクトの `Clone`/`PartialEq`，smlang の未定義遷移のエラー型は未確認
- cbindgen（MPL-2.0）の生成物へのライセンス上の影響は未評価
- ライセンスの承認可否（採用ゲート）は本Issueで判断していない
- 本書の記述は crates.io API と GitHub・crates.io 上の一次資料（README，CHANGELOG，Cargo.toml，ソース）に基づく．smlang のワイルドカードについては，PRレビューでWebSearchの結果も同じだったと報告されたが，本書の根拠は一次資料のみとした

## 出典（2026-12-07確認）

- crates.io API: `https://crates.io/api/v1/crates/{embedded-hal,embedded-hal-async,embedded-hal-nb,rtic,rtic-monotonics,embassy-executor,embassy-time,embassy-sync,statig,smlang,typestate,rust-fsm,sm,finny,heapless,cbindgen,veecle-os}`
- statig 0.4.1 の features・依存: https://crates.io/api/v1/crates/statig/0.4.1 ，https://crates.io/api/v1/crates/statig/0.4.1/dependencies
- statig README・Cargo.toml・lib.rs: https://github.com/mdeloof/statig
- statig 0.3.0／0.4.1 のREADME（crates.io掲載版）: https://static.crates.io/readmes/statig/statig-0.3.0.html ，https://static.crates.io/readmes/statig/statig-0.4.1.html
- smlang README・CHANGELOG: https://github.com/korken89/smlang-rs ，https://github.com/korken89/smlang-rs/blob/master/CHANGELOG.md ，0.8.0 のREADME（crates.io掲載版）: https://static.crates.io/readmes/smlang/smlang-0.8.0.html
- heapless，cbindgen のリポジトリ状態: GitHub REST API `repos/rust-embedded/heapless`，`repos/mozilla/cbindgen`
- rust-fsm README: https://github.com/eugene-babichenko/rust-fsm
- finny README: https://github.com/hashmismatch/finny.rs
- typestate README: https://github.com/rustype/typestate-rs
- embedded-hal `lib.rs`，`pwm.rs`: https://github.com/rust-embedded/embedded-hal
- RTIC README: https://github.com/rtic-rs/rtic ，https://rtic.rs/
- Embassy README: https://github.com/embassy-rs/embassy ，https://embassy.dev/
- veecle-os: https://github.com/veecle/veecle-os
