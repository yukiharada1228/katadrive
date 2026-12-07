# 照明例題の数値仕様（オーバーフロー・単位・丸め・境界値）

状態: 初版（2026-12-08）．Issue: E07-03（#73）．要求ID: `CORE-05`（MUST: オーバーフロー・単位・丸め・境界値の仕様を明示．失敗を暗黙に無視しない），`LGT-002`（MUST: 0〜100以外の輝度を受け付けない）．

根拠: 仕様書 `docs/katadrive_agent_spec_v0.2.md` §4（CORE-05），§5（LGT-002），照明例題の要求仕様 [`lighting.md`](../requirements/lighting.md) §5.2（数値の境界・単位・丸め），§5.4（期限），用語集 [`lighting-ubiquitous-language.md`](lighting-ubiquitous-language.md)，コンテキストマップ [`lighting-context-map.md`](lighting-context-map.md)，[ADR-0004](../adr/0004-architecture-and-dependency-rules.md)（層と時刻の扱い），[ADR-0006](../adr/0006-toolchain-and-target.md)（プロファイル），[ADR-0008](../adr/0008-state-model.md)（イベントの値）．

本書は，照明例題のコアで使う全ての算術演算と整数の変換を列挙し，それぞれのオーバーフロー方針・単位・丸め・範囲外の扱い・境界値テストを定める．本書は研究用の比較実験のための仕様であり，車両機能や安全性について何も主張しない．

## 1. 対象

「コア」は次の2つのcrateのライブラリ（`src/`）を指す．

| crate | 層（ADR-0004） | 本書の対象 |
|---|---|---|
| `kd-lighting-domain`（`examples/cabin-lighting/domain`．仕様書§3の `crates/domain-core` に当たる．ADR-0005） | `domain` | 値型の構築（輝度・照度・指令ID），指令IDの巡回，照度から自動輝度への換算 |
| `kd-lighting-app`（`examples/cabin-lighting/app`） | `application` | 時刻（ms）と経過時間・期限の演算（期限監視BC-DLが使う） |

時刻の型と演算を `application` 層に置いた理由: 照明制御（`domain`）は時刻を受け取らない（`lighting.md` §3，INV-16）．ADR-0004は「期限監視をドメインに置く」案を却下し，期限監視のロジックを `application`（時刻は引数）に置くと定めている．DR-05はドメインの `src/` で `Instant` などの語句を禁じている．このため，IssueのDeliverablesは `crates/domain-core` だけを挙げているが，時刻の演算は `kd-lighting-app` に置いた（判断．後でモジュールごと移せる）．期限監視そのもの（`DeadlineMonitor`）の実装は本Issueの対象外である．

対象外: ツール（`tools/`），ベースライン（`benchmarks/`），テストコード（`tests/`）．テストコードは期待値の計算に通常の演算子を使ってよい（§5.3）．

## 2. 全般の規則

1. **暗黙のwrap（剰余による折り返し）を使わない．** `+`・`-`・`*` などの演算子を整数に直接使わず，`checked_*` などのメソッドで失敗を値として受ける．`wrapping_*`・`overflowing_*`・`unchecked_*`・`Wrapping<T>` は使わない（§8の検査で拒否する）．指令IDの「65535の次は1」は仕様上の巡回であり，`checked_add` の失敗を明示的な分岐で1に写す（NUM-03）．
2. **`as` 変換を使わない．** 縮小する変換は `TryFrom`（失敗を `Err` で返す），拡大する変換は `From`（失われる値がない）だけを使う．
3. **範囲外の値を丸め・飽和で範囲内に変えない**（`lighting.md` §5.2，LGT-002.2）．範囲外は `Err(OutOfRange)` として返し，判断関数がERRORの判断を下す（E08-02）．
4. **浮動小数点を使わない．** 全ての値は整数である（`lighting.md` §2，§5.2）．
5. **丸めは自動輝度の換算の切り捨てだけである**（§4，NUM-06）．他の演算は値を変えない．
6. **失敗を無視しない．** `checked_*` の結果は `match`・`?`・`ok_or` などで扱い，`unwrap`・`expect`・`unwrap_or` で失敗を既定値に置き換えない．到達しないことを示した分岐（§4の注）は本書に記録する．

