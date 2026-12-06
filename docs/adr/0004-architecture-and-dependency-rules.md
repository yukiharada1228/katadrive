# ADR-0004: アーキテクチャ概要と依存規則

## ステータス

提案

- 日付: 2026-12-07
- Issue: E04-01（#50）
- 要求ID: ARCH-01，ARCH-02，CORE-04（関連: CORE-01，ABS-01，NG-01，NG-02，NG-04）

## 文脈

- 事実: 仕様書v0.2§3は，実行時データフローの図（RTE/RTOS/HAL → Input adapter → Application shell ⇄ Typed functional domain → Output adapter → RTE/RTOS/HAL，Host test/simulator → Application shell，Verification tools ⇢ domain）を示し，ソース依存を adapter → application → domain とすること，domainがadapter/platformを参照しないこと，出力Portの契約をapplication側が所有すること，Composition rootだけが具体実装を接続すること，ドメインからOS時刻・乱数・通信・ログを直接参照しないこと，物理制約（周期・単位・精度）を明示的な入力や仕様にすること，ホスト向けのグラフ・CLI・生成器をターゲットの依存グラフから完全に分離することを定める．
- 事実: §4はARCH-01（ドメインにRTE/HAL/RTOS依存を含めない．CIで禁止依存を検査），ARCH-02（入出力変換と副作用の実行責任をshell/adapterに置く），CORE-04（時刻・入力・設定を明示し，同一入力で同一判断を返す．コアのI/O禁止を依存検査とレビューで確認），CORE-01（コアはno_std，allocator不要）を定める．
- 事実: [ADR-0002](0002-differentiation-and-reuse.md)（E02-05）は，`crates/domain-core`・`crates/workflow`・`crates/ports`・汎用FFIフレームワークを作らず（F-01，F-03，F-06，F-29），ドメインコードと出力契約（通常の `trait`）を例題側のコードとして書くと決めた．HALはembedded-hal（F-07），MCU上の実行基盤はEmbassyまたはRTIC（F-08）を再利用し，具体実装の接続はComposition rootで手で書く（F-41，汎用DIコンテナは作らない）．候補機能42件の判断は [`build-reuse-integrate.md`](../research/build-reuse-integrate.md) §2にある．
- 事実: 照明例題の要求仕様 [`lighting.md`](../requirements/lighting.md)（E06-01）§3は，照明制御（純粋な判断関数．I/O・時刻の取得・待ち時間を持たない），入力受信，期限監視，アクチュエータ駆動，言語間境界（C ABI）の5つのコンテキストを置き，§7.4で期限監視を照明制御から直接呼ばず，照明制御を呼び出す組立て部分が判断の後に期限監視へ情報を渡すと定める．
- 事実: [ADR-0006](0006-toolchain-and-target.md)（E04-03）は，Rust 1.97.1（`rust-toolchain.toml`），評価用ターゲット `thumbv7em-none-eabihf`（STM32F446RE）を選定した．
- 事実: 採用ゲートAG-02（[`adoption-gates.md`](../adoption/adoption-gates.md) §4.2）は，RustのenumやResultをCへ直接公開しないこと（AG-02-M9）と，境界でpanic/unwindを越えないこと（AG-02-M8）を求める．
- 事実（机上実験，2026-12-07．下記「確認の記録」）: `cargo metadata` の `packages[].metadata` と `dependencies[]` を読む約70行のPythonスクリプト（リポジトリ外）で，本ADRの規則のうちDR-00〜DR-05，DR-07，DR-08の一部を検査でき，負例4件（ドメインがembedded-hal相当に依存，ドメインがOS時刻を読む，applicationがadapterとホストツールに依存，条件付きの `no_std`）をすべて検出した．
- 推測: 規則を「層の責務の説明」だけで書くと，E09-03で検査を実装するときに解釈が分かれる．crate名・パス・feature・ソース上の語句の条件として書けば，既存ツール（`cargo metadata`，`cargo tree`，grep，Clippyの `disallowed_*` 設定）で検査できる見込みである．Clippyの `disallowed_methods` 等をcrateごとの設定で使えるかは本ADRでは試していない（未確認）．
- 未確認: crate名と分割（E04-02），検査の実装と例外申請の手順（E09-03），コンテキストの最終定義（E07-01），C ABIの契約（E16-01）は未決である．本ADRはこれらを前提にせず，層の識別方法を規則の中で定める．

