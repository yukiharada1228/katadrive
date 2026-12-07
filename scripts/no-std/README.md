# no_std・allocator不要のターゲットビルド検査

状態: 初版（2026-12-08）．Issue: E10-01（#82）．要求ID: `CORE-01`．

本ディレクトリは，ターゲット側のcrate（`target` が `any`・`mcu` のcrate．2026-12-08時点では `kd-lighting-domain` と `kd-lighting-app`）が，選定ターゲット `thumbv7em-none-eabihf`（ADR-0006．`-C target-cpu=cortex-m4` は `.cargo/config.toml`）向けに `std` も `alloc` も使わずにビルド・リンクできることを検査する．Issueの受入条件の「domain-core」「shell」は，ADR-0005 §4の読み替えにより `kd-lighting-domain`，`kd-lighting-app` を指す．

| ファイル | 内容 |
|---|---|
| `check.py` | 検査本体（NS-1〜NS-5）．依存グラフを `target/ci-logs/no-std/` に出力する |
| `selftest.py` | 負例の自己テスト．リポジトリの一時コピーに1か所ずつ変更を入れ，`check.py` が期待した段階で失敗することを確かめる |
| `link-probe/` | グローバルアロケータを持たないベアメタルの実行ファイル．ターゲット側のcrateをリンクする．独立したワークスペースであり，ルートのワークスペースのメンバーではない |

## 1. 実行方法

```sh
scripts/ci/check.sh no-std            # = python3 scripts/no-std/check.py --out target/ci-logs/no-std
scripts/ci/check.sh no-std-selftest   # = python3 scripts/no-std/selftest.py
```

CIでは `.github/workflows/ci-no-std.yml` と `ci-no-std-selftest.yml` が同じコマンドを実行し，`target/ci-logs/`（依存グラフの出力を含む）をartifact `ci-log-no-std` 等として保存する（`ci.yml`）．前提はRust 1.97.1（`rust-toolchain.toml`），ターゲット `thumbv7em-none-eabihf`（未導入なら `check.py` が `rustup target add` する），Python 3.11以降（`tomllib`）．

## 2. 検査の段階

各段階は前の段階が失敗しても実行する．負例がどの段階で検出されるかを示すためである．

| ID | 内容 | 実行するコマンド（要約） | 失敗の条件 |
|---|---|---|---|
| NS-1 | ターゲットビルド | `cargo build -p kd-lighting-domain -p kd-lighting-app --target thumbv7em-none-eabihf --locked`（devとrelease） | ビルドの失敗（`std` を使うと `core`・`alloc` しかないこのターゲットでは失敗する） |
| NS-2 | グローバルアロケータなしのリンク | `link-probe` を `--target thumbv7em-none-eabihf` でビルド（devとrelease）．あわせてprobeの `rustfmt --check` と `cargo clippy -D warnings` | 依存グラフのどこかが `alloc` crateをリンクすると，rustcが「no global memory allocator found」で停止する |
| NS-3 | ソース | `src/lib.rs` の `#![no_std]`，`src/` の `extern crate alloc/std`・`alloc::`・`std::`（行コメントを除く） | `#![no_std]` がない，または該当する記述がある |
| NS-4 | 依存のfeature | `cargo tree -p <crate> --target thumbv7em-none-eabihf -e normal,build,features --prefix none --locked`（各crateとprobe） | `feature "std"` または `feature "alloc"` が現れる（ADR-0005 HS-4） |
| NS-5 | featureの組合せ | `cargo metadata` で全メンバーのfeatureを読み，組合せごとに，ターゲット側のcrateは `cargo build --target thumbv7em-none-eabihf --no-default-features --features …`，ホストのcrateは `cargo check --no-default-features --features …` | `domain`・`application` 層のcrateがfeatureを宣言している（ADR-0005 §7），または組合せのビルドが失敗する |