### 2.1 オーバーフロー方針の分類

演算表（§4）の「方針」列は次のいずれかである．

| 方針 | 意味 | 失敗の扱い | 使える場面 |
|---|---|---|---|
| `checked` | `checked_*`・`TryFrom` で計算し，結果が表現できないときは `None`／`Err` を返す | 呼出し側が値として扱う（エラーを返す，または仕様が定める別の値へ明示的に分岐する） | 既定．本書の演算は全てこれか `comparison` |
| `saturating` | `saturating_*` で上限・下限に張り付ける | 失敗を返さない | 仕様が飽和を定める量だけ．照明例題には該当がない．輝度・照度・指令IDの飽和は禁止（`lighting.md` §5.2） |
| `range-proof` | 演算子をそのまま使い，入力の値域からオーバーフローしないことを示す．`#[expect(clippy::arithmetic_side_effects, reason = "...")]` と `NUM-xx` のタグを付け，本書に証明と網羅テストを書く | 起きないことを示す | `checked` で書くと到達しない失敗分岐が増えて読みにくくなる場合．2026-12-08時点で使用箇所はない |
| `comparison` | 比較だけで算術を含まない | 失敗しない | 期限の到達判定など |

## 3. 単位と整数の幅

| 量 | 単位 | 値域（`lighting.md` §5.2） | Rustの型（内部の幅） | 単位の区別 |
|---|---|---|---|---|
| 輝度（要求・手動・目標・確認済み） | ％ | 0〜100 | `Brightness(u8)` | 専用の型．照度・指令IDとは別の型 |
| 自動輝度 | ％ | 20〜80 | `AutoBrightness(u8)` | 専用の型．`Brightness` へは `From` で変換 |
| SETの輝度 | ％ | 1〜100 | `OnBrightness(NonZeroU8)` | 専用の型 |
| 照度 | lx | 0〜100000 | `Lux(u32)` | 専用の型．輝度と取り違えられない（compile-fail `mode_manual_with_raw_integer` 等，E07-02） |
| 指令ID | なし | 1〜65535 | `CommandId(NonZeroU16)` | 専用の型 |
| イベントが運ぶ値（範囲検査前） | 各量の単位 | 0〜`u32::MAX` | `u32` | イベントの列挙子のフィールド名で区別（`brightness`・`lux`・`command_id`） |
| 時刻 | ms | 0以上（単調増加） | `TimestampMs(u64)` | 時刻と経過時間を別の型にした．`+`・`-` を実装しない（compile-fail 4件） |
| 経過時間・期限 | ms | 0以上 | `DurationMs(u64)` | 同上．入力期限500 ms・応答期限200 msは定数 `DurationMs::INPUT_DEADLINE`・`ACK_DEADLINE` |

幅を決めた理由（判断）:

- **イベントの値は `u32`．** 範囲外の値に対するERRORを照明制御が判断するため，イベントは範囲外の値を少なくとも1つ表現できなければならない（ADR-0008 E-1）．照度100001と指令ID 65536は16ビットに収まらないため，32ビットが最小の標準幅である．ベースラインA（`benchmarks/c/include/kd_lighting.h`）のイベントも `uint32_t` であり，同じ値を両方の実装へ渡せる．C ABIでの符号化の幅はE16-01で決める．
- **時刻は `u64`（ms）．** 32ビットのmsは 2^32 ms ≒ 49.7日で上限に達する（計算による事実）．64ビットでは 2^64 ms ≒ 5.8億年であり，実験の範囲では上限に達しない．ベースラインAの期限監視も `uint64_t` を使う．上限に達した場合も `checked_*` が `TimeError::Overflow` を返し，小さい時刻へ折り返さない（NUM-09）．
- **値型の内部の幅** は値域を表せる最小の符号なし整数とした（E07-02の選択を維持）．