## 決定

アーキテクチャの説明と図は [`docs/architecture/overview.md`](../architecture/overview.md) に置く．本ADRは，そこで説明する構造を検査可能な規則として固定する．

### 1. 層と依存方向

論理的な層を次の6つとする．

| 層 | 識別子（`layer`） | 責務 | 置くもの（照明例題） |
|---|---|---|---|
| ドメイン | `domain` | 状態とイベント（と明示された設定）から判断を返す純粋な関数と，その型・不変条件 | 照明制御の判断関数，状態・イベント・判断・輝度等の型 |
| アプリケーション | `application` | ドメインを呼び，判断を出力Port（applicationが所有する `trait`）へ渡す手順．時刻を引数で受ける純粋な補助ロジック | 1イベントの処理手順，出力Port，期限監視のロジック（時刻は引数） |
| アダプタ | `adapter` | 外部の表現とドメインの型の変換，副作用の実行，出力Portの実装，時刻源 | 入力受信，アクチュエータ駆動，時刻源，C ABI境界，C shim，ホストのシナリオ再生器 |
| Composition root | `composition` | 具体的なアダプタを選んでapplicationへ接続する．実行単位（`main`，staticlib，Runnable）の入口 | ホスト実行の `main`，MCUのエントリ，C向け静的ライブラリの入口 |
| ホストツール | `host-tool` | ソースや成果物をデータとして読む開発支援ツール．ターゲットにリンクされない | `tools/graph`・`impact`・`generate`・`cli`・`trace`・`verify` |
| テスト支援 | `test-support` | テスト・検証専用のcrate（mock RTE，テスト用データの読み込み等） | 自作mock RTE（L1），ゴールデン入力列の読み込み |

ソース依存（Cargoの `[dependencies]`）として許すのは次の向きだけとする．

```text
composition ──▶ adapter ──▶ application ──▶ domain
     │              └──────────────────────▶ domain
     └──────────────────────▶ application / domain
host-tool    ──▶ （ターゲット側のcrateへのCargo依存を持たない．ソースはファイルとして読む）
test-support ──▶ domain / application / adapter（dev-dependencyとしてのみ使われる）
```

実行時データフローはこれと一致しない（出力はapplicationからadapterへ流れるが，ソース依存はadapterからapplicationへ向く）．両者の図は `overview.md` §3，§4にある．

### 2. 層の識別方法

規則を機械的に検査するため，ワークスペースの各crateは `Cargo.toml` に次を宣言する．

```toml
[package.metadata.katadrive]
layer = "domain"      # domain | application | adapter | composition | host-tool | test-support
target = "any"        # any | host | mcu
```

- `domain` と `application` は `target = "any"`（ホストとターゲットの両方でビルドする）とする．
- パスの規約（暫定．最終決定はE04-02）: ホストツールは `tools/` 配下，例題のcrateは `examples/<例題名>/` 配下に置く．パスと `layer` の宣言が食い違う場合は宣言を正とし，検査で警告する．
- 宣言方式そのものをE04-02がcrate名の接頭辞・パス規約に置き換える場合は，本ADRの規則の「対象」を読み替える．規則の内容（下の表）は変えない．

### 3. 禁止依存の規則（検査可能な形）

「依存」はCargoの `dependencies`（`kind` がnull．`optional = true` を含む．featureの組合せによらず宣言されたもの全て）と `build-dependencies` を指す．`dev-dependencies` は別に扱う（DR-09）．検査の実装はE09-03が行う．下表の「検査手段」は実装の候補であり，DR-00〜DR-05，DR-07，DR-08の一部は机上実験で検出できることを確かめた（「確認の記録」）．

