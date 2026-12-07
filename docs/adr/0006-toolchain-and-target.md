# ADR-0006: ツールチェーン・ターゲットMCU・Cコンパイラ

## ステータス

提案

- 日付: 2026-12-07
- Issue: E04-03（#52）
- 要求ID: OPS-01，CORE-01，RT-02，AG-04（採用ゲート「ターゲット性能予算が明確」）

## 文脈

仕様書v0.2§21は，対応するRust版・MCU・Cコンパイラを未決事項としている．性能予算（E06-06），no_std検査（E10-01），ABI検証（E16-03，E17-01），CI（E04-05）はいずれもこの選定を前提にする．本ADRは評価用の選定であり，量産・安全関連の利用を想定した選定ではない．

根拠の区分はE03-02（`docs/research/industrial-requirements.md` §3.0）に合わせる．「本文」はページ本文（取得ツールの要約を含む）を確認したもの，「検索要約」は検索結果の要約しか読めていないもの（未確認扱い），「実行」はローカルでコマンドを実行して確かめたもの．出典番号［T1］〜は§参考の表を参照する．確認日はすべて2026-12-07．

### 事実（出典を確認したもの）

- F1: upstream Rustは6週ごとに安定版を出し，サポートするのは最新の安定版だけでLTSはない（E03-02 PRC-06）．2026-12-07時点のstableは1.100.1（`channel-rust-stable.toml` の `date = "2026-11-27"`）［T1，実行］．
- F2: upstream Rustの `thumbv7em-none-eabihf` はTier 2（ビルドは保証，テストは常には実行されない）である（E03-02 PRC-05，S9）．
- F3: Ferrocene 26.08.0は2026-10-14に発表され，Rust 1.96と1.97の変更を含むとされる［T2，本文］．リリースノートは取り込んだupstream版を1.96.0，1.96.1，1.97.0，1.97.1とし，新たな適格ターゲットとして `aarch64-unknown-qnx`，`armv7r-none-eabihf`，`x86_64-pc-qnx` を挙げる［T3，本文．`main` ブランチ版の文書で，開発中のため不完全な場合があると明記されている］．
- F4: Ferrocene 26.05.0（2026-07-28発表）はRust 1.93.0〜1.95.0の変更を含み，`thumbv7em-none-eabihf` は `-C target-cpu=cortex-m4` に限って適格とした［T4，本文］．
- F5: Ferroceneの公開ユーザーマニュアル（`main` 版）の対象一覧は，`thumbv7em-none-eabihf` を含む6つのベアメタルターゲットをqualifiedとし，それらは「x86-64 Linux（glibc）からクロスコンパイルする場合に限り」適格とする．`aarch64-apple-darwin` ホストはquality managed（適格ではない）．CPUの制限はこのページには記載がない［T5，本文］．
- F6: Ferroceneのリリースノート一覧（`main` 版）には26.11.0があり，取り込んだupstream版を1.98.0〜1.99.1としている［T6，T7，本文］．一方，Ferrous Systemsのブログの記事一覧に26.11.0の発表はなかった［T8，本文］．26.11.0が既にリリースされたかは未確認．
- F7: Ferroceneのバイナリと顧客向け文書（安全マニュアルを含む）は有償サブスクリプション（1ユーザーあたり€25/月または€240/年との記載）である（E03-02 PRC-01，S2，S4）．
- F8: Arm GNU Toolchainは配布先がArmのGitLabのパッケージレジストリに移っている（developer.arm.comのダウンロードページはgitlab.arm.comへリダイレクトする）．レジストリの最新は `15.3.rel2`（2026-10-12登録）で，`15.3.rel1`（2026-07-02）がその前である［T9，T10，実行］．macOS arm64向けアーカイブを取得し，同梱の `.sha256asc` とSHA-256が一致することを確かめた．`arm-none-eabi-gcc --version` は `arm-none-eabi-gcc (Arm GNU Toolchain 15.3.Rel2 (Build arm-15.181)) 15.3.1 20260627` を返した［実行，下記E2］．
- F9: STM32F446RE はCortex-M4（単精度FPU付き），最大180 MHz，Flash 512 KB，SRAM 128 KB，量産中，供給期間の表示は10年（2036年1月まで）．グレードは「Industrial」でAEC-Q100の記載はない［T11，本文］．評価ボードNUCLEO-F446REはST-LINKデバッガを内蔵し，量産中である［T12，本文］．
- F10: NXP S32K1ファミリはAEC-Q100認定，ISO 26262に「ASIL Bまで」準拠と表明，Cortex-M0+またはCortex-M4F，最低15年の供給期間を掲げる（いずれもベンダー表明）［T13，本文］．S32K144EVB-Q100は$105.00（"Pending Stock"）とOpenSDAデバッガ内蔵が掲載されている［T14，本文］．
- F11: crates.ioで，`embassy-stm32` 0.6.0（2026-03-20，MIT OR Apache-2.0）は `stm32f446re` featureを持ち，`stm32f4xx-hal` 0.23.0（2025-09-23，0BSD，`rust-version` 1.62）は `stm32f446` featureを持つ．S32K144向けは `s32k144` 0.10.0（2019-01-17），`s32k144-pac` 0.1.0（2022-03-18），`s32k144evb` 0.8.0（2020-03-14）が最新で，embedded-hal 1.0の実装を確認できるcrateはなかった．TriCore（AURIX），TMS570，TRAVEO T2Gについても，PAC（TRAVEOのみ0.0.1）を除くHAL crateは見つからなかった［T15，実行］．
- F12: Rustの `armebv7r-none-eabi(hf)`（ビッグエンディアンArmv7-R）はTier 3である［T16，検索要約］．TMS570LC4357はCortex-R5F（ロックステップ，300 MHz）でAuto Q-100の表示がある［T17，本文］．ビッグエンディアン（BE32）であることはTIの製品ページの記述として検索要約で確認した［T18，検索要約］．
- F13: HighTecはAURIX（TC3x/TC4x）向けにISO 26262 ASIL Dで適格とするRustコンパイラを提供していると表明している．upstream RustとFerroceneの対象一覧にTriCoreはない（E03-02 PRC-04，PRC-05）．AURIX TC375 Lite Kitの販売価格は地域のDigiKeyで約£76（税別）〜€98（税別），メーカーのリードタイムは97〜99週との表示があった［T19，検索要約］．