単位の型を増やす範囲: 本書で型を分けたのは，取り違えると仕様と異なる判断になる量（輝度と照度，時刻と経過時間）だけである．汎用の単位系ライブラリは作らない（IssueのNon-goals）．照度の換算の中間値（`u16`）や指令IDの整数表現のように関数の内部で閉じる値には型を作らない．

## 4. 演算表

`場所` は演算を含むファイル，`方針` は§2.1の分類，`境界値テスト` は各演算の入力の下限・上限とその外側を確かめるテスト関数である．コードでは各演算の行またはその直前のコメントに `NUM-xx` を書き，`scripts/domain/check_numeric_spec.py` が本表と突き合わせる（§8）．

<!-- numeric-ops:begin -->
| ID | 演算 | 場所 | 型・単位 | 方針 | 失敗・範囲外の扱い | 丸め | 境界値テスト |
|---|---|---|---|---|---|---|---|
| NUM-01 | 輝度の構築 `Brightness::try_from(u32)`: `u32`→`u8` の縮小と 0〜100 の範囲検査 | `examples/cabin-lighting/domain/src/value.rs` | `u32`→`Brightness`（％） | checked | 256以上は `u8` に収まらず `Err(OutOfRange)`．101〜255も `Err(OutOfRange)`．256を法とする切り詰め（356→100）をしない | なし | `num_01_brightness_from_u32_boundaries`（0，100，101，255，256，356，`u32::MAX`） |
| NUM-02 | 指令IDの構築 `CommandId::try_from(u32)`: `u32`→`u16` の縮小と 0 の拒否 | `examples/cabin-lighting/domain/src/value.rs` | `u32`→`CommandId` | checked | 65536以上は `Err(OutOfRange)`（65537を1とみなさない）．0は `Err(OutOfRange)` | なし | `num_02_command_id_from_u32_boundaries`（0，1，65535，65536，65537，`u32::MAX`） |
| NUM-03 | 次の指令ID `CommandId::next`: ＋1 | `examples/cabin-lighting/domain/src/value.rs` | `CommandId`→`CommandId` | checked | 65535＋1は `checked_add` が `None` を返し，仕様の巡回として明示的に1を返す．0を返さない（`NonZeroU16`） | なし | `num_03_command_id_next_boundaries`（1→2，65534→65535，65535→1，全65535値） |
| NUM-04 | 自動輝度の換算1: min(照度, 1000) と `u32`→`u16` の縮小 | `examples/cabin-lighting/domain/src/value.rs` | `Lux`（lx）→`u16`（lx，0〜1000） | checked | `u16` に収まらない照度は65536以上であり1000を超えるため，失敗の分岐がそのまま上限1000になる（既定値への置き換えではない） | なし | `num_04_07_auto_brightness_boundaries`（0，999，1000，1001，65535，65536，100000），`num_04_07_auto_brightness_all_lux` |
| NUM-05 | 自動輝度の換算2: 60 × 照度 | `examples/cabin-lighting/domain/src/value.rs` | `u16` | checked | 照度は0〜1000なので積は0〜60000で `u16`（〜65535）に収まり，`None` にならない（`lighting.md` §5.2の「途中結果の最大値は60000」と同じ）．`None` の場合の扱いは表の注 | なし | `num_04_07_auto_brightness_boundaries`（積の上限60000は照度1000），`num_04_07_auto_brightness_all_lux` |
| NUM-06 | 自動輝度の換算3: ÷ 1000 | `examples/cabin-lighting/domain/src/value.rs` | `u16` | checked | 除数は0でない定数なので `None` にならない | **切り捨て**（整数除算．UL-006） | `num_06_division_truncates`（照度9，25，991，992），`num_04_07_auto_brightness_all_lux` |
| NUM-07 | 自動輝度の換算4: `u16`→`u8` の縮小と 20 ＋ 商 | `examples/cabin-lighting/domain/src/value.rs` | `u8`（％）→`AutoBrightness` | checked | 商は0〜60なので縮小は失敗せず，和は20〜80で `AutoBrightness::try_from` の範囲検査を通る | なし | `num_04_07_auto_brightness_boundaries`（20と80），`num_04_07_auto_brightness_all_lux` |
| NUM-08 | 経過時間 `TimestampMs::elapsed_since`: 時刻 − 起点 | `examples/cabin-lighting/app/src/time.rs` | `TimestampMs`（ms）→`DurationMs`（ms） | checked | 時刻が起点より前（巻き戻り）は `Err(TimeError::Reversed)`．`lighting.md` §5.2により期限監視の入力エラーとし，期限切れを生成しない | なし | `num_08_elapsed_boundaries`（0，起点の1 ms前，0〜`u64::MAX`），`num_08_10_expired_due_boundaries` |
| NUM-09 | 時刻 ＋ 経過時間 `TimestampMs::checked_add`（期限の到来時刻） | `examples/cabin-lighting/app/src/time.rs` | `TimestampMs`＋`DurationMs`→`TimestampMs`（ms） | checked | `u64::MAX` を超える場合は `Err(TimeError::Overflow)`．小さい時刻へ折り返さない．`expired_due` では期限到達（起点＋期限 ≦ 現在時刻）を確かめた後に計算するため失敗しないが，失敗は呼出し側へ返す | なし | `num_09_checked_add_boundaries`（0＋0，ちょうど `u64::MAX`，1 ms超過），`num_08_10_expired_due_boundaries` |
| NUM-10 | 期限の到達判定 `DurationMs::has_reached`: 経過時間 ≧ 期限 | `examples/cabin-lighting/app/src/time.rs` | `DurationMs`（ms） | comparison | 失敗しない．499 msは未到達，500 msは到達（LGT-004.2） | なし | `num_10_has_reached_boundaries`（499/500，199/200，0，`u64::MAX`），`num_08_10_expired_due_boundaries` |
<!-- numeric-ops:end -->

