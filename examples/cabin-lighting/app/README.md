# kd-lighting-app: 照明例題のapplication層

状態: 初版（2026-12-08）．Issue: E08-03（#77）．要求ID: `CORE-03`，`VFY-01`（研究仮説 `H2`）．

本crate（`examples/cabin-lighting/app/`，パッケージ `kd-lighting-app`，層 `application`）は，照明例題の呼出し手順を置く．E08-03では，ADR-0008 §6で「適用」とした操作列TS-1（照明制御の起動手順）にTypestateを適用し，禁止操作がコンパイルエラーになることをcompile-failテストで示す．出力Port（E09-02）と期限監視は後続のIssueが追加する．

研究用の仮仕様（`docs/requirements/lighting.md` 確定版 v1）に対する比較実験用の実装であり，車両の機能ではない．安全性・規格への適合を主張しない．

## 1. 根拠とした文書と置き場所

- 適用範囲と禁止操作: ADR-0008（`docs/adr/0008-state-model.md`）§6の表の行TS-1（適用），TS-2（候補．採否をE08-03が決める），NT-1〜NT-4（不適用）
- 入力期限の起点が起動時刻であること: `lighting.md` §5.4
- 時刻を引数で受けること，`Instant` 等を `src/` に書かないこと: ADR-0004 §4，DR-05
- 状態・イベントの型: `kd-lighting-domain`（E07-02）の `LightingState`，`LightingEvent`
- 抽象化導入ゲート: ADR-0005 §8.2（Typestateの適用はE08-03の「計画済み」）

**置き場所の読み替え．** マニフェストのDeliverables `crates/domain-core（該当モジュール）`，`tests/compile_fail/` は，ADR-0005 §4の表では `examples/cabin-lighting/domain/` と読み替えられている．一方，ADR-0008 §6はTS-1を「照明制御の呼出し手順（`application`）」と定め，起動時刻（時刻の値）を受け取る．ADR-0004 §4によりドメインは時刻を受け取らないため，本Issueは `application` 層の本crateの `src/procedure.rs` と `tests/compile_fail/` に置いた（判断）．ADR-0005 §4の表の更新はE00系への提案とする．

起動手順は照明制御の起動（`lighting.md` §5.4の「起動時刻」を決める操作）であり，ECUの起動・停止処理（同§1で対象外）ではない．

## 2. 構成

| パス | 内容 |
|---|---|
| `src/lib.rs` | `#![no_std]`，`#![forbid(unsafe_code)]`．公開APIの再輸出 |
| `src/procedure.rs` | `DeadlineConfig`（検証済みの期限値），段階の型 `Unconfigured`・`Configured`・`Running`，起動手順 `LightingProcedure<S>` |
| `tests/procedure.rs` | 正しい順序での動作と，期限値の境界（0の拒否，1と `u32::MAX` の受理），起動時刻の境界（0，1，`u64::MAX`） |
| `tests/compile_fail.rs` | trybuildの実行器と，各ケースの見出し（`forbids:`，`expected-error:`）の検査 |
| `tests/compile_fail/` | compile-failの9件と期待するコンパイラの出力（`.stderr`），対照 `pass/valid_sequence.rs` |
| `tests/runtime_check_variant/procedure.rs` | 比較用: 同じ手順を実行時検査で書いた版（ライブラリには含めない） |
| `tests/runtime_check.rs` | 比較用の版のテスト（F1〜F4が実行時のエラーになること） |

## 3. Typestateの設計（TS-1）

```text
LightingProcedure<Unconfigured> --configure(DeadlineConfig)--> LightingProcedure<Configured>
LightingProcedure<Configured>   --start(now_ms)-------------> LightingProcedure<Running>
LightingProcedure<Running>      --handle(event, step)-------> （繰り返し）
```