| ID | 対象 | 規則（違反の条件） | 検査手段（候補） | 根拠 |
|---|---|---|---|---|
| DR-00 | 全crate | `package.metadata.katadrive.layer` が無い，または §2の値以外．`domain`・`application` の `target` が `any` 以外 | `cargo metadata --no-deps` の `packages[].metadata` | 本ADR §2 |
| DR-01 | `domain` | 依存先が「`domain` 層のcrate」と「許可リスト」の和集合に含まれない．許可リストの初期値は空（heaplessはAG-03とE04-02で採否を決めてから追加する．F-02） | `cargo metadata --no-deps` の `dependencies[]` | ARCH-01，CORE-01，ADR-0002 F-01・F-02 |
| DR-02 | `application` | 依存先が「`domain`・`application` 層のcrate」と許可リストの和集合に含まれない（adapter・composition・host-tool・外部の実行基盤への依存は違反） | 同上 | ARCH-01，ARCH-02，仕様書§3 |
| DR-03 | `domain`・`application` | 依存（推移的な依存を含む）のパッケージ名が次のglobに一致する: `embedded-hal*`，`embassy-*`，`rtic*`，`cortex-m*`，`stm32*`，`*-pac`，`*-hal`，`critical-section`，`defmt*`，`log`，`tracing*`，`rand*`，`getrandom`，`chrono`，`time`，`libc`，`autosar-data*`，`tokio*`．DR-01・DR-02の許可リストに入れたcrateの推移的依存にも適用する | 直接依存は `cargo metadata --no-deps`，推移的依存は `cargo tree -p <crate> -e normal,build --prefix none` | ARCH-01（HAL・RTOS・RTE），CORE-04（時刻・乱数・ログ） |
| DR-04 | `domain`・`application` | (a) ライブラリのルート（`src/lib.rs`）に無条件の `#![no_std]` がない（`cfg_attr` による条件付きは違反），(b) `#![forbid(unsafe_code)]` がない，(c) `[features]` に `std` または `alloc` がある，(d) ビルドスクリプト（`build.rs`）がある，(e) `bin` ターゲットがある | ソースの先頭行の照合，`cargo metadata` の `features` と `targets[].kind` | CORE-01，CORE-04 |
| DR-05 | `domain`・`application` | `src/` 配下の `.rs` に次の語句がある（行コメントを除く）: `std::`，`alloc::`，`extern crate std`／`alloc`，`unsafe`，`static mut`，`thread_local!`，`Atomic[A-Z]…`，`UnsafeCell`，`print!`／`println!`／`eprint!`／`eprintln!`／`dbg!`，`extern "C"`，`no_mangle`，`Rte_…`，`log::`／`defmt::`／`tracing::`，`Instant`，`SystemTime`．ユニットテストは `src/` に置かず `tests/` に置く（これにより `#[cfg(test)]` の除外を要しない） | 正規表現による照合．補助としてClippyの `disallowed_methods`・`disallowed_types`・`disallowed_macros`（crateごとの設定の可否は未確認） | CORE-04（時刻・I/O・大域状態の排除），ARCH-01，AG-02-M8・M9（FFIを内側の層に置かない） |
| DR-06 | `adapter` | (a) `composition` または `host-tool` 層のcrateに依存する，(b) `target = "mcu"` のcrateが `target = "host"` のcrateに依存する | `cargo metadata --no-deps` | 仕様書§3（ホストとターゲットの分離） |
| DR-07 | 全crate | `composition` 層のcrateに依存する（Composition rootは依存グラフの末端に置く） | 同上 | 仕様書§3（Composition rootのみ具体実装を接続） |
| DR-08 | `host-tool` 以外の全crate | (a) `host-tool` 層のcrateに依存する（`dev-dependencies` を含む），(b) `target = "mcu"` の `composition` について，`cargo tree --target thumbv7em-none-eabihf -e normal,build` の結果に `host-tool` 層のcrateまたは `tools/` 配下のパッケージが現れる | `cargo metadata`，`cargo tree` | 仕様書§3（ホスト向けツールをターゲットの依存グラフから完全に分離） |
| DR-09 | `domain`・`application` | `dev-dependencies` に `adapter`・`composition`・`host-tool` 層のcrateがある（内側の層は単独でテストする．proptest等のホスト用テストcrateと `test-support` は可） | `cargo metadata --no-deps` | ARCH-01（テスト経由の逆依存を作らない） |
| DR-10 | Cのソース | (a) `#include "Rte_` またはRTE APIの呼出し（`Rte_[A-Z]\w*\s*\(`）が，C shim用のディレクトリ（`layer = "adapter"` のcrateの配下の `c/shim/`．パスは暫定でE18系が確定）以外にある，(b) KataDriveの公開Cヘッダ（`include/*.h`）が `<stdint.h>`，`<stddef.h>`，`<stdbool.h>` 以外をincludeする | grep | ARCH-01，ARCH-02，AG-02 |

