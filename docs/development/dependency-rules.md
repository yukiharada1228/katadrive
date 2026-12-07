# 禁止依存の検査（依存規則のCI）

状態: 初版（2026-12-07）．Issue: E09-03（#80）．要求ID: `ARCH-01`，`CORE-04`，`CORE-01`．

本書は，[ADR-0004](../adr/0004-architecture-and-dependency-rules.md)（依存規則DR-00〜DR-10），[ADR-0005](../adr/0005-workspace-and-abstraction-gate.md) §5（ホストツールとターゲットの分離HS-1〜HS-5）・§8.8（抽象化導入ゲートの検知GT-*），[ADR-0007](../adr/0007-engineering-toolchain-architecture.md) §4（HO-1，HO-3，HO-5）を機械的に検査する仕組みと，検査できない範囲，例外の申請手順を定める．規則そのものの内容と理由は各ADRが正であり，本書は検査の実装と運用だけを扱う．

## 1. 概要

| 項目 | 内容 |
|---|---|
| 検査スクリプト | [`scripts/deps/check_deps.py`](../../scripts/deps/check_deps.py)（Python 3.11以降の標準ライブラリだけを使う） |
| 使う既存ツール | `cargo metadata`，`cargo tree`（Cargo付属），正規表現によるソースの照合，Clippyの `disallowed_*` 設定（§6） |
| 許可リスト | [`dependency-allowlist.toml`](dependency-allowlist.toml)（DR-01・DR-02．初期値は空） |
| 例外の記録 | [`dependency-exceptions.toml`](dependency-exceptions.toml)（§7．2026-12-07時点で0件） |
| 自己テスト | [`scripts/deps/tests/test_check_deps.py`](../../scripts/deps/tests/test_check_deps.py)（負例16件・正例1件を含む26件．§8） |
| CI | `.github/workflows/ci-deps.yml`（検査名 `deps`），`.github/workflows/ci-deps-selftest.yml`（検査名 `deps-selftest`）．どちらも `ci.yml` を呼び，`scripts/ci/check.sh <検査名>` を実行する（[`reproduce.md`](reproduce.md) §2，§3） |

独自の静的解析器は作らない（E09-03のNon-goals）．型や名前の解決を要する検査はコンパイラ（`no_std` のビルド）とClippyに任せ，残りは依存グラフとソースの文字列の照合で行う．

## 2. 実行方法

```sh
scripts/ci/check.sh deps            # CIと同じコマンド: python3 scripts/deps/check_deps.py
scripts/ci/check.sh deps-selftest   # 負例の自己テスト: python3 -m unittest discover -s scripts/deps/tests -v
python3 scripts/deps/check_deps.py --json target/deps.json   # 結果をJSONでも保存する
```

- 出力は1件1行で，`ERROR <規則ID> <crate>: <内容> [<パス:行>]`，`WARNING …`，`EXCEPTED …`（例外で許した違反）の形である．最後に件数と違反した規則IDの一覧を出す．
- 終了コード: `0` 違反なし，`1` 違反（`ERROR`）または許可リスト・例外の記録の誤り，`2` `cargo` がメタデータまたは依存木を出せなかった（`not_run`．`Cargo.lock` が `Cargo.toml` と食い違う場合を含む）．`check.sh` は0以外をすべて `failed` と報告するため，どの場合もCIは失敗する．
- `cargo` には `--locked` を付ける．依存を追加するPRは `Cargo.lock` も更新する必要があり，更新していなければ終了コード2で失敗する．自己テストは一時コピーで `Cargo.lock` を更新するため `--no-locked` を使う．
- `WARNING` は失敗にしない．GT-*（抽象化導入ゲートの検知）はゲートの記録の有無をレビュー担当に確かめさせるためのもので，検知そのものは違反ではない（ADR-0005 §8.8）．

## 3. 層と対象の識別