- 段階を型パラメータ `S` で表し，各段階の `impl` に許す操作だけを置いた．段階の型はデータ（設定，起動時刻，状態）を持つため，`PhantomData` は使っていない．traitもマクロも使っていない（ADR-0005 §8.1のG2・G3に当たらない）．
- `configure`・`start` は `self` を値で受け取り（消費し），次の段階を返す．同じ値に2回呼ぶと「移動済みの値の使用」になる．
- `LightingProcedure` と段階の型は `Clone`・`Copy` を実装しない．複製して2回起動することを防ぐため．
- 段階の型のフィールドは非公開であり，`configure`・`start` を経ずに `Running` を作れない．
- `DeadlineConfig` は `lighting.md` §5.4の値（T_IN = 500 ms，T_ACK = 200 ms）を `SPEC` として持つ．`try_new` は0 msを拒否する（0の期限は起点と同時に切れるため）．車種差分の設定はE07-04の範囲であり扱わない．
- `handle` は判断関数を引数 `step` で受け取る．判断関数 `decide` はE08-02の成果物であり，本Issueの作成時点でdevelopに入っていないため，テストでは状態を変えないスタブを渡した．E08-02のマージ後は `decide` を渡す（または直接呼ぶ）形にする．期限監視への通知と指令の実行（`lighting.md` §7.4）はE09-02と期限監視の実装の範囲である．
- 動的なイベント（要求，SAMPLE，応答，期限切れ）にはTypestateを使っていない（Non-goals，ADR-0008 NT-1〜NT-4）．`handle` は9種のイベントをすべて同じ型 `LightingEvent` で受ける．

## 4. 禁止操作とcompile-failテスト

ADR-0008 TS-1の禁止操作は4つである．各ケースは見出しに対象（`forbids:`）と期待するエラーコード（`expected-error:`）を書く．`tests/compile_fail.rs` の `case_headers_cover_adr_and_match_stderr` が，F1〜F4のそれぞれに1件以上のケースがあること，各ケースの `.stderr` の最初のエラーが宣言したコードであることを確かめる．

| 禁止操作（ADR-0008 TS-1） | ケース | エラー |
|---|---|---|
| F1 設定前のイベント処理 | `ts1_f1_handle_before_configure.rs` | E0599 |
| F1（補助）設定を飛ばした起動 | `ts1_start_before_configure.rs` | E0599 |
| F1・F2（補助）段階の型の直接構築 | `ts1_running_stage_literal.rs` | E0451 |
| F2 起動前のイベント処理 | `ts1_f2_handle_before_start.rs` | E0599 |
| F3 設定の二重適用（設定済みに再設定） | `ts1_f3_configure_after_configure.rs` | E0599 |
| F3 設定の二重適用（同じ値に2回） | `ts1_f3_configure_same_value_twice.rs` | E0382 |
| F4 起動の二重実行（実行中に再起動） | `ts1_f4_start_after_start.rs` | E0599 |
| F4 起動の二重実行（同じ値に2回） | `ts1_f4_start_same_value_twice.rs` | E0382 |
| F4（補助）複製して2回起動 | `ts1_f4_start_copied_value.rs` | E0599 |

対照の `pass/valid_sequence.rs` は，ケースと同じ呼出しを正しい順序で書いたものであり，コンパイルできることを確かめる（ケースの失敗が順序以外の誤りによるものでないことを示すため）．

### 4.1 エラーメッセージの例

rustc 1.97.1（`rust-toolchain.toml`）の出力である．全文は各 `.stderr` にある．

F1・F2（`handle` を誤った段階で呼ぶ）．現在の段階と，その操作が使える段階の両方が示される．

```text
error[E0599]: no method named `handle` found for struct `LightingProcedure<Configured>` in the current scope
  --> tests/compile_fail/ts1_f2_handle_before_start.rs:11:16
   |
11 |     configured.handle(LightingEvent::ReqOff, |s, _| (*s, ()));
   |                ^^^^^^ method not found in `LightingProcedure<Configured>`
   |
   = note: the method was found for `LightingProcedure<Running>`
```

F4（実行中に `start`）も同じ形で，`the method was found for LightingProcedure<Configured>` と示される．

F3（設定済みに `configure`）．`configure` が使える段階は示されず，名前の似た別のメソッド `config` が提案される．この提案は誤りの説明にならない．

```text
error[E0599]: no method named `configure` found for struct `LightingProcedure<Configured>` in the current scope
  --> tests/compile_fail/ts1_f3_configure_after_configure.rs:10:24
   |
10 |     let _ = configured.configure(DeadlineConfig::SPEC);
   |                        ^^^^^^^^^
   |
help: there is a method `config` with a similar name, but with different arguments
  --> src/procedure.rs
   |
   |     pub const fn config(&self) -> DeadlineConfig {
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

F3・F4（同じ値に2回）．「二重の設定・起動」ではなく「移動済みの値の使用」として報告される．所有権の規則を知らない読み手には，禁止の理由が直接は分からない．

```text
error[E0382]: use of moved value: `configured`
  --> tests/compile_fail/ts1_f4_start_same_value_twice.rs:11:19
   |
 9 |     let configured = LightingProcedure::new().configure(DeadlineConfig::SPEC);
   |         ---------- move occurs because `configured` has type `LightingProcedure<Configured>`, which does not implement the `Copy` trait