- featureの組合せは，featureが4個以下ならべき集合のすべて，5個以上なら「なし・各1個・全部」とし，`default` があれば `default` も加える．2026-12-08時点ではどのメンバーもfeatureを持たないため，組合せは各crateにつき「featureなし」の1通りである．
- NS-4は `dev-dependencies` を対象にしない．`kd-lighting-domain` は開発用依存 `trybuild`（compile-failテスト）を持ち，その依存木には `serde` 等の `std` featureが現れるが，開発用依存はターゲットの成果物に入らない．入っていないことはNS-2（probeの依存グラフは `kd-lighting-domain`・`kd-lighting-app` だけ）と，出力の `*.deps.tree.txt` と `*.with-dev.tree.txt` の比較で確かめられる（Issueのリスク「開発用依存がターゲットビルドへ混入する」への対処）．
- `link-probe` はルートの `Cargo.lock` を写した（gitの追跡対象外の）ロックファイルでビルドする．版はNS-1で `--locked` を通したルートの `Cargo.lock` と同じになる．probe自身のロックファイルはコミットしない（ターゲット側のcrateに依存を足すたびに二重に更新する必要をなくすため）．

## 3. 出力（依存グラフ）

`check.py --out <dir>` は次を出力する．リポジトリのパスは `<repo>` に置き換える．

| ファイル | 内容 |
|---|---|
| `<crate>.deps.tree.txt` | ターゲット向けの通常・ビルド依存のグラフ（`cargo tree -e normal,build`） |
| `<crate>.deps.features.txt` | 同じグラフと有効なfeature |
| `<crate>.with-dev.tree.txt` | 開発用依存を含むグラフ（ホストのテスト用．ターゲットの成果物には入らない） |
| `kd-no-std-link-probe.deps.*.txt` | 実際にリンクしたグラフ |
| `summary.json` | 段階ごとの結果，ツールの版，crateごとの依存一覧 |

保存した実行記録は `evidence/verify/2026-12-08-e10-01-no-std-target/` にある．

## 4. 負例（`selftest.py`）

| ケース | 変更 | 期待（失敗する段階） |
|---|---|---|
| `positive` | なし | すべて成功 |
| `domain-alloc` | ドメインが `alloc::boxed::Box` を使う | NS-2（アロケータ不在），NS-3 |
| `app-alloc` | application（shell）が `alloc::vec::Vec` を使う | NS-2（アロケータ不在），NS-3 |
| `dep-alloc` | ドメインが，`alloc` を使う依存crateの関数を呼ぶ（ドメインのソースは `alloc` を書かない） | NS-2（アロケータ不在）．NS-3とNS-4は成功する（ソースとfeatureの検査では検出できず，リンクで検出することを示す） |
| `dep-std-feature` | ドメインが，既定featureが `std` の依存crateに依存する | NS-4 |
| `domain-feature` | ドメインがCargoのfeatureを宣言する | NS-5 |
| `domain-extern-std` | ドメインが `extern crate std;` を書く | NS-1，NS-3 |

## 5. 検査の範囲外・既知の制限

- 実機での実行はしない（E17-01）．probeは実行しない．リンカスクリプトを与えず `ld.lld` の既定の配置でリンクするため，生成物はMCUに書き込める形ではない．
- ホストツールがターゲット側の依存木に入らないこと（ADR-0005 HS-1〜HS-3），`--workspace` とMCUターゲットの同時指定（HS-5），禁止API（時刻・I/O等）の検査はE09-03の範囲である．本検査はターゲット向けのビルドが通ることで間接的に `std` の使用を検出するが，HS-1〜HS-3を置き換えない．
- NS-3は字句の照合である．`use core as std;` のような別名や，マクロが展開する記述は検出しない．`std`・`alloc` の実際の使用はNS-1とNS-2で検出する．
- ヒープを使わない独自のアロケータ相当の実装（静的な配列からの切り出し等）や，`unsafe` による動的確保は本検査の対象外である（RT-01，E10-02）．
- 未確認: GitHub Actions上での実行（2026-12-08時点でランナーが割り当てられず，ジョブが待機のまま進まない）．ローカルでは同じコマンドを実行した（`evidence/verify/2026-12-08-e10-01-no-std-target/record.md`）．