### 推測

- 車載の量産で多いMCUは，ルネサスRH850，Infineon AURIX，NXP S32K等の車載認定品であり，汎用のSTM32F4は量産ECUを代表しない．ただし照明例題の判断ロジック（純粋関数）とC ABI境界の検証では，コアのアーキテクチャ（Armv7E-M，Cortex-M4F）とABI（AAPCS，hard-float）が評価の対象であり，S32K14xと同じコア・同じRustターゲットを使うことで，コード生成と性能の傾向をある程度共有できる．性能の絶対値（クロック，Flashのウェイト，キャッシュ）は機種ごとに異なり，そのまま移せない．
- Ferroceneの版は3か月ごと（2月・5月・8月・11月）に出ている（F3，F4，F6とE03-02の版の並びから推測）．

### 未確認

- Ferrocene 26.08.0（またはそれ以降の版）で `thumbv7em-none-eabihf` が `-C target-cpu=cortex-m4` の条件で適格であり続けるか．LTO・`opt-level`・`panic=abort` などの最適化オプションに安全マニュアル上の制約があるか（安全マニュアルは顧客向け文書で未入手）．
- Rust 1.97.1（upstream）でビルドできるコードがFerrocene 26.08.0でも同じくビルドできるか（Ferroceneでのビルドは未実施）．
- Ferroceneがベンダーとして認証済みと表明する `core` のサブセットに，コアが使う `core` APIが入るか（E03-02 PRC-03）． <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品（Ferrocene）の公開情報の要約であり，本OSSの主張ではない -->
- 適格ターゲットの名前が版によって異なるか．E03-02 PRC-02によると，26.02.0のリリースノートはCortex-M4向けに `thumbv7em-m4-none-eabihf` という別名のターゲットを適格とし，26.05.0の発表は `thumbv7em-none-eabihf` を `-C target-cpu=cortex-m4` に限って適格とする．採用版で本ADRのターゲット名（`thumbv7em-none-eabihf`）のまま適格か，別名のターゲットへの切り替えが必要かは，採用版の安全マニュアルで確認する（§5の表の1〜3行目に関係する）．
- 選定したボードの現在の販売価格と在庫（下記の価格は検索要約の値で，販売ページで再確認していない）．
- `embassy-stm32` 0.6.0 の最小Rust版（crates.ioの `rust_version` は未設定）．本ADRでは1.97.1で型検査が通ることだけを確かめた（E3）．