10 |     let _first = configured.start(0);
   |                             -------- `configured` moved due to this method call
11 |     let _second = configured.start(100);
   |                   ^^^^^^^^^^ value used here after move
   |
note: `LightingProcedure::<Configured>::start` takes ownership of the receiver `self`, which moves `configured`
```

複製（`clone`）は `no method named clone found for struct LightingProcedure<S>` となり，複製を禁じた理由は示されない．直接構築は `E0451`（フィールドが非公開）となる．

### 4.2 Rustの版の更新と `.stderr`

trybuildは `.stderr` を完全一致で比べるため，コンパイラのメッセージが変わるとケースは失敗する．本crateでは次の構成にした．

- `.stderr` はtrybuildが `src/` の行番号を省いて記録する（`--> src/procedure.rs`）．ライブラリの行の追加・削除ではケースは壊れない．
- ツールチェーンの更新はADR-0006の更新方針に従うPRで行い，そのPRで `TRYBUILD=overwrite cargo test -p kd-lighting-app --test compile_fail` を実行して `.stderr` の差分をレビューする．
- 再生成の後も，見出しの検査（`case_headers_cover_adr_and_match_stderr`）が，各ケースが宣言したエラーコードで失敗していることを確かめる．メッセージの文言が変わっても，ケースが別の理由（例: 書き間違い）で失敗するようになった場合はこの検査が失敗する．

確認したこと（証跡 `evidence/test/2026-12-08-e08-03-typestate/`）: rustc 1.98.0でも9件の `.stderr` がすべて一致した．メッセージの1行を変えた場合（意図的な欠陥M6）はtrybuildだけが失敗し，見出しの検査は成功した．宣言と異なるコード（M7）と，F2を対象とするケースがない状態（M8）は，見出しの検査が失敗した．1.98.0より古い版・新しい版での一致は確かめていない（未確認）．

## 5. 実行時検査方式との比較（TS-1）

同じ手順を，段階を実行時の列挙型で持ち，誤った順序の呼出しで `Err(SequenceError::…)` を返す版で書いた（`tests/runtime_check_variant/procedure.rs`）．期限値の型 `DeadlineConfig` は共通にし，順序の扱いだけを比べた．行数は空行とコメントを除いた数である（`evidence/test/2026-12-08-e08-03-typestate/out/compare.md`）．

| 項目 | Typestate（`src/procedure.rs`） | 実行時検査（比較用の版） |
|---|---|---|
| 順序の扱いのコード量 | 74行 | 92行 |
| 禁止操作の検出の時点 | コンパイル時．プログラムのどの呼出し箇所でも | 実行時．テストや実行がその経路を通った場合だけ |
| 禁止操作のテスト | compile-fail 9件（56行と `.stderr`） | テスト関数4件（`tests/runtime_check.rs`，正しい順序のテストを含め61行） |
| 正しい順序での呼出し側の負担 | 段階ごとに値を受け取り直す（`let configured = p.configure(..)`） | 各操作の `Result` を扱う．特に `handle` は毎回 `Result` を返し，起動後には起こらないエラーの扱いを呼出し側が書く |
| 誤りのメッセージ | rustcのエラー（§4.1）．F1・F2・F4（誤った段階）は現在の段階と使える段階を示す．F3（設定済み）は無関係な `config` を提案する．同じ値への2回目の呼出しは「移動済みの値」として示される | 誤りの名前がそのまま値になる（`NotConfigured`，`NotStarted`，`AlreadyConfigured`，`AlreadyStarted`）．`unwrap` した場合は ``called `Result::unwrap()` on an `Err` value: NotStarted`` と表示される |
| 状態の値としての保存・比較 | 段階は型であり，値として比べられない（TS-1はTC-4により不要） | 段階を値として比べられる |

分かりやすさの評価（判断．実装担当1名の評価であり，被験者による測定ではない）: 実行時検査の方が誤りの名前は直接的である．Typestateの誤った段階の呼出し（F1，F2，実行中のF4）は，使える段階が示されるため同程度に分かる．同じ値への2回目の呼出しと設定済みへの再設定は，所有権の規則と段階の設計を知らないと理由が分からない．学習コストとメッセージの難解さの測定はE19-05で行う（Issueの「Risks」）．

TS-1でTypestateを採った理由はADR-0008 §6の基準（TC-1〜TC-4）による．比較の結果は，この選択を変える材料にならなかった（判断）: 起動手順の誤りはプログラムの誤りであり（TC-3），実行時検査では誤りを含む経路をテストが通らない限り検出されないのに対し，Typestateでは全ての呼出し箇所がコンパイル時に検査される．コード量はTypestateの方が少なかった．

## 6. TS-2（1イベントの処理手順）の採否

ADR-0008 §6はTS-2（判断 → 期限監視への通知 → 指令の実行．通知を省いて次へ進むことを禁止）を候補とし，採否をE08-03に委ねた．スケッチ2つ（`evidence/test/2026-12-08-e08-03-typestate/sketches/`．製品コードではない）で比べた．

| 項目 | Typestate（`ts2_typestate.rs`） | 通常の関数（`ts2_plain.rs`） |
|---|---|---|
| 行数（空行・コメント除く．スタブの型を含む） | 68行 | 35行 |
| 通知を省いた場合 | コンパイルエラー（E0599: `execute` は `EventStep<Notified>` にしかない） | コンパイルできる（検出はテストに依る） |
| 呼出し側の構成 | 段階の値を持ち回る．ループで使うには所有者が `Option` で段階を預かり，取り出しに失敗した場合の扱い（スケッチでは `expect`）が要る | 3つの操作を順に呼ぶ1つの関数．呼出し側は順序を組み替えられない |

**決定: TS-2にはTypestateを採らない．** 理由（判断）: (1) 3つの操作は1つの関数の中の順序であり，通常の関数にすれば呼出し側は順序を変えられない．省略の誤りはその関数の中だけで起こり得る．(2) Typestateにしても，段階の値を捨てる（dropする）ことは型では防げず，`#[must_use]` の警告に留まる（推測．スケッチでは確かめていない）．(3) 記述量が約2倍になり，ループの所有者に実行時の失敗経路（`expect`）が増える．通知漏れの検出は，期限監視への通知を実装するIssue（E09-02と期限監視の実装）のテストで行う．ADR-0008の仮定A-5（「TS-2を採らなくても通知漏れは通常のコードとテストで防げる」）のうち，テストでの検出は未確認であり，そのIssueで確かめる．