規則の運用:

- 規則は許可リスト方式（DR-01，DR-02）を正とし，DR-03の禁止リストは見落としを早く示すための補助とする．許可リストへの追加は，採用ゲートAG-03（ライセンス）を通したうえでPRで理由を書く．
- 例外は個別の宣言（対象crate・規則ID・理由・期限・担当Issue）で行い，規則全体の無効化はしない．例外の記録形式と申請手順はE09-03で定める．
- `#[cfg(kani)]` で囲んだKaniのハーネスは `domain` の `src/` に置いてよい．`kani::` はDR-05の語句に含めない．

### 4. ドメインから参照しないもの（CORE-04）

ドメイン（とapplication）は，次のものを直接参照しない．必要な値はイベント・引数・設定値として外から受け取る．

| 参照しないもの | 代わりに受け取る形 | 対応する規則 |
|---|---|---|
| OS・ハードウェアの時刻（`Instant`，`SystemTime`，タイマ，RTOSのtick） | 時刻は引数（例: `now_ms`）または期限切れのイベントとして渡す．照明例題のドメインは時刻を受け取らず，期限切れはINPUT_TIMEOUT・ACK_TIMEOUTのイベントとして受ける（`lighting.md` §5.4） | DR-03，DR-05 |
| 乱数 | 必要になった場合は値（seed等）を入力にする．照明例題では使わない | DR-03 |
| 通信・I/O（バス，ファイル，標準入出力，RTE API，HAL） | 入力アダプタがイベントへ変換して渡す．出力はapplicationが所有するPort経由でアダプタが実行する | DR-01〜DR-05，DR-10 |
| ログ | 判断に理由コードを含めて返し，記録はアダプタが行う | DR-03，DR-05 |
| 大域的な可変状態（`static mut`，原子変数，`thread_local!`） | 状態は引数で受け，次状態を返す | DR-05 |
| RTE・HAL・RTOSの型やAPI | 例題が定めた値型（輝度，照度，指令ID等） | DR-01〜DR-03 |

### 5. 物理制約（周期・単位・精度）の扱い

- **単位**: ドメインの値の単位は要求仕様（`lighting.md` §5.2）で定め，型名・フィールド名・文書のいずれかに明示する．生の値（ADCのカウント，バスの符号化）から仕様の単位への変換と，その丸め・範囲の扱いは入力アダプタの責務とし，変換規則を仕様に書く．
- **精度**: 照明例題のドメインは整数演算だけを使う（`lighting.md` §5.2）．浮動小数点をドメインに導入する場合は，丸め規則と，ホストとターゲットで同じ判断を返す条件（LGT-006）をADRに書いてからにする．
- **周期**: ドメインは呼出し周期を前提にしない．周期・deadline・期限値は設定または入力として与え，呼出し周期はComposition rootと統合契約（RT-03，E16系・E18系）に記録する．期限値（`lighting.md` §5.4）は期限監視のロジックへ設定値として渡す．
- **時刻**: 時刻は単調増加の整数（ms）として外から与える．時刻の取得（OSのクロック，MCUのタイマ，ホストの仮想時計）はアダプタの責務とし，仮想時計による再生（SIM-01，E15-01）はアダプタの差し替えで行う．

### 6. 既存技術の配置（ADR-0002の再利用・接続の判断）

ADR-0002で再利用・接続と判断した既存技術を，次の層に置く．自作の機能も併せて示す．詳細は `overview.md` §6．