## 決定

### 1. Rustツールチェーンの固定方式と版

- リポジトリのルートに `rust-toolchain.toml` を置き，`channel = "1.97.1"`，`components = ["rustfmt", "clippy"]`，`targets = ["thumbv7em-none-eabihf"]`，`profile = "minimal"` に固定する．`stable` や `1.97` のような浮動する指定は使わない．
- 版の選び方: 「選定時点でリリース済みのFerroceneの最新版が取り込んだupstream Rustの最終パッチ版」とする．2026-12-07時点ではFerrocene 26.08.0（F3）が該当し，その最終パッチ版は1.97.1である．26.11.0は発表を確認できないため使わない（F6）．
- 理由: 将来，適格ツールチェーンに移るときに，upstreamの新しい言語機能・標準ライブラリAPIを使っていて移れない，という障害を避ける（E03-02 §3.2）．upstream stable（1.100.1）より3版古いことを受け入れる．
- MSRV: ワークスペースの `rust-version` は `rust-toolchain.toml` の版と同じ値（1.97）にする．`Cargo.toml` の作成と設定はE04-05が行う．
- 更新方針:
  1. Ferroceneの新しい版が発表されたら（3か月ごとと推測），その版が取り込んだupstreamの最終パッチ版への更新を検討する．発表から更新までの期限は置かず，更新しない場合はその理由をPRに残す．
  2. 更新はこのADRの「変更履歴」とE04-05のCIを同じPRで変え，`cargo fmt --check`，`cargo clippy --all-targets -- -D warnings`，`cargo test`，`cargo build --target thumbv7em-none-eabihf`（E10-01で追加）をすべて実行して結果を記録する．
  3. upstreamのセキュリティ修正が固定版に影響する場合は，Ferroceneの版を待たずにupstreamの修正版へ上げてよい．その場合はFerroceneとの差をこのADRに記録する．
  4. 依存crateがより新しいRustを要求する場合は，依存の版を下げるか採用をやめることを先に検討する（E03-02 PRC-06，PRC-14）．Rust版を上げる場合は1.の条件から外れることをADRに記録する．
  5. 方針そのもの（Ferroceneの版に合わせること）を変える場合は新しいADRで置換する．

### 2. 評価用MCU（1種）

比較した候補（4種）:

| 候補（ボード） | コア／Rustターゲット | 入手性と価格 | Rustサポート | 適格ツールチェーンの対応 | 車載での代表性 | 判定 |
|---|---|---|---|---|---|---|
| STMicro STM32F446RE（NUCLEO-F446RE） | Cortex-M4F，180 MHz／`thumbv7em-none-eabihf`（Tier 2） | 量産中，ST-LINK内蔵で別のデバッガ不要．単価は約$14.60〜$18.45（販売店，検索要約）［T12，T20］ | `embassy-stm32` 0.6.0，`stm32f4xx-hal` 0.23.0 が対応し，固定版1.97.1で型検査が通った（E3） | Ferroceneの公開文書でqualified（26.05.0では `target-cpu=cortex-m4` に限定）．採用版での適格性は未確認（F4，F5） | 低〜中．汎用・産業グレードでAEC-Q100の記載なし（F9）．コアとターゲットはS32K14xと共通 | **採用** |
| NXP S32K144（S32K144EVB-Q100） | Cortex-M4F／`thumbv7em-none-eabihf`（Tier 2） | $105.00，"Pending Stock"．OpenSDA内蔵［T14］ | PACが2019〜2022年で止まっており，embedded-hal 1.0実装を確認できない（F11） | STM32F446REと同じターゲット・CPU | 高．AEC-Q100，ISO 26262（ASIL Bまで）準拠と表明（F10，ベンダー表明） | 却下（代替候補） |
| Infineon AURIX TC375（AURIX TC375 Lite Kit） | TriCore／upstreamにターゲットなし | 約£76〜€98（税別），リードタイム97〜99週の表示（検索要約）［T19］ | upstreamで不可．HighTecの商用コンパイラが前提（F13） | Ferrocene対象外．HighTecは自社がASIL Dで適格と表明（評価版は登録制，商用価格は非公開） | 高（車載で広く使われると推測） | 却下 |
| TI TMS570LC4357（LAUNCHXL2-570LC43） | Cortex-R5F，ビッグエンディアン／`armebv7r-none-eabihf`（Tier 3） | 価格はTIの製品ページに表示なし．USB JTAGデバッガ内蔵［T17］ | Tier 3でstd/coreの配布がない．HAL crateは見つからない（F11，F12） | Ferroceneのqualifiedは `armv7r-none-eabihf`（リトルエンディアン）で，ビッグエンディアン版はexperimental（F5） | 中〜高．Auto Q-100表示のある安全向けMCU | 却下 |