- 層は各crateの `Cargo.toml` の `[package.metadata.katadrive]` の `layer`・`target` で識別する（ADR-0004 §2）．検査の対象はワークスペースのメンバー（`cargo metadata --no-deps` の `workspace_members`）である．`benchmarks/`（独立したワークスペース）と `spikes/` は対象外とする．
- 「ホストツール」は `layer = "host-tool"` のcrateと `tools/` 配下のパッケージの和集合とする（宣言の誤りに備える．ADR-0005 §5）．「ターゲット側」は `domain`・`application`・`adapter`・`composition` の層，「内側の層」は `domain`・`application` を指す．
- 依存の種別は `cargo metadata` の `dependencies[].kind`（null＝通常，`build`，`dev`）で判定し，`optional` の依存も含める（featureの組合せによらず宣言された依存すべて）．

E09-03の受入条件の語とcrateの対応はADR-0005 §4のとおりである: 「domain-core」＝`kd-lighting-domain`，「platform crate」＝`kd-lighting-host`（作成後は `kd-lighting-mcu`，`kd-lighting-ffi` も．いずれも `composition`），「ホストツールcrate」＝`kd-graph`・`kd-impact`・`kd-harness`．

## 4. 検査の一覧

重大度が `ERROR` の規則はCIを失敗させる．「例外」は§7の例外記録で個別に許せるかを示す．

| ID | 対象 | 違反の条件（実装） | 手段 | 重大度 | 例外 |
|---|---|---|---|---|---|
| DR-00 | 全メンバー | `layer`・`target` が無いか値域外．内側の層の `target` が `any` 以外 | `cargo metadata --no-deps` | ERROR | 不可 |
| DR-01 | `domain` | 通常・build依存の先が `domain` 層のcrateでも許可リストのcrateでもない | 同上 | ERROR | 可 |
| DR-02 | `application` | 通常・build依存の先が内側の層のcrateでも許可リストのcrateでもない | 同上 | ERROR | 可 |
| DR-03 | 内側の層 | 直接または推移的な通常・build依存のパッケージ名がADR-0004 DR-03のglob（`embedded-hal*`，`embassy-*`，`rtic*`，`cortex-m*`，`stm32*`，`*-pac`，`*-hal`，`critical-section`，`defmt*`，`log`，`tracing*`，`rand*`，`getrandom`，`chrono`，`time`，`libc`，`autosar-data*`，`tokio*`）に一致する | `cargo metadata`，`cargo tree -p <crate> --target all -e normal,build` | ERROR | 可 |
| DR-04 | 内側の層 | (a) ライブラリのルートに無条件の `#![no_std]` が無い（`cfg_attr` による条件付きを含む），(b) `#![forbid(unsafe_code)]` が無い，(c) feature `std`・`alloc` がある，(d) `build.rs` がある，(e) `bin` ターゲットがある．ライブラリターゲットが無い場合も違反 | ソースの照合，`cargo metadata` の `features`・`targets[].kind` | ERROR | 可 |
| DR-05 | 内側の層の `src/**/*.rs` | コメントを除いた行に `std::`，`alloc::`，`extern crate std/alloc`，`unsafe`（語として．`unsafe_code` は除く），`static mut`，`thread_local!`，`Atomic[A-Z]…`，`UnsafeCell`，`print!`・`println!`・`eprint!`・`eprintln!`・`dbg!`，`extern "C"`，`no_mangle`，`Rte_…`，`log::`・`defmt::`・`tracing::`，`Instant`，`SystemTime`，`#[cfg(test)]` がある | 正規表現 | ERROR | 可 |
| DR-06 | `adapter` | (a) `composition`・ホストツールへの通常・build依存，(b) `target = "mcu"` のcrateが `target = "host"` のcrateに依存 | `cargo metadata --no-deps` | ERROR | 可 |
| DR-07 | 全メンバー | `composition` 層のcrateへの通常・build依存 | 同上 | ERROR | 可 |
| HS-1（DR-08(a)） | ホストツール以外の全メンバー | ホストツールへの依存（通常・build・devのすべて） | 同上 | ERROR | 不可 |
| HS-2（HO-3） | ホストツール | ターゲット側のcrateへの依存（全種別） | 同上 | ERROR | 不可 |
| HS-3（DR-08(b)） | `target` が `any`・`mcu` のターゲット側のcrate | `thumbv7em-none-eabihf` 向けに解決した通常・build依存の木にホストツールが現れる | `cargo tree -p <crate> --target thumbv7em-none-eabihf -e normal,build` | ERROR | 不可 |
| HS-4 | 同上 | 同じ依存木で feature `std` または `alloc` が有効になっている（E10-01のNS-4と同じ条件．§4.1） | `cargo tree -p <crate> --target thumbv7em-none-eabihf -e normal,build,features` | ERROR | 不可 |
| HS-5 | `.github/workflows/`，`scripts/`，`tools/`，`examples/` の `*.yml`・`*.yaml`・`*.sh`・`*.mk`・`Makefile` | 同じ行に `--workspace` と `thumbv` がある（`--workspace` と `--target` だけの行は警告） | 行の照合 | ERROR | 不可 |
| DR-09 | 内側の層 | dev依存の先が `adapter`・`composition`・ホストツール | `cargo metadata --no-deps` | ERROR | 可 |
| DR-10 | `examples/`・`tools/` の `*.c`・`*.h` | (a) `#include "Rte_` またはRTE APIの呼出し（`Rte_[A-Z]\w*\s*\(`）が `adapter` 層のcrateの `c/shim/` 以外にある，(b) `examples/**/include/*.h` が `<stdint.h>`・`<stddef.h>`・`<stdbool.h>` 以外をincludeする | 正規表現 | ERROR | 可 |
| HO-1 | `tools/` 配下と `host-tool` 層 | `tools/` 配下のcrateが `layer = "host-tool"`・`target = "host"` を宣言していない．`host-tool` 層の `target` が `host` 以外 | `cargo metadata --no-deps` | ERROR | 可 |
| HO-5 | ターゲット側の `src/**/*.rs` と `build.rs` | `include!`・`include_str!`・`include_bytes!`・`#[path]` で `generated/` を参照する．`build.rs` が `generated/` を参照する | 正規表現 | ERROR | 可 |
| GT-crate，GT-procmacro，GT-feature，GT-build，GT-macro，GT-supertrait，GT-blanket，GT-dyn，GT-trait | ADR-0005 §8.8のとおり | 同左 | `cargo metadata`，正規表現 | WARNING | — |
| NAME-LAYER，NAME-PATH | 全メンバー | 名前の役割（ADR-0005 §6．`kd-<例題>-domain` 等）と `layer` の宣言が食い違う．`host-tool` 層が `tools/` の外にある | 名前・パスの照合 | WARNING | — |
| EXCEPTION-UNUSED | 例外記録 | どの違反にも一致しない例外記録 | — | WARNING | — |