| 判断 | 機能（ID） | 層 | 補足 |
|---|---|---|---|
| 再利用 | heapless（F-02） | `domain`／`application`の許可リスト候補 | 必要になった場合のみ．DR-01の許可リストへの追加はAG-03を通してから |
| 再利用 | statig，smlang（F-04） | 配置しない | ベースラインDとしてのみ使い，KataDriveの依存にしない |
| 再利用 | embedded-hal 1.0（F-07） | `adapter`（`target = "mcu"`） | ドメイン・applicationからは参照しない（DR-03） |
| 再利用 | Embassy／RTIC＋チップ別HAL（F-08） | `adapter`・`composition`（`target = "mcu"`） | 実行器・割り込み・時刻源はアダプタ側 |
| 再利用 | tree-sitter-rust，ra_ap_syntax，SCIP等（F-09） | `host-tool` | ドメインのソースはファイルとして読む |
| 再利用 | StrictDoc／Sphinx-Needs（F-17，F-20） | `host-tool` の外部ツール | 要求文書とリンク記法．ターゲットのビルドに入らない |
| 再利用 | cbindgen（F-18） | ホストのビルド補助（C ABI境界の `adapter` 用） | 使う場合はCLIとして呼ぶ．`build-dependencies` に入れる場合も `target = "mcu"` の依存グラフに残らないことをDR-08で検査 |
| 再利用 | autosar-data（F-33） | `host-tool` | 必要時のみ（E18-06，E27-02の後） |
| 再利用 | Clippy（F-37），rustc（F-38） | 検証・ツールチェーン | DR-05の補助（`disallowed_*`） |
| 接続 | cargo-semver-checks（F-12），StrictDoc等のsuspect（F-15），ReqIF・商用ALM（F-21），LOBSTER形式（F-22），cargo test／cargo-nextest（F-23，F-26），Kani（F-35） | `host-tool` から呼ぶ外部ツール | Kaniのハーネスは `domain` の `#[cfg(kani)]` に置いてよい（§3） |
| 接続 | ベンダーRTE生成コード・仮想ECU（F-32） | システムの外部（C shimの向こう側） | 入手はE03-03 |
| 自作 | 遷移抽出・グラフIR・影響伝播・生成・来歴・CLI（F-10，F-11，F-13，F-16，F-24，F-25） | `host-tool` | ターゲットの依存グラフに入らない（DR-08） |
| 自作 | シナリオ再生（F-27） | `adapter`（`target = "host"`）＋ホストの `composition` | 仮想時計は時刻源アダプタ |
| 自作 | 例題のC ABI境界（F-28） | `adapter` | `extern "C"`・`unsafe` はこの層に閉じる（DR-05） |
| 自作 | C shim（F-31） | `adapter`（Cのソース） | RTE APIの呼出しはここだけ（DR-10） |
| 自作 | mock RTE（F-31，L1） | `test-support` | L1の結果をAUTOSAR互換と呼ばない |

### 7. 仕様書§3との差分

| 項目 | 仕様書§3 | 本ADR | 理由 |
|---|---|---|---|
| 構成案の `crates/domain-core`・`workflow`・`ports`・`ffi` | crateとして列挙 | 作らない．ドメインとPortは例題のcrateに置き，`layer` の宣言で層を識別する | ADR-0002（F-01，F-03，F-06，F-29） |
| 図にない要素: 期限監視・時刻源 | 記載なし | 期限監視のロジックは `application`（時刻は引数），時刻源は `adapter` | `lighting.md` §3・§7.4がドメイン外のコンテキストとして定め，§3の「時刻を明示的な入力にする」を満たすため |
| 図にない要素: ホストツール | 本文で「ターゲットの依存グラフから完全に分離」とのみ記載 | 実行時データフローの外に置き，ソースをファイルとして読む `host-tool` 層とする（DR-08） | 図は実行時データフローであり，開発時のツールを描いていないため．矛盾ではなく追記 |
| Host test/simulator の接続先 | Application shellへ | ホストの入力・時刻源・出力アダプタを差し替えてapplicationを駆動する（シナリオ再生器はアダプタ） | 仕様書の図の矢印（T → U）と同じ向き．実装の置き場所を明示しただけで矛盾しない |
| Verification tools ⇢ domain | 破線（検査対象） | 同じ．Kaniのハーネスは `#[cfg(kani)]` でドメインに置いてよい | — |
| RTE/RTOS/HALとの接続 | Input/Output adapterが直接接する | C ABI境界とC shimをアダプタの一種として置く（AUTOSAR Classicとの統合時） | 仕様書§6（C shim方式）を図に反映 |

上記以外（ソース依存の向き，出力Portの所有者，Composition rootの役割，ドメインから参照しないもの，物理制約の扱い）は仕様書§3と同じである．