選定: **STM32F446RE（評価ボードNUCLEO-F446RE）1種**．

選定理由:

- 既存のHAL crate（embedded-hal実装）が保守されており，固定するRust版で型検査が通る．E17-01はHAL/RTOSの自作をNon-goalとしているため，HAL crateが使えることを最優先にした．
- Rustターゲット `thumbv7em-none-eabihf` と `-C target-cpu=cortex-m4` は，Ferroceneが26.05.0で適格としたターゲット・CPUの組と一致する．将来の適格ツールチェーンへの移行で，ターゲットを変えずに済む可能性がある（適格性そのものは未確認．§4）．
- 評価ボードが安価でデバッガを内蔵し，追加のハードウェアが少ない．
- コア（Cortex-M4F）とRustターゲットが車載認定品のS32K14xと共通であり，S32K144へ移す場合もターゲットトリプル・コンパイラ・フラグを変えずに済む見込みである（推測）．

却下理由:

- S32K144: 車載での代表性は最も高いが，保守されたHAL crateがなく，E17-01でHALを書く必要が生じる（Non-goalに反する）．価格もボード1枚$105で高い．車載代表性の不足が問題になった場合の第一の移行先とする（同じターゲット・フラグのまま，HAL部分だけを差し替える）．
- AURIX TC375: upstream Rustで扱えず，商用コンパイラ（評価版は30日の登録制，商用価格非公開）の承認が必要．リードタイムの表示が長い．仕様書§4のno_std検査をupstreamツールチェーンでCI化できない．
- TMS570LC4357: ビッグエンディアンのArmv7-RはupstreamでTier 3であり，固定版のstableで `core` を配布しない．Ferroceneの適格対象もリトルエンディアン版である．Cの標準ライブラリもビッグエンディアン版を別に用意する必要がある（検索要約）．

### 3. ターゲットのビルド条件（Rust）

| 項目 | 値 |
|---|---|
| ターゲットトリプル | `thumbv7em-none-eabihf` |
| CPU指定 | `-C target-cpu=cortex-m4`（`.cargo/config.toml` の `[target.thumbv7em-none-eabihf] rustflags` に置く．追加はE10-01） |
| リリースプロファイル | `opt-level = 2`，`lto = "fat"`，`codegen-units = 1`，`panic = "abort"`，`debug = 2`，`overflow-checks` は既定（false） |
| ホストの基準 | `x86_64-unknown-linux-gnu`（upstream Tier 1．Ferroceneの適格なクロスコンパイル元，F5） |

`opt-level = 2` はCの `-O2` と揃え，比較実験（ベースラインB・C）で最適化水準の差を作らないためである．サイズ最適化（`opt-level = "s"`／`-Os`）を使う場合は両言語で同時に変える．

### 4. Cコンパイラとフラグ

| 用途 | コンパイラ | 版 | フラグ |
|---|---|---|---|
| ターゲット（Cハーネス，C shim，ABIのレイアウト検査） | Arm GNU Toolchain（`arm-none-eabi-gcc`） | 15.3.Rel2（GCC 15.3.1 20260627，Build arm-15.181） | `-mcpu=cortex-m4 -mthumb -mfloat-abi=hard -mfpu=fpv4-sp-d16 -std=c11 -O2 -g -ffunction-sections -fdata-sections -fno-common -Wall -Wextra -Wpedantic -Werror` |
| ターゲットのリンク（暫定） | 同上 | 同上 | `-Wl,--gc-sections`．Cランタイム（newlib/newlib-nano）とスタートアップの組合せは，Rust側のランタイム（`cortex-m-rt` 等）との関係が決まるE17-01で確定する |
| ホスト（Cハーネスのホスト実行） | CIのx86_64 Linuxイメージ（Ubuntu 24.04を想定）の `gcc` | E04-05でCI上の `gcc --version` を記録して確定する（未確定） | 同じ警告フラグと `-std=c11 -O2 -g` |