注（NUM-05〜NUM-07の到達しない分岐）: `AutoBrightness::from_lux` は各段の `checked_*` を `Option` でつなぎ，全体が `None` の場合に `AutoBrightness::MAX_PERCENT`（80）を返す分岐を持つ．照度を1000で打ち切った後の入力（0〜1000の1001通り）では `None` にならないことを，値域の議論（表の各行）と全照度0〜100000の網羅テスト `num_04_07_auto_brightness_all_lux`（換算式を `u64` で計算した期待値と全件一致）で確かめた．この分岐は型の不変条件（20〜80）を保つ値を返すが，到達しないため，ミューテーションテスト（E24-04）でこの分岐の変更は検出されない（生き残る）見込みである（推測）．`range-proof`（演算子と `#[expect]`）で書けば分岐はなくなるが，`u16`→`u8` の縮小には `as` か `TryFrom` が要り，`as` を禁じたため `TryFrom` の失敗分岐が残る．このため全段を `checked` で書き，到達しない分岐を本注に記録した（判断）．

演算表に含めないもの:

- 比較だけの範囲検査（`raw <= 100`，`(20..=80).contains(&raw)` など）．算術を含まず失敗しない．
- 拡大する変換（`u32::from(u8)` など）．`From` は失われる値がない．
- 値を変えない取り出し（`percent()`・`get()`・`ms()`）．

## 5. Lintの方針

### 5.1 有効にするLint

`kd-lighting-domain` と `kd-lighting-app` の `src/lib.rs` の先頭で，次のClippyのLintをcrate属性として有効にする．CIの `ci-clippy`（`scripts/ci/check.sh clippy` = `cargo clippy --workspace --all-targets --locked -- -D warnings`）が両crateを検査するため，違反はCIで失敗する．