### 8. 検討して却下・保留した選択肢

| 選択肢 | 判断 | 理由 |
|---|---|---|
| 規則を禁止リスト（denylist）だけで書く | 却下 | 新しいcrateの追加を見落とす．許可リスト（DR-01，DR-02）を正とした |
| 層をcrate名の接頭辞（例: `*-domain`）だけで識別する | 保留（E04-02） | crate名はE04-02の範囲．宣言（`package.metadata`）なら名前の決定に依存しない．E04-02が接頭辞を選んでも規則の内容は変わらない |
| 層を減らす: `domain` と `application` を1つのcrateにまとめ，モジュール（例: `app`）で分ける | 保留（選択肢として残す） | 照明例題の規模では層が過剰になる恐れがある（Issueのリスク）．まとめた場合，DR-01〜DR-05は両者に同じく適用できるが，「ドメインがPortを呼ばない」ことをcrate境界で強制できなくなり，モジュール単位の語句照合（例: ドメインのモジュールに `crate::app` が現れない）に弱まる．E04-02またはE07-05で，分割による記述・ビルドの手間が問題になった場合に採る |
| 層を減らす: applicationをComposition rootへ吸収する | 却下 | Composition rootはターゲットごとに複数できるため，イベント処理の手順が重複し，ホストとターゲットで判断の手順が分かれる（LGT-006の比較が弱まる） |
| 期限監視をドメインに置く | 却下 | 照明例題の要求仕様が照明制御の外のコンテキストとし（`lighting.md` §3），照明制御に時刻の概念を入れないため |
| 汎用のPort crate・DIコンテナで接続する | 却下 | ADR-0002（F-06，F-41），NG-04 |
| Clippyの `disallowed_*` だけで語句を検査する | 保留（E09-03） | 既存ツールを優先する方針（E09-03のScope）に合うが，crateごとに設定を分けられるかを確かめていない．正規表現の照合で足りることは机上実験で確かめた |

## 影響

- 良い影響: 層の境界がcrateの依存と語句の条件になるため，E09-03で既存ツール（`cargo metadata`，`cargo tree`，grep）だけで検査を作れる見込みがある．ドメインのテスト・形式検証（Kani）・C ABIとの差分テストが，時刻やI/Oの差し替えなしに書ける．
- 悪い影響・リスク: 語句の照合（DR-05）は文脈を理解せず，偽陽性（文字列リテラル中の `std::` 等）と偽陰性（マクロ展開後の参照，別名による `use`）があり得る．推移的依存の検査（DR-03）は許可リストのcrateの版更新で変わり得る．`layer` の宣言を誤ると検査が意味を失うため，宣言の変更はレビュー対象とする．照明例題の規模では6層は過剰である可能性があり，層を減らす選択肢（§8）を残した．
- 後続Issueへの影響: E04-02（crate分割と名前．§2の宣言方式またはその置き換え），E04-06（ホストツールの内部構成．`host-tool` 層の中の構造は本ADRの範囲外），E07-01（コンテキストと層の対応の確定．本ADRは `lighting.md` §3を前提にした），E09-03（DR-00〜DR-10の検査の実装と例外手続き），E10-01（`target = "mcu"` でのno_std・allocなしビルド），E15-01（シナリオ再生器はアダプタとして置く），E16-01（C ABI境界は `adapter`），E18系（C shimのパスとDR-10）．
- 見直しの条件: (a) E09-03で規則の検査に既存ツールでは足りず独自の解析器が必要になった場合（E09-03のNon-goalに反するため規則を緩めるか書き換える），(b) E04-02またはE07-05で層を減らす選択肢を採る場合，(c) 例外の申請が特定の規則に集中した場合．見直しは新しいADRで行い，本ADRを置換にする．

## 仮定