- 理由: Arm GNU ToolchainはArmが配布する無償のツールチェーンで，ボードのベンダーに依存しない．Rustの `thumbv7em-none-eabihf` とEABI属性（v7E-M，VFPv4-D16，引数はVFPレジスタ渡し，8バイト整列）が一致することを確かめた（E2）．
- 却下: LLVM（clang）系は，Rust側と同じバックエンドになり，独立した別コンパイラでABIを照合するという検査の意味が弱まるため，ターゲットの主コンパイラにはしない（ホストでの追加検査に使うことは妨げない）．商用の車載Cコンパイラ（例: IAR，Green Hills，TASKING）は購入承認が必要で，評価段階では使わない．
- 注意（E2で判明）: このGCCが出力するオブジェクトは `Tag_ABI_enum_size: small`（短いenum）である．Rust 1.97.1でも，値0と1だけを持つ `#[repr(C)]` enumのサイズはこのターゲットで1バイトであり（E4），ホスト（aarch64-apple-darwin）では1バイトでない（同じ静的アサーションが失敗した）．つまり列挙型のサイズはホストとターゲットで異なり，ホストでのレイアウト検査はターゲットのレイアウトを保証しない．仕様書§6はRustのenumをCへ直接公開しないことを求めている．本ADRはこれに加えて，C側でも境界に `enum` 型を置かず固定幅整数（`uint8_t` 等）を使うことを提案する．最終決定はE16-01（C ABI契約）とし，E16-03（レイアウト検査）へも申し送る．

### 5. 適格ツールチェーンとの互換性

| 項目 | 状態 | 根拠 |
|---|---|---|
| `thumbv7em-none-eabihf` がFerroceneのqualifiedターゲットとして公開文書に掲載されている | 確認済み（`main` 版文書の記載として） | F5 |
| `-C target-cpu=cortex-m4` の条件付きで適格（26.05.0） | 確認済み（ベンダー発表の記載として） | F4 |
| 採用候補のFerrocene 26.08.0で同じ条件のまま適格か | 未確認 | 26.08.0のリリースノートにCPU指定の記載がない（F3）．安全マニュアル未入手 |
| Rust 1.97.1でビルドできるコードがFerrocene 26.08.0でビルドできるか | 未確認 | Ferroceneでのビルド未実施（サブスクリプション未購入） |
| 適格なクロスコンパイルのホスト | 確認済み（x86_64 Linuxに限るとの記載） | F5．開発者のmacOS（`aarch64-apple-darwin`）は適格の対象外 |
| リリースプロファイル（LTO，`opt-level`，`panic=abort`）が安全マニュアルの制約内か | 未確認 | 安全マニュアル未入手 |
| コアが使う `core` APIが，Ferroceneが認証済みと表明するサブセットに入るか | 未確認 | コア未実装．使用APIの一覧はE10-01以降で作れる（CORE-01） | <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品（Ferrocene）の公開情報の要約であり，本OSSの主張ではない -->
| 依存crate（HAL，`cortex-m-rt`，Embassy）の適格性 | 適格の対象外（確認済み） | Ferroceneはコンパイラと `core` の一部を対象とし，第三者crateは利用者側で正当化する（E03-02 PRC-14）．HALはshell側に置き，コアの依存に入れない |
| Arm GNU Toolchain（Cコンパイラ）の適格性 | 適格性の表明は確認していない（未確認） | 評価・ハーネス用であり，製品のCコンパイラは統合者が選ぶ |

### 6. 適格ツールチェーンへの将来移行の障害

- 費用と承認: Ferroceneのサブスクリプション（F7）はプロジェクトオーナーの承認事項．本Issueでは購入も問い合わせもしない．
- ホストの制約: 適格なビルドはx86_64 Linuxからのクロスコンパイルに限られる（F5）．証跡にするビルドはCI（x86_64 Linux）で行い，開発者のmacOSでのビルドは参考扱いにする．
- 版の遅れ: Ferroceneはupstreamより数か月遅れる（F3，F1）．固定版をFerroceneに合わせる方針（§1）で緩和する．依存crateが新しいRustを要求すると障害になる．
- CPU指定とオプションの制約: 適格範囲が `target-cpu` やオプションで限定される可能性がある（F4）．
- Ferroceneの認証済み `core` の範囲（ベンダー表明）: ASIL Bまでで一部の関数に限られる（E03-02 PRC-03）． <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品（Ferrocene）の公開情報の要約であり，本OSSの主張ではない -->
- 第三者crate: HAL・ランタイムcrateは適格の対象外であり，コア（no_std，allocator不要，依存なし）とshellを分ける構成（CORE-01，ADR-0004/0005で定める予定）が前提になる．
- MCUの変更: S32K144等の車載認定品へ移る場合，ターゲット・CPU指定が同じなら移行の障害はHALの差し替えに限られる見込み（推測）．AURIX・RH850へ移る場合はupstream Rustが使えず，商用コンパイラが必要になる．