## 7. 抽象化導入ゲートの記録（ADR-0005 §8.2，計画済み）

- 導入する抽象: TS-1の起動手順のTypestate（`src/procedure.rs` の `LightingProcedure<S>` と段階の型）．ADR-0005 §8.1のG4（型レベルの状態機械）に近いが，汎用の部品ではなく例題に閉じた型である．マニフェストのE08-03が明示的に求める要素であり，§8.2の「計画済み」に当たる．
- 存在理由と要求ID: `CORE-03`（静的な操作順序に限りTypestateを適用），`VFY-01`（compile-failテスト），研究仮説 `H2`．
- B版（E-1）: 実行時検査の版（`tests/runtime_check_variant/procedure.rs`）．比較の結果は§5．
- 削除条件: ADR-0005 §8.7のD-1〜D-6．特にD-1（E07-05の比較でB・B+と同等以下）．削除する場合は `src/procedure.rs` の段階の型を比較用の版の列挙型に置き換え，`tests/compile_fail/` のTS-1のケースを `tests/runtime_check.rs` の実行時テストに置き換える．
- 採否の判定はE07-05で行う．

## 8. 既知の制限・未確認

- `handle` の `step` は判断関数の差し込み口であり，E08-02の `decide` と組み合わせた確認はしていない．
- 起動時刻は単調な時刻のミリ秒値（`u64`）として受け取るだけで，時刻の単位・巡回・範囲の扱いは期限監視の実装で決める．
- `.stderr` の一致はmacOS（arm64）でrustc 1.97.1と1.98.0について確かめただけである．他のホストでの一致は未確認．
- メッセージの分かりやすさは実装担当の判断であり，被験者による測定ではない（E19-05）．
