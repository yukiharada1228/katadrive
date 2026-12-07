# ターゲット側のcrateのno_std・allocator不要の検査と依存グラフ

```text
record_format: katadrive-manual-evidence/v0
issue: E10-01
requirement_ids: CORE-01
kind: test-run
actor_type: ai
actor_role: 実装担当（E10-01）
ai_model: Claude Opus 5.5（Claude Agent SDK のワークフロー・サブエージェント）
started_at: 2026-12-08T03:05:28+09:00
finished_at: 2026-12-08T03:06:19+09:00
source_commit: 138ba5aaf1d20094d36ffe46c24d79c8df647c71
base_commit: none
head_commit: none
worktree_clean: true        # 実行時点で追跡対象の変更なし．未追跡は本ディレクトリだけ（実行後に作成）
config: rust-toolchain.toml, .cargo/config.toml, Cargo.lock, scripts/no-std/link-probe/Cargo.toml
config_sha256: rust-toolchain.toml 91e01c8e1bac092909d035474e941aa5d57cac3404246c196f9b13af5ea8cf74, .cargo/config.toml 0a4733d7fa2c39b21e8c25a8d73af813668210bef1d71aedffa7dbdfdc72518b, Cargo.lock 555f0baf0353447688484f10f4ea147233e51cce96d4c095fdd0406baba2cc3d, scripts/no-std/link-probe/Cargo.toml 74be6e3b7c9ab946e3a71ecf61cede7c8969b9d6d1b0bf871607bbf847b59326
tools:
  - rustc 1.97.1 (8bab26f4f 2026-07-14)
  - cargo 1.97.1 (c980f4866 2026-06-30)
  - rustup 1.29.3 (edbc831ce 2026-11-02)
  - Python 3.14.2
environment: macOS 26.5, arm64（ターゲット: thumbv7em-none-eabihf，-C target-cpu=cortex-m4．実機なし）
inputs:
  - scripts/no-std/check.py  sha256:81d6982f65cc07a99c0df4c129a8c200d2d8dd7ec9051502b02ea9fa4b872048
  - scripts/no-std/selftest.py  sha256:ea61d59b1c7789bf052881b140bda761fe7a9b052daa4f7655ffcdc7199e6c5d
  - scripts/no-std/link-probe/src/main.rs  sha256:57af3dc23e4972090be4278b038ee01d4e05cabd9a58f1d70c74ccc75142832f
  - examples/cabin-lighting/domain/Cargo.toml  sha256:4227fb7afdfa88c99a5bd7eb8590e0d66ec75221f286a56df774030c0e0fa403
  - examples/cabin-lighting/app/Cargo.toml  sha256:30061b7c7d20d0e97d7f26a4808fc40ebfac10fde0edc802b3c44c9918a76531
commands:
  - cmd: scripts/ci/check.sh fmt clippy test no-std no-std-selftest
    exit_code: 0
    result: passed            # 5検査ともpassed
    log: logs/fmt.log, logs/clippy.log, logs/test.log, logs/no-std.log, logs/no-std-selftest.log
outputs:
  - out/（依存グラフ．ハッシュは SHA256SUMS）
result: passed
supersedes: none
```

## 目的と前提

CORE-01（コアはno_std，allocator不要．ターゲットビルドと依存グラフで確認）について，Issue E10-01の受入条件を判定する根拠を残す．対象は `target` が `any`・`mcu` のcrateで，実行時点では `kd-lighting-domain`（受入条件の「domain-core」）と `kd-lighting-app`（同「shell」）である（ADR-0005 §4）．

合否基準（実行前に決めたもの）:

- `no-std` 検査のNS-1〜NS-5がすべて `passed`（段階の内容は `scripts/no-std/README.md` §2）．
- `no-std-selftest` の全ケースが期待どおり（変更なしのコピーは成功，各負例は期待した段階で失敗．`alloc` を使う負例ではNS-2の失敗理由がアロケータ不在であること）．
- 既存の `fmt`・`clippy`・`test` が `.cargo/config.toml` の追加後も `passed`．

## 手順