### 7. 選定MCUの入手に必要な費用と承認事項

本Issueでは購入しない（Non-goal）．E17-01の着手前に，プロジェクトオーナーが次を承認する．

| 項目 | 数量 | 概算費用 | 承認・確認事項 |
|---|---|---|---|
| NUCLEO-F446RE | 2台（実施用1台，E17-01の「別担当による手順の再現」と故障時の予備に1台） | 1台あたり約$14.60〜$18.45（販売店の表示，検索要約，未確認）．2台で約$30〜$37 | 購入の承認，購入先（STのeStoreまたは販売店）の選定，送料・関税・消費税を含む上限額．上限案は総額15,000円（為替と送料が未確認のため余裕をみた案であり，オーナーが決める） |
| USBケーブル（ボードのST-LINK用） | 2本 | 手持ちがなければ数百円程度（推測） | ボードのUSBコネクタ形状を購入前に確認する（未確認） |
| 卓上LED・抵抗・ブレッドボード・ジャンパ線 | 1式 | 数百円〜千円程度（推測） | ボード上のユーザーLEDで足りる場合は不要．PWM出力に使えるピンはE17-01で確認する |
| Arm GNU Toolchain，rustup，書き込みツール（probe-rs等） | — | 無償 | 各ライセンスの確認（E27-04の依存監査の対象）．ST-LINKのファームウェア更新が必要な場合のSTのツールは，利用許諾の確認をオーナーが行う |
| Ferroceneサブスクリプション | — | €25/月または€240/年（1ユーザー，F7） | 本ADRでは購入しない．安全関連の評価に進む判断をするときに別途承認する |
| 人手の作業 | — | — | ボードの受け取り・接続・書き込み・実機動作の確認（E17-01の `needs:human`） |

## 影響

- 良い点: Rust版・ターゲット・Cコンパイラ・フラグが決まり，E04-05（CI），E06-06（性能予算），E10-01（no_std検査），E16-03／E17-01（ABI検査）が具体的な値で着手できる．
- 良い点: ターゲットとCPU指定をFerroceneの適格範囲（公開情報上）に合わせたため，将来の移行でターゲットの変更が不要な可能性がある．
- 悪い点: 汎用MCUのため，車載の量産ECUを代表しない．測定値（ROM/RAM/実行時間）は「STM32F446RE上の観測値」として報告し，車載MCUの性能として一般化しない（RT-02．WCETの上界とは区別する）．
- 悪い点: upstreamの最新stableより古い版に固定するため，新しい言語機能と，upstreamのセキュリティ修正（最新版にのみ提供）を受けられない．
- 悪い点: 開発者のmacOSと証跡用のx86_64 Linuxでホストが異なり，ホスト側の結果が環境で変わる可能性がある．
- E04-05への影響: E04-05のDeliverablesにも `rust-toolchain.toml` がある．本ADRの値（1.97.1）を使い，E04-05は内容を変えずに引き継ぐか，変える場合は本ADRを更新する．
- 見直しの条件: (1) Ferroceneの新しい版の発表（§1の更新方針），(2) 採用版の安全マニュアルでCPU・オプションの制約が判明したとき，(3) 車載代表性の不足が評価（E19，E20）やレビューで問題とされたとき（S32K144への移行を検討），(4) 選定ボードが入手できないとき，(5) 必要なHAL crateが固定版のRustでビルドできなくなったとき．

## 仮定

