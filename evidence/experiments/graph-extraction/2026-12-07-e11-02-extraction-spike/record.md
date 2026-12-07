# E11-02 グラフ抽出方式のスパイク（5方式×2場所×2回）

```text
record_format: katadrive-manual-evidence/v0
issue: E11-02
requirement_ids: GRF-01, GRF-02, ABS-01
kind: experiment
actor_type: ai
actor_role: 実装担当
ai_model: Claude Opus 5.5 (claude-opus-5-5)
started_at: 2026-12-07T18:09:40+09:00
finished_at: 2026-12-07T18:10:20+09:00
source_commit: 4367d347e9a93adfbe5f7b603047c8989bc551d4
base_commit: none
head_commit: none
worktree_clean: true        # 追跡対象の差分なし．未追跡は本ディレクトリ（出力先）だけ
config: spikes/e11-02-graph-extraction/fixture/Cargo.toml (features: default / welcome の2構成)
config_sha256: 303f7dfddffefbe7f05d6a438dfcc0469f338b5a86ea13e5d6e3e4a85ffb8ce7
tools:
  - rustc 1.97.1 (8bab26f4f 2026-07-14)
  - cargo 1.97.1 (c980f4866 2026-06-30)
  - rust-analyzer 1.97.1 (8bab26f4 2026-07-14)
  - Python 3.14.2
  - syn 3.0.10, scip 0.10.0, protobuf 3.7.2 (spikes/e11-02-graph-extraction/probes/Cargo.lock)
environment: macOS 26.5, arm64
inputs:
  - rust-toolchain.toml  sha256:91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74
  - spikes/e11-02-graph-extraction/fixture/Cargo.toml  sha256:303f7dfddffefbe7f05d6a438dfcc0469f338b5a86ea13e5d6e3e4a85ffb8ce7
  - spikes/e11-02-graph-extraction/fixture/Cargo.lock  sha256:e6583e84caf156d570367e34f1b3fd8072be9f67ff8b4bbbc210e22c8c1ed4bf
  - spikes/e11-02-graph-extraction/fixture/build.rs  sha256:474ef516236bd3c647cc9501b59256fb5fe7e860a6da03473c224f253f14ae5d
  - spikes/e11-02-graph-extraction/fixture/src/lib.rs  sha256:cd5e1330779a2e82829ebfca87152edab0fc35d17bae7b5d2e79784502c44972
  - spikes/e11-02-graph-extraction/fixture/src/domain.rs  sha256:14913fcf82a1da07ea8a25d90db20e6092ce46412f61ffba871fb28089f3cffa
  - spikes/e11-02-graph-extraction/fixture/src/shell.rs  sha256:1b7bac2131524795f1fc300b97dcdb0add157c3005ddb9ac5a4ef72f39d08e07
  - spikes/e11-02-graph-extraction/fixture/src/ffi.rs  sha256:79df14a14e478c5cdbc7a335a0281b049e2dcdbfdfebb69392d1e3581f0a82ae
  - spikes/e11-02-graph-extraction/fixture/tests/fault_reset.rs  sha256:e6494b32ea3a4c2039c3c6d0aea07b4783bb15609f396f1a736ce4be8f06efb4
  - spikes/e11-02-graph-extraction/fixture/katadrive-meta.toml  sha256:7ed6ea8bf8167a5ce009415fb2a78087152876480665ed70894e10df20abdcf2
  - spikes/e11-02-graph-extraction/fixture/katadrive-meta.negative.toml  sha256:c2b7a5dbfd76da85711408589197b059df19439a3e3b2c788bcc9d4dde36f9bb
  - spikes/e11-02-graph-extraction/probes/Cargo.lock  sha256:490bb210a1634a4cbffd1e68a87c8b4102564ec0871d738089bd5e6a1245b45e
  - spikes/e11-02-graph-extraction/probes/syn-probe/src/main.rs  sha256:f4b49d4ca9688c9ea41be87cc57b4b31d82d4af38ee76098dc471d6716b5501e
  - spikes/e11-02-graph-extraction/probes/scip-probe/src/main.rs  sha256:7ce900867d0a9c54a50fb4402395f0ad162e6a8014d6c2f15c35fe2ef680c326
  - spikes/e11-02-graph-extraction/scripts/spike_tools.py  sha256:d283bb16ab54a2eabd55bd3588fb91d7e5dd061e42c55a295c41b6469ba40d1e
  - spikes/e11-02-graph-extraction/scripts/run-spike.sh  sha256:d2609114ec4a5efbcba79617e65c9ae41d69cd012cf16c271d66e2c3477dd851
commands:
  - cmd: spikes/e11-02-graph-extraction/scripts/run-spike.sh evidence/experiments/graph-extraction/2026-12-07-e11-02-extraction-spike
    exit_code: 0
    result: passed
    log: out/determinism.tsv, out/timings.tsv, logs/
  - cmd: (run-spike.sh内) syn-probe / manual / cargo metadata / rustdoc JSON (RUSTC_BOOTSTRAP=1) / rust-analyzer scip を 2場所×2回
    exit_code: 0           # manual-negative は意図した負例で各回 exit=1（合否基準どおり）
    result: passed
    log: logs/{a-1,a-2,b-1,b-2}/
  - cmd: (run-spike.sh内) cargo rustdoc --lib --offline -- --output-format json （RUSTC_BOOTSTRAP なし）
    exit_code: 101         # 安定版での失敗を確かめる負例．合否基準どおり
    result: passed
    log: logs/rustdoc-stable-no-bootstrap.log
  - cmd: cd spikes/e11-02-graph-extraction/probes && cargo fmt --check && cargo clippy --release --locked --all-targets -- -D warnings && cargo test --release --locked
    exit_code: 0
    result: passed
    log: none（終了コードのみ確認．テストは0件）
  - cmd: cd spikes/e11-02-graph-extraction/fixture && cargo fmt --check && cargo clippy --locked --all-targets --all-features -- -D warnings && cargo test --locked --features welcome
    exit_code: 0
    result: passed
    log: none（終了コードのみ確認．2 passed）
outputs:
  - SHA256SUMS に一覧
result: passed
supersedes: none
```