ADRの記載からの解釈・変更（いずれも推測ではなく本Issueでの決定）:

1. **HS-4の辺の種別．** ADR-0005 §5はHS-4のコマンドを `-e features` と書いているが，この指定はdev依存も含む．`kd-lighting-domain` のdev依存 `trybuild`（ホストのテスト用）を通じて `serde` 等の `std` featureが現れ，ターゲットのビルドと無関係な違反になる（2026-12-07にローカルで確認．E07-02の証跡 `evidence/test/2026-12-08-e07-02-domain-types/record.md` にも同じ所見がある）．本検査は `-e normal,build,features` を使う．E10-01のNS-4（[`scripts/no-std/README.md`](../../scripts/no-std/README.md) §2）も同じ辺の種別を使い，dev依存を対象にしない理由を同書に記録している．
2. **DR-03の推移的依存．** ADR-0004は `cargo tree -p <crate> -e normal,build` とだけ書く．プラットフォーム条件付きの依存（`[target.'cfg(...)'.dependencies]`）を見落とさないため `--target all` を付ける．
3. **DR-05の `#[cfg(test)]`．** ADR-0004 DR-05の「ユニットテストは `src/` に置かず `tests/` に置く」を違反の条件として検査する．`#[cfg(kani)]` と `kani::` は対象にしない（ADR-0004 §3）．
4. **DR-10の範囲．** ベースラインA（`benchmarks/c/`）は層の規則の対象外（ADR-0005 §1）のため照合しない．公開ヘッダの検査(b)は例題の `include/` に限る．
5. **例外にできない規則．** HS-1〜HS-5はADR-0005 §5が例外を認めない．DR-00は宣言が無いと他の規則を適用できないため例外にしない．DR-08は独立した規則IDとしては報告せず，(a)をHS-1，(b)をHS-3として報告する（上表）．そのためDR-08も例外にできず，`rule = "DR-08"` の例外記録は検査を失敗させる（一致する違反が生じないまま受け付けられることを防ぐ）．
6. **DR-07の対象．** 通常・build依存だけを見る．内側の層からのdev依存はDR-09，ホストツールへの依存はHS-1が扱う．