1. リポジトリのルートで `scripts/ci/check.sh fmt clippy test no-std no-std-selftest` を実行した（CIの各ワークフローと同じコマンド）．
2. `target/ci-logs/` の5つのログと `target/ci-logs/no-std/` の出力を本ディレクトリの `logs/`・`out/` に写した．写す際にリポジトリの絶対パスを `<repo>` に置き換えた（§5）．

## 結果

| 検査 | 結果 | 内容 |
|---|---|---|
| `fmt` | passed | `cargo fmt --all --check` |
| `clippy` | passed | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| `test` | passed | `cargo test --workspace --locked` |
| `no-std` | passed | NS-1〜NS-5すべてpassed（`out/summary.json` の `steps`） |
| `no-std-selftest` | passed | 7ケースすべて期待どおり（`logs/no-std-selftest.log`） |

依存crate一覧（ターゲット `thumbv7em-none-eabihf` 向けの通常・ビルド依存．`out/summary.json` の `dependencies_normal_build`）:

| crate | 依存（自身を含む） |
|---|---|
| `kd-lighting-domain` | `kd-lighting-domain` のみ（外部crateなし） |
| `kd-lighting-app` | `kd-lighting-app` のみ（外部crateなし） |
| `kd-no-std-link-probe`（実際にリンクしたグラフ） | `kd-lighting-app`，`kd-lighting-domain`，`kd-no-std-link-probe` |

- 有効なfeatureは各crateの `default`（中身なし）だけで，`std`・`alloc` は現れない（`out/*.deps.features.txt`）．
- 開発用依存を含むグラフ（`out/kd-lighting-domain.with-dev.tree.txt`）には `trybuild` とその依存（`serde`，`serde_json`，`toml` 等）が現れるが，ターゲット向けの通常・ビルド依存のグラフとリンクしたグラフには現れない．
- featureの組合せ（NS-5）: 全6メンバーともfeatureを宣言していないため，各crateにつき「featureなし」の1通りを検査した（ターゲット側2つは `thumbv7em-none-eabihf` 向け `cargo build`，ホストの4つは `cargo check`）．

負例（`logs/no-std-selftest.log`）:

| ケース | 失敗した段階 | 判定 |
|---|---|---|
| `positive` | なし | 期待どおり |
| `domain-alloc` | NS-2（the graph links the alloc crate），NS-3 | 期待どおり |
| `app-alloc` | NS-2（同上），NS-3 | 期待どおり |
| `dep-alloc` | NS-2（同上）のみ．NS-3・NS-4はpassed | 期待どおり |
| `dep-std-feature` | NS-1，NS-2，NS-4，NS-5 | 期待どおり（必須はNS-4） |
| `domain-feature` | NS-5 | 期待どおり |
| `domain-extern-std` | NS-1，NS-2，NS-3，NS-5 | 期待どおり（必須はNS-1，NS-3） |

## 解釈（推測を含む場合はその旨）

- 事実: 実行したコミット・構成で，ターゲット側の2つのcrateは `std` なし・グローバルアロケータなしでベアメタルの実行ファイルにリンクできた．`alloc` を直接または依存経由で使う変更は，NS-2のリンクで失敗した．
- 推測: `dep-std-feature` と `domain-extern-std` でNS-2・NS-5も失敗したのは，同じ変更でターゲット向けのビルドそのものが失敗したためと考える（`thumbv7em-none-eabihf` には `std` が配布されない）．ケースごとのコンパイラのエラー文は保存しておらず，未確認である．

## 未確認事項・既知の制限

- GitHub Actions上での実行は `not_run`（2026-12-08時点でこのアカウントのジョブにランナーが割り当てられず，待機のまま進まない）．本記録はローカルの実行であり，CIの結果ではない．
- Linux（CIの `ubuntu-24.04`）での実行は未確認．
- 実機での実行（E17-01）はしていない．probeはリンカスクリプトなしの既定配置でリンクしており，MCUに書き込める形ではない．
- 検査の範囲外（ホストツールの混入HS-1〜HS-3，HS-5，禁止API）は `scripts/no-std/README.md` §5 を参照．
- 負例ケースごとの詳細ログ（一時ディレクトリ内の `check.py` の出力）は保存していない．`logs/no-std-selftest.log` には各ケースの失敗段階と失敗理由の1行目だけが残る．