| 仮定 | 確認方法 | 担当Issue |
|---|---|---|
| `package.metadata.katadrive` の宣言がcrate分割の方式と両立する | crate構成ADRで宣言方式を採るか，名前・パス規約へ読み替える | E04-02 |
| DR-03の禁止リストはDR-01・DR-02の許可リストの補助で足りる（禁止リストの網羅性に依存しない） | 許可リストの検査を先に実装し，禁止リストは警告の説明に使う | E09-03 |
| Clippyの `disallowed_methods` 等をcrateごとに設定でき，DR-05の一部を置き換えられる | E09-03で試す | E09-03 |
| 照明例題の期限監視のロジックは時刻を引数で受ければI/Oなしで書ける | ベースライン実装とシナリオ再生で確認 | E05-03，E15-01 |
| C shimのパス（`c/shim/`）と公開ヘッダのパス（`include/`）は暫定でよい | C ABI契約とRTE統合の作業で確定 | E16-01，E16-02，E18系 |

## 確認の記録

### 机上実験: 規則の検査可能性（2026-12-07）

目的: 本ADRの規則が既存ツールの出力だけで機械的に検査できるかを確かめる．検査の実装はE09-03の範囲のため，作業はリポジトリ外の作業領域で行い，スクリプトとコードは本リポジトリに含めない（スクリプトの内容はPR本文に記録する）．

環境: macOS（aarch64），cargo 1.97.1（c980f4866 2026-06-30），Python 3.14.2．

入力: 6パッケージの仮のワークスペース（`demo-decision`（`domain`），`demo-shell`（`application`．出力Portの `trait` を持つ），`demo-adapter-host`（`adapter`，`host`），`demo-app-host`（`composition`，`host`），`kd-graph`（`host-tool`），パッケージ名だけを `embedded-hal` とした空のcrate（本物のembedded-halではない））．検査スクリプト `check_layers.py`（SHA-256 `59e8984feebc99edf1d7ca124cbf415a2377e67bfd532a760611a78ebb1bff89`）は `cargo metadata --format-version 1 --no-deps --offline` の出力とソースの照合でDR-00〜DR-05，DR-07，DR-08(a)を検査する（DR-03は直接依存のみ，DR-08(a)は `dev-dependencies` を除く）．空のcrateには検査用の値 `layer = "external-stub"` を宣言した（§2の値ではない）．

| ケース | 変更 | 結果 |
|---|---|---|
| 正例 | なし | 違反0件，終了コード0．`cargo +1.97.1 build -p demo-decision -p demo-shell --target thumbv7em-none-eabihf` も成功 |
| 負例N1 | `domain` に `embedded-hal` への依存を追加 | DR-01，DR-03の2件，終了コード1 |
| 負例N2 | `domain` に `extern crate std; std::time::Instant::now()` を追加 | DR-05の3件（`std::`，`extern crate std`，`Instant`），終了コード1．同じ変更で `thumbv7em-none-eabihf` 向けビルドも `can't find crate for std` で失敗 |
| 負例N3 | `application` に `adapter` と `host-tool` のcrateへの依存を追加 | DR-02の2件，DR-08の1件，終了コード1 |
| 負例N4 | `application` の `#![no_std]` を `#![cfg_attr(not(feature = "std"), no_std)]` に変更 | DR-04の1件，終了コード1 |

各負例の後に変更を戻し，違反0件に戻ることを確かめた．

制限: DR-03の推移的依存，DR-06，DR-08(b)，DR-09，DR-10は試していない．外部のcrateを取得しない（`--offline`）条件で行った．語句照合の偽陽性・偽陰性は評価していない．

## 参考

- 仕様書 `docs/katadrive_agent_spec_v0.2.md` §3，§4（ARCH-01，ARCH-02，CORE-01，CORE-04，RT-03），§5，§6
- [`docs/architecture/overview.md`](../architecture/overview.md)（本ADRの説明と図）
- [ADR-0002](0002-differentiation-and-reuse.md)，[`docs/research/build-reuse-integrate.md`](../research/build-reuse-integrate.md) §2
- [ADR-0006](0006-toolchain-and-target.md)
- [`docs/requirements/lighting.md`](../requirements/lighting.md) §3，§5，§7
- [`docs/adoption/adoption-gates.md`](../adoption/adoption-gates.md) §4.2（AG-02），§4.3（AG-03）
- embedded-hal — https://github.com/rust-embedded/embedded-hal （確認日: 2026-12-07．本ADRでは名前とADR-0002の判断を参照しただけで，新たに内容を確認していない）
- Cargo `metadata` コマンドの出力形式は，ローカルのcargo 1.97.1の実行結果で確認した（確認日: 2026-12-07）