### 4.1 E10-01（no_std・allocator不要のターゲットビルド検査）との分担

E10-01（#241でマージ済み）は `scripts/ci/check.sh no-std`（`python3 scripts/no-std/check.py`．[`scripts/no-std/README.md`](../../scripts/no-std/README.md)）で，ターゲット側のcrateを `thumbv7em-none-eabihf` 向けに実際にビルド・リンクする．本検査（E09-03）は依存グラフとソースの照合による規則（ADR-0004 DR-*，ADR-0005 HS-*）の検査で，ビルドはしない．両者の分担は次のとおりである．

| 観点 | E09-03（`deps`） | E10-01（`no-std`） |
|---|---|---|
| ターゲット向けのビルド・リンク | しない | NS-1（`-p` によるビルド），NS-2（グローバルアロケータなしのリンク） |
| 依存の層・ホストツール・禁止crate | DR-01〜DR-03，DR-06，DR-07，DR-09，HS-1〜HS-3 | 扱わない（同書§5） |
| 依存のfeature `std`・`alloc` | HS-4 | NS-4 |
| ソースの `std`・`alloc` | DR-04(a)(c)，DR-05（時刻・I/O・グローバル状態等も含む） | NS-3（`#![no_std]`，`std::`・`alloc::`・`extern crate` だけ） |
| featureの組合せ | 扱わない（L-9） | NS-5 |
| `--workspace` とMCUターゲットの同時指定 | HS-5 | 扱わない（NS-1は `-p` を使う） |

- **HS-4とNS-4の重複．** 両者は同じコマンド（`cargo tree -p <crate> --target thumbv7em-none-eabihf -e normal,build,features`）で同じ条件を検査する．本検査ではHS-4を残す．理由: (1) HS-4はADR-0005 §5の分離規則の一部であり，HS-1〜HS-5を本検査が一括して例外不可として扱う（§7），(2) 本検査の負例（N1c，N3a）は依存規則の違反とfeatureの違反が同じ変更から同時に出ることを示すために使う，(3) NS-4はprobe（`kd-no-std-link-probe`）の依存木も検査するが，本検査はワークスペースのメンバーだけを見る．重複の費用は `cargo tree` の実行1回/crateである．条件（辺の種別，対象のfeature名，対象のcrate）を変える場合は両方を同時に変える．
- **ソースの照合の重複．** DR-04(a)・DR-05とNS-3は `std::`・`alloc::` 等で重なる．NS-3は `no_std` のビルド検査の補助，DR-05は層の規則であり，対象の語句はDR-05が広い．実際の `std`・`alloc` の使用はNS-1・NS-2（コンパイルとリンク）が検出する．

## 5. 検査できない範囲

本検査は依存グラフと文字列の照合であり，プログラムの意味を解析しない．次は検出できないか，偽陽性・偽陰性があり得る．これらはレビュー（PRの「Review findings」とADR-0005 §8のゲート記録）で補う．