| Lint | 水準 | 禁止するもの |
|---|---|---|
| `clippy::as_conversions` | `forbid` | 全ての `as` 変換 |
| `clippy::cast_possible_truncation`，`cast_possible_wrap`，`cast_sign_loss`，`cast_lossless` | `forbid` | `as` による切り詰め・符号の変化・拡大（`as_conversions` と重なるが，違反の理由を示すために併記） |
| `clippy::arithmetic_side_effects` | `deny` | 整数の `+`・`-`・`*`・`/`・`%`・`<<` 等のうち，オーバーフロー・0除算・panicの可能性があるもの（暗黙のwrap） |
| `clippy::integer_division` | `deny` | 整数の `/`（切り捨ての丸めを暗黙に起こす）．切り捨ては `checked_div` で明示する（NUM-06） |
| `clippy::float_arithmetic` | `forbid` | 浮動小数点の演算 |
| `clippy::allow_attributes`，`clippy::allow_attributes_without_reason` | `forbid` | `#[allow(...)]` による抑止．抑止は `#[expect(..., reason = "...")]` だけで行い，理由を必須にする |

`forbid` のLintは下位のモジュールで上書きできない．`deny` の2つ（`arithmetic_side_effects`，`integer_division`）は `range-proof` の演算のために `#[expect]` で局所的に抑止できるが，`scripts/domain/check_numeric_spec.py` が `NUM-xx` のタグと本書の `range-proof` の行を要求する．

### 5.2 Lintで捕まえないもの

- `wrapping_*`・`overflowing_*`・`unchecked_*`（`unsafe`）・`Wrapping<T>`: Clippyの上記のLintは明示的なメソッド呼出しを禁止しないため，`scripts/domain/check_numeric_spec.py` が語句で拒否する．`unchecked_*` は `unsafe` であり，`#![forbid(unsafe_code)]` でも拒否される．
- `Result`・`Option` の破棄: E09-01（`must_use`・`unused_must_use` の方針）で扱う．
- panicの経路（`unwrap`・添字など）: E10-02で扱う．

### 5.3 適用範囲とプロファイル

- Lintはcrate属性としてライブラリ（`src/`）にだけ効き，統合テスト（`tests/`）には効かない．テストは独立した期待値（例: `u64` で計算した換算式）を通常の演算子で書いてよい．
- ADR-0006はリリースプロファイルの `overflow-checks` を既定（false）とする．false の場合，整数の演算子のオーバーフローは折り返す（Rustの仕様）．コアは演算子を使わない（Lintで禁止）ため，オーバーフロー時の挙動はプロファイルによらず `checked_*` の結果で決まる．プロファイルは変更しない．
- `cargo test` は既定のdevプロファイル（`overflow-checks = true`）で実行され，テストコードの演算子のオーバーフローはpanicとして検出される．

## 6. 丸め規則

| 量 | 丸め | 根拠 |
|---|---|---|
| 自動輝度 | 0以上の値の切り捨て（`⌊60 × min(照度, 1000) ÷ 1000⌋`）．四捨五入しない（照度25で1.5→1） | `lighting.md` §5.2，UL-006，NUM-06 |
| 輝度・照度・指令ID | 行わない．範囲外はエラー（丸め・飽和で範囲内に収めない） | `lighting.md` §5.2，LGT-002.2，UL-007 |
| 時刻・経過時間 | 行わない（整数ms） | `lighting.md` §5.2 |
| センサー値・タイマ値からlx・msへの換算 | 本書の範囲外．入力受信・時刻源のアダプタで定める（未定） | コンテキストマップEC-02，EC-05 |

## 7. ベースラインA（C）との一致

同じ入力に対してコアの数値演算がベースラインA（`benchmarks/c`，E05-02）と同じ結果になることを，ゴールデンファイルで確かめる．

