# ビルドとCI検査の再現手順

状態: 初版（2026-12-07）．Issue: E04-05（#54）．要求ID: `OPS-01`，`VFY-01`．

本書は，クリーンクローンからCIと同じ検査をローカルで実行する手順と，CIの構成（ワークフローファイル，ログの保存，未実行の表示）を定める．ワークスペースの構成は [ADR-0005](../adr/0005-workspace-and-abstraction-gate.md)，ツールチェーンの版は [ADR-0006](../adr/0006-toolchain-and-target.md) に従う．

## 1. 前提

| 道具 | 版 | 備考 |
|---|---|---|
| rustup | 1.28以降を想定（2026-12-07にrustup 1.29.3で確認） | ツールチェーンは `rust-toolchain.toml` の値（Rust 1.97.1，`rustfmt`・`clippy`）が自動で選ばれる．`scripts/ci/setup-rust.sh` で明示的に導入できる |
| git | 任意 | `check.sh` はログにコミットSHAを書くために使う |
| make | GNU Make（3.81以降で確認） | Cハーネスのビルド枠 |
| Cコンパイラ | CIはUbuntu 24.04の `gcc`．ローカルは環境変数 `CC`（既定は `cc`） | フラグはADR-0006 §4のホスト用（`-std=c11 -O2 -g -Wall -Wextra -Wpedantic -Werror`） |

- 外部のcrateには依存していない（2026-12-07時点．`Cargo.lock` はワークスペースの6パッケージだけを含む）．依存を追加した場合も，`--locked` により `Cargo.lock` と食い違うビルドは失敗する．
- MCUターゲット（`thumbv7em-none-eabihf`）向けのRustのビルドは検査 `no-std`（E10-01で追加．§2の表）で行う．Arm GNU Toolchainによるビルドは本書の検査に含まない．E16-03（ABI検査）で追加する．

## 2. 1コマンド列での実行

クリーンクローンから次のコマンド列を実行する．CIの各ワークフローは同じスクリプトを検査名1つで呼ぶ（§3）．

```sh
git clone https://github.com/yukiharada1228/katadrive.git
cd katadrive
git checkout develop        # 検証したいブランチまたはコミット
scripts/ci/check.sh all
```

- `scripts/ci/check.sh all` は `fmt`，`clippy`，`test`，`c-harness`，`harness`，`baseline-rust`，`no-std`，`no-std-selftest`，`deps`，`deps-selftest` の順にすべて実行し，最後に検査ごとの結果（`passed`／`failed`／`not_run`）の表を出す．終了コードは，要求した検査がすべて `passed` の場合だけ0である．
- 個別に実行する場合は `scripts/ci/check.sh fmt clippy` のように検査名を並べる．`scripts/ci/check.sh --list` は実行せずにコマンドを表示する．
- ログは `target/ci-logs/<検査名>.log` に保存される（gitの追跡対象外）．先頭にコマンド，コミットSHA，日時（UTC），OS，ツールの版を書き，末尾に終了コードを書く．
- 必要な道具（`cargo`，`rustfmt`，`cargo-clippy`，`make`，`$CC`）が見つからない検査は実行せず `not_run` と報告し，全体の終了コードを1にする．未実行を成功と表示しないためである．
- CIと同じCコンパイラで確かめる場合は `CC=gcc scripts/ci/check.sh c-harness` とする．macOSの `cc`／`gcc` はApple clangであり，CIの `gcc` とは別のコンパイラである．