| # | 範囲 | 理由・例 | 補う手段 |
|---|---|---|---|
| L-1 | 関数ポインタ・クロージャ・ジェネリクス経由で外から渡された副作用 | 例: 呼出し側が `fn() -> u32` として時刻取得関数を渡す．ドメインのソースには `Instant` 等の語が現れない（Issueのリスク欄） | レビュー．ドメインの公開関数の引数に関数型・trait境界が増えた場合はGT-*の警告とゲート記録で確認する |
| L-2 | 別名・再エクスポート・マクロ展開による参照 | `use core::cell as c; c::UnsafeCell` は語 `UnsafeCell` が残るため検出できるが，マクロの中で組み立てた名前や，許可したcrateが再エクスポートした型は語として現れないことがある | Clippyの `disallowed_*`（§6．パス解決後に判定する）．`no_std` によるコンパイル（`std` はリンクできない） |
| L-3 | 文字列リテラル・属性中の語 | 例: `"std::"` を含む文字列は偽陽性になる．逆に，`//` を含む文字列の後のコメントは正しく除けない場合がある（簡易な字句処理） | 偽陽性は例外記録（§7）で `match` を限定して許す |
| L-4 | 許可した外部crateの中身 | 許可リストのcrateが内部で時刻・乱数・グローバル状態を使っても，DR-03のglobに一致しない限り検出しない．DR-03の禁止リストは網羅的でない（ADR-0004「規則の運用」） | 許可リストへの追加時のAG-03とG6のレビュー．HS-4でfeature `std`・`alloc` は検出する |
| L-5 | 動的な振る舞い | 実行時のパニック，無限ループ，浮動小数点の環境差，未定義動作はこの検査の対象外 | テスト（E08系），形式検証（E24系），差分テスト（LGT-006） |
| L-6 | ワークスペース外のコード | `benchmarks/`，`spikes/`，Cのベースライン，ベンダーのRTE生成コード | 各Issueの検査．C shimのパスはE16系・E18系で確定する |
| L-7 | HS-5の照合の範囲 | 1行に `--workspace` と `thumbv` が書かれた場合だけを違反とする．変数（`--target "$TARGET"`）経由，複数行に分けたコマンド，`scripts/` 等の外のファイル，Python等のスクリプトの中は検出しない（`--workspace` と `--target` の組合せは警告にとどまる） | レビュー．E10-01のターゲットビルド（NS-1）は `-p` で行う（§4.1） |
| L-8 | `layer` の宣言自体の誤り | `layer` を偽って宣言すると多くの規則が意味を失う．`tools/` 配下（HO-1）と名前の役割（NAME-LAYER，警告）だけで食い違いを見る | `Cargo.toml` の `[package.metadata.katadrive]` の変更をレビュー対象にする（ADR-0004「影響」） |
| L-9 | featureの組合せ | 検査はターゲット側のcrateを1つずつ `-p` で解決する．複数のcrateを同時にビルドしたときのfeature unificationの影響（HS-5の理由）は依存木に現れない | HS-5の運用規則．ターゲット側のcrateを同時にビルドしたときの結果はE10-01のNS-1（`-p kd-lighting-domain -p kd-lighting-app` を1回でビルド），featureの組合せはNS-5が検査する（§4.1） |
| L-10 | MCU以外のターゲット | HS-3・HS-4は `thumbv7em-none-eabihf`（ADR-0006）だけで解決する | ターゲットを追加する場合はADR-0006の更新と同時に本検査とE10-01の検査（`scripts/no-std/check.py` の `TARGET`）を更新する |
| L-11 | ビルド成果物 | 依存木に現れないリンク（`build.rs` による外部ライブラリのリンク，`#[link]`）は見ない．内側の層は `build.rs`（DR-04(d)）と `extern "C"`（DR-05）を禁止して間接的に防ぐ | E10-01のターゲットビルド（NS-1）とアロケータなしのリンク（NS-2），E17系のサイズ計測 |

## 6. Clippyの `disallowed_*` による補助

ADR-0004の仮定「Clippyの `disallowed_methods` 等をcrateごとに設定できる」を確かめ，語句の照合の補助として採用した．

- 事実（2026-12-07，ローカルで確認）: 本Issueで置いた `examples/cabin-lighting/domain/clippy.toml` のまま，ドメインに `use core::cell as c;` と `c::UnsafeCell`，`std::println!`，`std::time::Instant::now()` を書き，applicationに `core::cell::UnsafeCell` を書いて（applicationの `clippy.toml` は削除して）`cargo clippy -p kd-lighting-domain -p kd-lighting-app --locked` を実行すると，ドメインだけで5件の警告が出た（別名 `c::UnsafeCell` も検出）．applicationでは警告が出なかった．つまり設定はそのcrateのディレクトリにだけ効く．手順は `evidence/test/2026-12-08-e09-03-dependency-rules/clippy-probe.sh`，出力は同 `logs/clippy-probe.out`．環境: cargo 1.97.1，clippy 0.1.97，macOS 26.5（arm64）．
- 事実: `no_std` のcrateの `clippy.toml` に `std::` のパスを書いても，現在のコードでは警告・エラーは出なかった（`cargo clippy --workspace --all-targets --locked -- -D warnings` が成功）．
- 採用: `examples/cabin-lighting/domain/clippy.toml` と `examples/cabin-lighting/app/clippy.toml`（同じ内容）に，`UnsafeCell`・原子型，`std::time::Instant`・`SystemTime`，`Instant::now` 等の関数，`print!` 系のマクロを置いた．CIの `clippy` 検査（`-D warnings`）で違反が失敗になる．
- 制限: Clippyの設定は語句の照合（DR-05）を置き換えない．`clippy.toml` の削除・変更は検査では検出しないため，レビューで確認する．新しい内側の層のcrateを作るときは同じ `clippy.toml` を置く．