## 目的と前提

- 目的: 抽出方式の候補（手書きメタデータ，`syn`，`cargo metadata`，rustdoc JSON，rust-analyzer SCIP）を同じコードに対して実行し，取得できる情報・できない情報，決定性，ツールチェーン固定との相性を比べる（Issue E11-02の受入条件1〜4）．
- 対象: 照明例題を模したスタンドインのcrate（`spikes/e11-02-graph-extraction/fixture/`）．ベースラインB（E05-03）は未マージのため使っていない．
- 合否基準（実行前に設定）:
  1. 各方式が実行でき，正規化出力が得られること（rustdoc JSONは `RUSTC_BOOTSTRAP=1` を付けた場合を「実行できた」とし，付けない場合の失敗も記録する）
  2. 手書きメタデータの負例（存在しない参照・重複ID）で突き合わせが終了コード1を返し，両方を報告すること
  3. 決定性は合否ではなく観測として記録する（2場所×2回の生出力・正規化出力のハッシュ）

## 手順

`spikes/e11-02-graph-extraction/README.md` と `commands.sh` のとおり．スクリプトはfixtureをリポジトリ外の一時ディレクトリの2か所（`a/fixture`，`b/another-name`）へ複製し，各場所で2回ずつ全方式を実行する．`RUSTUP_TOOLCHAIN` は `rust-toolchain.toml` の `channel` から設定する．

## 結果

- `out/determinism.tsv`: 同じ場所の2回は全出力が一致．場所をまたぐと，`cargo-metadata.raw.json`・`rustdoc-*.raw.json`・`index-*.scip` の生出力は不一致（絶対パスを含む），正規化出力（`syn.json`，`manual*.json`，`cargo-metadata.json`，`rustdoc-*.json`，`scip-*.json`，`scip-*.dump.json`）はすべて一致．
- `out/syn.json`: ノード45，辺47，`unknown` 21，`match` 式3．
- `out/manual.json`: エラー0．遷移3件すべてで対応する `match` 腕を確認．`out/manual-negative.json`: `missing_reference`（`fn:domain::decide_v0`）と `duplicate_id`（`tr:fault-reset`，2件）．
- `out/cargo-metadata.json`: crate 1，Config 2，BuildTarget 3．生出力の絶対パス7か所．
- `out/rustdoc-*.json`: `format_version` 57．関数項目のキーは `generics`・`has_body`・`header`・`sig` のみ．`Welcome` 系は `welcome` 構成でだけ出現．`REASON_CODES` のspanは `target/` 内．
- `logs/rustdoc-stable-no-bootstrap.log`: `-Z unstable-options` が必要とのエラーで終了コード101．
- `out/scip-*.json`: `relationships` 0件，参照232件（うち `enclosing_range` あり98件），重複シンボル `crate/`，`Welcome` 系は `welcome` 構成でだけ出現．
- `out/timings.tsv`（4回の平均．小さなcrateでの参考値）: syn 0.17秒，cargo metadata 0.10秒，rustdoc JSON 0.52秒（default，ビルドを含む），rust-analyzer scip 2.12秒（default）．

## 解釈（推測を含む場合はその旨）

- 解釈は `docs/research/graph-extraction-spike.md` §5〜§9 と ADR-0011 に書く．
- 推測: 正規化（絶対パスの除去とソート）を行えば，ツールの版が同じ限り各方式とも決定的な出力を作れる．

## 未確認事項・既知の制限

- ベースラインB（E05-03）では未実行．
- x86_64 Linux（ADR-0006の証跡用ホスト）では未実行．本記録は開発者のmacOSでの参考実行である．
- 別担当による再現実行は未実施（Issue Verification Plan）．
- 生出力（`*.raw.json`，`index-*.scip`）は絶対パスを含むため保存せず，ハッシュだけを `out/determinism.tsv` に残した．
- notes: ログ中の一時ディレクトリ・リポジトリ・ホームディレクトリの絶対パスを `<tmp>`・`<repo>`・`<home>` に置き換えた．