| 検査名 | 実行するコマンド | ワークフローファイル |
|---|---|---|
| `fmt` | `cargo fmt --all --check` | `.github/workflows/ci-fmt.yml` |
| `clippy` | `cargo clippy --workspace --all-targets --locked -- -D warnings` | `.github/workflows/ci-clippy.yml` |
| `test` | `cargo test --workspace --locked` | `.github/workflows/ci-test.yml` |
| `c-harness` | `make -C tools/harness/c CC=$CC test` | `.github/workflows/ci-c-harness.yml` |
| `harness` | `CC=$CC tools/harness/selftest.sh`（E05-01で追加．シナリオ実行器の自己テスト．[`harness.md`](harness.md) §8） | `.github/workflows/ci-harness.yml` |
| `baseline-rust` | `benchmarks/rust/check.sh`（E05-03で追加．ベースラインBの書式・clippy・テスト・no_stdビルド・alloc不使用の検査・ゴールデン全シナリオ．[`benchmarks/rust/README.md`](../../benchmarks/rust/README.md)） | `.github/workflows/ci-baseline-rust.yml` |
| `no-std` | `python3 scripts/no-std/check.py --out target/ci-logs/no-std`（E10-01で追加．ターゲット側のcrateの `thumbv7em-none-eabihf` 向けビルド，グローバルアロケータなしのリンク，依存のfeature，featureの組合せ．依存グラフを `target/ci-logs/no-std/` に出力．[`scripts/no-std/README.md`](../../scripts/no-std/README.md)） | `.github/workflows/ci-no-std.yml` |
| `no-std-selftest` | `python3 scripts/no-std/selftest.py`（E10-01で追加．`no-std` 検査の負例） | `.github/workflows/ci-no-std-selftest.yml` |
| `deps` | `python3 scripts/deps/check_deps.py`（E09-03で追加．禁止依存の検査．[`dependency-rules.md`](dependency-rules.md)） | `.github/workflows/ci-deps.yml` |
| `deps-selftest` | `python3 -m unittest discover -s scripts/deps/tests -v`（E09-03で追加．禁止依存の検査の負例による自己テスト） | `.github/workflows/ci-deps-selftest.yml` |

コマンドの正は `scripts/ci/check.sh` の `command_of` であり，上の表はその写しである．

## 3. CIの構成

- **1ファイル1検査．** `ci-fmt.yml`，`ci-clippy.yml`，`ci-test.yml`，`ci-c-harness.yml`，`ci-harness.yml`（E05-01で追加），`ci-baseline-rust.yml`（E05-03で追加），`ci-no-std.yml`・`ci-no-std-selftest.yml`（E10-01で追加），`ci-deps.yml`・`ci-deps-selftest.yml`（E09-03で追加）がそれぞれ1つの検査を受け持つ（`AGENTS.md` §6）．どれも `develop`・`main` へのpushとpull request，手動実行（`workflow_dispatch`）で起動する．パスによる起動の絞り込みはしない（検査が起動しなかったことと成功を取り違えないため）．
- **共通の手順は `ci.yml`．** `ci.yml` は `workflow_call` だけで起動する再利用可能なワークフローで，各検査ファイルから呼ばれる．2つのジョブを持つ．
  - `run`: `ubuntu-24.04` で，`scripts/ci/setup-rust.sh`（`rust-toolchain.toml` の版を導入）と `scripts/ci/check.sh <検査名>` を実行し，`target/ci-logs/` をartifact `ci-log-<検査名>` として保存する（保存期間90日．失敗時も保存する）．
  - `summary`: `run` の結果によらず必ず実行し，`scripts/ci/summary.sh` が実行サマリ（`GITHUB_STEP_SUMMARY`）に結果を書く．`success` は「成功」，`failure` は「失敗」，`skipped` は「未実行（スキップ）」，`cancelled` は「未実行（取消）」，それ以外は「未実行（結果不明）」と表示する．`success` 以外では `summary` ジョブ自体が失敗して終わる．
- **スキップの確認方法．** 各検査ファイルの手動実行には入力 `skip` がある．`skip: true` で実行すると `run` がスキップされ，`summary` が「未実行（スキップ）」を表示して失敗する．GitHub Actionsは，`if` でスキップされたジョブを失敗として扱わない．このため，結果を見る場合と必須チェックに指定する場合は `summary` ジョブ（表示名は `<検査名> / summary`）を使う（ブランチ保護の設定はプロジェクトオーナーが行う．本Issueでは変更していない）．
- **外部アクションの固定．** 外部アクションはコミットSHAで固定し，版をコメントで併記する（`actions/checkout` v4.2.2 = `11bd71901bbe5b1630ceea73d27597364c9af683`，`actions/upload-artifact` v7.0.2 = `cf430e030ddbb5b0abf93d22962f4752f3646cd9`．2026-12-07にGitHub APIのタグ参照で確認）．
- **ターゲットビルドの規則．** MCUターゲット向けのコマンドは `-p` でターゲット側のcrateを指定し，`--workspace` とMCUターゲットを同じコマンドに書かない（ADR-0005 §5のHS-5）．`--workspace` はホスト向けのコマンドにだけ使っている．MCUターゲット向けの検査 `no-std` は `-p` でcrateを指定し，リンク検査用のprobeは独立したワークスペースとしてビルドする（[`scripts/no-std/README.md`](../../scripts/no-std/README.md)）．