## 7. 例外の申請手順

例外は「対象crate・規則ID・一致する違反の文字列・理由・期限・担当Issue」を個別に宣言して行い，規則全体の無効化はしない（ADR-0004「規則の運用」）．

1. **先に代替を検討する．** 違反をなくす設計（時刻を引数にする，副作用をアダプタへ移す，ソースをファイルとして読む等）を探す．例外が必要な抽象（X）は原則として採用しない（ADR-0005 §8.3 E-5，§8.7 D-5）．
2. **記録を追加する．** [`dependency-exceptions.toml`](dependency-exceptions.toml) に `[[exception]]` を1件追加する．必須の項目: `crate`（パッケージ名．C sourcesのDR-10は `"(C sources)"`），`rule`（DR-01〜DR-07，DR-09，DR-10，HO-1，HO-5．DR-08の違反はHS-1・HS-3として報告されるため指定できない），`match`（違反の行の文字列またはパスの一部．空にできない），`reason`（例外が必要な理由と緩和策），`decided_by`（承認者．PRの作成者以外），`recorded`・`expires`（TOMLの日付．期間は90日以内），`tracking`（Issue・PR番号）．
3. **PRで申請する．** PR本文に，対象の違反の出力（`check_deps.py` の `ERROR` 行），検討した代替，期限までに解消する計画を書く．例外を入れた状態で `scripts/ci/check.sh deps` が成功し，違反が `EXCEPTED` と表示されることを記録する．
4. **承認．** 実装担当と別のレビュー担当が理由を確認し，プロジェクトオーナーがPRのコメントで承認する（ADR-0005 §8.5のターゲット側の変更と同じ扱い）．実装担当は自分の例外を承認しない．
5. **期限と削除．** 期限を過ぎた記録，90日を超える記録，必須項目の欠けた記録，例外にできない規則（DR-00，DR-08，HS-1〜HS-5）への記録は，検査を失敗させる．どの違反にも一致しない記録は `EXCEPTION-UNUSED` の警告になるため削除する．延長は新しいPRで同じ手順を踏む．
6. **見直し．** 例外が特定の規則に集中した場合は，ADR-0004の見直しの条件(c)として新しいADRで規則を見直す．

許可リスト（DR-01・DR-02）への外部crateの追加は例外ではなく，[`dependency-allowlist.toml`](dependency-allowlist.toml) にAG-03（ライセンス）とゲートG6の記録を付けて行う．許可したcrateにもDR-03とHS-*は適用される．

## 8. 負例と自己テスト

`scripts/deps/tests/test_check_deps.py` は，ワークスペース（`Cargo.toml`，`Cargo.lock`，`rust-toolchain.toml`，`examples/`，`tools/`，`.github/workflows/`，`docs/development/`）を一時ディレクトリへコピーし，1つの変更を加えて検査を実行する．各負例は終了コード1と，期待する規則IDの `ERROR` を確かめる．変更しないコピーは終了コード0でなければならない．