- 生成: `scripts/domain/numeric_golden.sh` が `scripts/domain/numeric_golden/dump_numeric.c` をベースラインAのソース（変更しない）とリンクして実行し，`testdata/numeric/c-baseline-a-v1.tsv` を書く．`--check` は再生成した結果とファイルの一致を確かめる．
- 内容（1076行）: 輝度・照度・指令IDの構築（境界値．計31行），自動輝度（照度0〜1000の全1001値と1000超の9値），次の指令ID（10値．Cでは公開関数がないため，判断関数でSETを発行させて次状態から読む），入力期限（15組）と応答期限（10組）の到達判定と到来時刻（Cの `kd_deadline_tick` の結果）．
- 比較: `kd-lighting-domain` の `tests/numeric_golden.rs` と `kd-lighting-app` の `tests/time_golden.rs` が全行を読み，Rustの結果を同じ書式にして一致を確かめる．行数も確かめ，空や途中までのファイルで通らないようにする．

Cの実装との違い（同じ結果になる理由）:

| 演算 | ベースラインA | コア（Rust） | 同じ結果になる条件 |
|---|---|---|---|
| 自動輝度 | `uint32_t` の演算子と `(uint8_t)` のキャスト | `u16` の `checked_*` と `TryFrom` | 途中結果が60000以下（両者とも値域の議論による） |
| 次の指令ID | 65535と比較して1か＋1を選ぶ三項演算子 | `checked_add` と `None` の分岐 | 全65535値（Rustは全値をテスト，ゴールデンは10値） |
| 期限の到来時刻 | `uint64_t` の加算（検査なし） | `checked_add` | 期限に到達したときだけ計算し，起点＋期限 ≦ 現在時刻 ≦ `u64::MAX` のため折り返さない．ゴールデンの上限付近の行（起点 `u64::MAX`−500，現在 `u64::MAX`）で確かめた |
| 時刻の巻き戻り | 直前の時刻より前を `KD_DEADLINE_ERR_TIME_REVERSED` | 起点より前を `TimeError::Reversed` | ゴールデンでは起動直後（直前の時刻＝起点）に巻き戻すため同じになる．起点の後に時刻を進めてから巻き戻す場合の扱いは期限監視の実装（E15-01等）で決める（未確認） |

## 8. 検査とCI

| 検査 | コマンド | CI |
|---|---|---|
| 数値のLint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | `ci-clippy.yml`（既存） |
| Lintの負例（違反を入れると失敗すること） | `python3 scripts/domain/check_numeric_lints.py` | `numeric-spec.yml` |
| 演算の分類の網羅 | `python3 scripts/domain/check_numeric_spec.py` | `numeric-spec.yml` |
| 分類検査器の自己テスト（負例） | `python3 -m unittest discover -s scripts/domain -p 'test_*.py'` | `numeric-spec.yml` |
| ゴールデンの鮮度 | `scripts/domain/numeric_golden.sh --check` | `numeric-spec.yml` |
| 境界値テスト・ゴールデン比較・compile-fail | `cargo test --workspace --locked` | `ci-test.yml`（既存） |

`check_numeric_lints.py` は両crateの `src/` を `target/numeric-lints/` へ写し，違反を1つずつ加えた複製（`as` 変換，整数の `+`，整数の `/`，`#[allow]` による抑止，浮動小数点の演算）にClippyを実行して，それぞれが期待したLint名で失敗することと，違反を加えない複製が通ることを確かめる．

## 9. 仮定・未確認・リスク

- 仮定: イベントの値の幅 `u32` はC ABI（E16-01）でも表現できる前提で決めた．E16-01が狭い符号化（例: 輝度を1オクテット）を選んでも，`lighting.md` §7.3のとおり境界で表現できない値は比較対象から外れるだけで，本書の演算は変わらない．
- 未確認: MCUのタイマの分解能とmsへの換算（E10系），時刻源アダプタでの丸め．
- 未確認: 起点の後に時刻が巻き戻った場合の期限監視の扱い（§7の表）．`lighting.md` §5.2はE15-01で再生器の扱いを決めるとしている．
- リスク（Issue記載）: 過剰なnewtypeで可読性が下がる．本書では時刻と経過時間の2型だけを追加し，換算の中間値には型を作らなかった（§3）．
- リスク: Clippyの版を上げるとLintの対象が変わりうる．`check_numeric_lints.py` の負例が失敗すれば検出できる．