## 4. ワークスペースと固定の対象

| 対象 | ファイル | 内容 |
|---|---|---|
| ツールチェーン | `rust-toolchain.toml` | Rust 1.97.1，`rustfmt`・`clippy`，ターゲット `thumbv7em-none-eabihf`．値はADR-0006が決め，本Issueでは変更していない．更新はADR-0006の「更新の方針」に従う |
| ワークスペース | `Cargo.toml` | 仮想マニフェスト，`resolver = "3"`，edition 2024，`rust-version = "1.97"`，`members` の列挙，`benchmarks` の除外（ADR-0005 §1） |
| 依存の版 | `Cargo.lock` | コミットする．CIの `clippy`・`test` は `--locked` で実行する |
| crate | `examples/cabin-lighting/{domain,app,host}/`，`tools/{graph,impact,harness}/` | ADR-0005 §2のC1〜C6の空crate．各 `Cargo.toml` に `[package.metadata.katadrive]` の `layer`・`target` を宣言する（ADR-0004 §2）．中身は各Issueが書く |
| Cハーネスの枠 | `tools/harness/c/Makefile`，`tools/harness/c/src/harness_selftest.c` | ホストのCコンパイラでC11のコードを警告フラグ付きでビルドし実行する自己テストだけ．Cハーネス本体（Cベースライン・C ABIのアダプタ）はE05-01・E16-04が書く |

## 5. 再現の記録

2026-12-07の実行結果．詳細（コミット，ツールの版，ログ，負例の内容）は [`evidence/test/2026-12-07-e04-05-ci-reproduce/record.md`](../../evidence/test/2026-12-07-e04-05-ci-reproduce/record.md) にある．

- macOS 26.5（arm64）上のクリーンクローンで，空の `RUSTUP_HOME` に `scripts/ci/setup-rust.sh` でRust 1.97.1を導入し，`CC=gcc scripts/ci/check.sh all` を実行した: 4検査とも `passed`，終了コード0．`CC=gcc` はmacOSではApple clangを指す．
- 負例: 整形の誤り（`fmt`），未使用関数（`clippy`），失敗するテスト（`test`），Cの未使用変数（`c-harness`）でそれぞれ `failed`，Cコンパイラがない場合は `not_run` となり，いずれも終了コード1．
- 未実行（`not_run`）: 別OS・コンテナでの再現．Dockerの `ubuntu:24.04` での実行を試みたが，ローカルのDockerのストレージが読み取り専用で開始できなかった．

GitHub Actions上のCIは2026-12-07時点で未実行である（このアカウントのジョブにランナーが割り当てられず，待機状態のまま進まない）．CI上で初めて実行した際に，ログのartifactとサマリの表示を確かめ，ADR-0006 §4の「ホストのCコンパイラ（`gcc --version`）」の記録を行う．

## 6. 既知の制限と未確認事項

- 未確認: GitHub Actions上での `ci.yml` の動作（再利用ワークフローの呼出し，`skip` 入力によるスキップ，サマリ表示，artifactの保存）．ローカルでは `scripts/ci/summary.sh` に各結果値を与えて表示と終了コードを確かめた．
- 未確認: `ubuntu-24.04` イメージの `gcc` の版（ADR-0006 §4で「E04-05でCI上の版を記録して確定する」とされている項目．CIが実行されるまで未確定）．
- 推測: rustupは `rust-toolchain.toml` があるディレクトリで `cargo` を実行すると，未導入のツールチェーンを自動で導入する．rustupの版によって挙動が変わった経緯があるため，CIでは `setup-rust.sh` で明示的に導入する．
- `cargo test` は空crateに対して0件のテストを実行するだけである．テスト（ユニット・境界値・プロパティ・compile-fail・FFI．`VFY-01`）の中身は後続のIssue（E07-02，E24-01，E16-04等）が追加し，本書のCIがそれを実行する．
- ライセンス・脆弱性・SBOMの検査はE27-04，E26-02の範囲であり，本書のCIに含まない．