| ケース | 変更 | 期待する規則ID | 受入条件 |
|---|---|---|---|
| P0 | なし | 違反なし（終了コード0） | — |
| N1a | ドメインに `extern crate std;` と `std::time::Instant::now()` | DR-05 | AC1 |
| N1b | ドメインの `#![no_std]` を `cfg_attr` に変え，feature `std` を追加 | DR-04 | AC1 |
| N1c | ドメインが `unicode-normalization`（既定で `std` feature）に依存 | DR-01，HS-4 | AC1 |
| N2a | ドメインが `kd-lighting-host`（`composition`）に依存 | DR-01，DR-07 | AC2 |
| N2b | applicationが `kd-lighting-host` に依存 | DR-02，DR-07 | AC2 |
| N2c | ドメインが `kd-lighting-host` にdev依存 | DR-09 | AC2 |
| N2d | ドメインが `embedded-hal` という名前の空のcrate（本物ではない）に依存 | DR-01，DR-03 | AC2 |
| N3a | ドメインが `kd-graph` に依存 | DR-01，HS-1，HS-3，HS-4 | AC3 |
| N3b | applicationが `kd-harness` にdev依存 | HS-1，DR-09 | AC3 |
| N3c | `kd-lighting-host` が `kd-impact` にbuild依存 | HS-1 | AC3 |
| N3d | `kd-impact` が `kd-lighting-domain` に依存 | HS-2 | AC3 |
| N3e | ワークフローに `cargo build --workspace --target thumbv7em-none-eabihf` | HS-5 | AC3 |
| N4 | applicationの `layer` を `"core"` に変更 | DR-00 | — |
| N6 | 例題の下のCファイルに `#include "Rte_…"` と `Rte_Write_…()` の呼出し | DR-10 | — |
| N5 | N1cに DR-01 の例外記録を追加 | DR-01は `EXCEPTED`，HS-4は残り失敗 | 例外手順 |

このほか，コメントの除去，`unsafe_code` の扱い，GT-*の正規表現，例外記録の検証（期限切れ・90日超・`match` 欠落・HS-*とDR-08の例外）を単体テストで確かめる．

負例を一時ディレクトリのコピーで実行するのは，負例のためだけのブランチやPRを作らずに，CIの中で毎回「違反でCIが失敗すること」を確かめるためである．本Issueの受入条件の判定に使った実行の記録は [`evidence/test/2026-12-08-e09-03-dependency-rules/record.md`](../../evidence/test/2026-12-08-e09-03-dependency-rules/record.md) にある．

## 9. 既存ツールの検討

| 候補 | 判断 | 理由 |
|---|---|---|
| `cargo metadata`・`cargo tree` | 採用 | Cargo付属で追加の導入が要らない．ADR-0004・ADR-0005の机上実験で規則の検査に使えることを確かめていた |
| Clippy `disallowed_*` | 補助として採用（§6） | パスを解決して判定でき，crateごとに設定できることを確かめた．依存グラフの規則（DR-01〜DR-03，HS-*）は扱えない |
| cargo-deny（`[bans]`） | 不採用（現時点） | `deny`（特定crateの禁止．`wrappers` で直接依存を許すcrateを指定できる）と `[[bans.features]]`（crateごとのfeatureの禁止・許可）を持つ．一方，規則をワークスペースの特定のメンバー（層）に限って適用する方法は文書に記載がなく，`layer` の宣言に基づく許可リスト（DR-01・DR-02）やdev依存の扱いを表せない（出典: https://embarkstudios.github.io/cargo-deny/checks/bans/cfg.html ，確認日: 2026-12-07．文書の要約を読んだ範囲であり，実際に動かしてはいない）．CIへの追加の導入も要る．ライセンス・アドバイザリの検査（E26系）で導入された場合に，DR-03の禁止リストを移す余地がある |
| 独自の静的解析器（構文木の解析等） | 作らない | E09-03のNon-goals．ADR-0004の見直しの条件(a)に当たる状況は2026-12-07時点で生じていない |

## 10. 未確認事項

- 未確認: GitHub Actions上での `ci-deps.yml`・`ci-deps-selftest.yml` の実行．このアカウントのジョブにランナーが割り当てられず（2026-12-07時点），ワークフローが実行するのと同じコマンド（`scripts/ci/check.sh deps`，`scripts/ci/check.sh deps-selftest`）をローカル（macOS arm64）で実行した結果だけがある．Ubuntu 24.04のPythonの版（3.11以降が必要）とCI上での `cargo tree` の実行時間は未確認．
- 未確認: `kd-lighting-mcu`・`kd-lighting-ffi`・`adapter` 層のcrateはまだ無いため，DR-06（adapter層の規則），DR-10(a)の許可されたshimのディレクトリ，DR-10(b)の公開ヘッダ，`target = "mcu"` の扱いは負例のコピー上でも試していない．
- 未確認: 外部のcrateを多く持つ依存木（E17系のEmbassy/RTIC等）での `cargo tree --target all` の出力と実行時間．