| 仮定 | 確認方法 | 担当 |
|---|---|---|
| Ferrocene 26.08.0でも `thumbv7em-none-eabihf`＋`cortex-m4` が適格である | 安全マニュアル（顧客向け）の確認．購入承認後 | オーナー判断の後，E25-05 |
| Rust 1.97.1のコードはFerrocene 26.08.0でビルドできる | Ferroceneでのビルド（承認後） | E25-05 |
| 照明例題の評価にはCortex-M4Fの汎用MCUで足り，車載認定品でなくても比較実験の結論は変わらない | E19の評価とレビューで問題にされないことを確認する．問題になればS32K144へ移す | E17-01，E19 |
| NUCLEO-F446REは承認後に入手できる（在庫と価格は変動する） | 購入時に販売ページで確認 | E17-01 |
| `embassy-stm32` または `stm32f4xx-hal` でLED PWM出力と周期実行が書ける | E17-01で実装して確認 | E17-01 |
| Rust（`thumbv7em-none-eabihf`）とArm GNU Toolchain（上記フラグ）の構造体レイアウトが固定幅整数だけの `#[repr(C)]` で一致する | 静的アサーションをターゲット向けの両コンパイラで有効にする | E16-03，E17-01 |
| ホストのCコンパイラはUbuntu 24.04の `gcc` で足りる | E04-05でCI上の版を記録 | E04-05 |

## 参考

### 検証の記録（2026-12-07，ローカル）

環境: macOS（Darwin 25.5.0 arm64），rustup 1.29.1．証跡のスクリプトと出力はPR本文に添付する．

- E1: 空のno_std crate（`#![no_std]`，依存なし，`pub fn add(u32,u32)->u32` のみ）を本ADRの `rust-toolchain.toml` を置いたディレクトリで `cargo build --release --target thumbv7em-none-eabihf -v`（`-C target-cpu=cortex-m4`，上記プロファイル）でビルドした．終了コード0．`rustup show active-toolchain` は `1.97.1-aarch64-apple-darwin (overridden by ... rust-toolchain.toml)`，`rustc 1.97.1 (8bab26f4f 2026-07-14)`，LLVM 22.1.6．
- E2: Arm GNU Toolchain 15.3.Rel2（macOS arm64版）で `probe.c`（`uint32_t` と `float` の関数，サイズ・整列の `_Static_assert`）を上記フラグでコンパイルし，終了コード0．`arm-none-eabi-readelf -A` で，C側とRust側（E1と同じソースを `--emit=obj`）のオブジェクトがともに `Tag_CPU_arch: v7E-M`，`Tag_FP_arch: VFPv4-D16`，`Tag_ABI_VFP_args: VFP registers`，`Tag_ABI_align_needed: 8-byte` であることを確かめた．C側だけに `Tag_ABI_enum_size: small` がある．リンクと実機での実行は行っていない．
- E3: `embassy-stm32 = "=0.6.0"`（`stm32f446re`，`rt`）と `stm32f4xx-hal = "=0.23.0"`（`stm32f446`）に依存する空のno_std crateを `cargo +1.97.1 check --target thumbv7em-none-eabihf` で型検査し，終了コード0．HALの動作確認ではない．
- E4: `#[repr(C)] enum Small { A = 0, B = 1 }` と `const _: () = assert!(size_of::<Small>() == 1);` を `rustc +1.97.1 --target thumbv7em-none-eabihf -C target-cpu=cortex-m4 --emit=metadata` でコンパイルし終了コード0．同じソースをホスト（aarch64-apple-darwin）向けにコンパイルするとアサーションで失敗した（E0080）．

これらは適格ツールチェーン（Ferrocene）でのビルドでも，証跡用ホスト（x86_64 Linux）でのビルドでもない．

### 関連文書

- Issue E04-03（#52），E03-02（#42，`docs/research/industrial-requirements.md` §3），E02-01（#36，`docs/research/landscape/rust-embedded.md`）
- 仕様書 `docs/katadrive_agent_spec_v0.2.md` §4，§6，§8，§10，§21
- 後続: E04-05（CI），E06-06（性能予算），E10-01（no_std検査），E16-01／E16-03（C ABI），E17-01（実機），E25-05（ツール信頼性評価）
- `rust-toolchain.toml`（本ADRで追加）

出典（確認日はいずれも2026-12-07）:

| 番号 | 出典 | URL | 区分 | 確認方法 |
|---|---|---|---|---|
| T1 | Rust stable channel manifest | https://static.rust-lang.org/dist/channel-rust-stable.toml | 一次 | 実行（取得して `date` と `rustc` の版を読んだ） |
| T2 | Ferrous Systems「Ferrocene 26.08.0 Now Live!」 | https://ferrous-systems.com/blog/ferrocene-26-08-0/ | 一次 | 本文 |
| T3 | Ferrocene 26.08.0 Release Notes（`main` 版） | https://public-docs.ferrocene.dev/main/release-notes/26.08.0.html | 一次 | 本文 |
| T4 | Ferrous Systems「Ferrocene 26.05.0」 | https://ferrous-systems.com/blog/ferrocene-26-05-0/ | 一次 | 本文 |
| T5 | Ferrocene User Manual「Targets」（`main` 版） | https://public-docs.ferrocene.dev/main/user-manual/targets/index.html | 一次 | 本文 |
| T6 | Ferrocene Release Notes 一覧（`main` 版） | https://public-docs.ferrocene.dev/main/release-notes/index.html | 一次 | 本文 |
| T7 | Ferrocene 26.11.0 Release Notes（`main` 版） | https://public-docs.ferrocene.dev/main/release-notes/26.11.0.html | 一次 | 本文 |
| T8 | Ferrous Systems ブログ一覧 | https://ferrous-systems.com/blog/ | 一次 | 本文 |
| T9 | Arm GNU Toolchain パッケージレジストリ（GitLab API） | https://gitlab.arm.com/api/v4/projects/tooling%2Fgnu-toolchains-for-arm/packages | 一次 | 実行（版と登録日を取得） |
| T10 | Arm GNU Toolchain 15.3.rel2（macOS arm64，arm-none-eabi） | https://gitlab.arm.com/api/v4/projects/tooling%2Fgnu-toolchains-for-arm/packages/generic/gnu-toolchain/15.3.rel2/arm-gnu-toolchain-15.3.rel2-darwin-arm64-arm-none-eabi.tar.xz | 一次 | 実行（取得，SHA-256照合，`--version`） |
| T11 | ST「STM32F446RE」製品ページ | https://www.st.com/en/microcontrollers-microprocessors/stm32f446re.html | 一次 | 本文 |
| T12 | ST「NUCLEO-F446RE」製品ページ | https://www.st.com/en/evaluation-tools/nucleo-f446re.html | 一次 | 本文（価格の記載なし） |
| T13 | NXP「S32K1」製品ページ | https://www.nxp.com/products/S32K1 | 一次 | 本文 |
| T14 | NXP「S32K144EVB」製品ページ | https://www.nxp.com/design/design-center/development-boards-and-designs/S32K144EVB | 一次 | 本文 |
| T15 | crates.io API（`embassy-stm32` 0.6.0，`stm32f4xx-hal` 0.23.0，`s32k144*`，`tms570`，`aurix`，`tricore`，`cyt2*` の検索） | https://crates.io/api/v1/crates | 一次 | 実行 |
| T16 | The rustc book「armebv7r-none-eabi」 | https://doc.rust-lang.org/stable/rustc/platform-support/armebv7r-none-eabi.html | 一次 | 検索要約 |
| T17 | TI「LAUNCHXL2-570LC43」 | https://www.ti.com/tool/LAUNCHXL2-570LC43 | 一次 | 本文（価格の記載なし） |
| T18 | TI「TMS570LC4357」製品ページ | https://www.ti.com/product/TMS570LC4357 | 一次 | 検索要約 |
| T19 | DigiKey「KITA2GTC375LITETOBO1」（英国ほか地域サイト） | https://www.digikey.co.uk/en/products/detail/infineon-technologies/KITA2GTC375LITETOBO1/13909893 | 二次（販売店） | 検索要約 |
| T20 | DigiKey「NUCLEO-F446RE」，Future Electronics「NUCLEO-F446RE」 | https://www.digikey.com/en/products/detail/stmicroelectronics/NUCLEO-F446RE/5347712 ，https://www.futureelectronics.com/p/development-tools--microcontroller-microprocessor--32-bit-eval-board/nucleo-f446re-stmicroelectronics-5064999 | 二次（販売店） | 検索要約 |

規格（ISO 26262等）の原文は参照・転載していない．

## 変更履歴

- 2026-12-07: 初版（提案）．
- 2026-12-07: レビュー指摘への対応．Ferroceneの `core` サブセット（E03-02 PRC-03）に触れた3行に主語を明示し，主張検査の例外マーカーを付けた．未確認事項に版によるターゲット名の違い（26.02.0の `thumbv7em-m4-none-eabihf`）を追加した．
