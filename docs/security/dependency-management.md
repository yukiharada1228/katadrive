# 依存管理とサプライチェーン対策

状態: 初版（2026-12-07）．Issue: E26-02（#87）．要求ID: `SEC-01`，`OPS-01`，`OPS-02`．

本書は，依存crateの既知脆弱性（アドバイザリ）検査，GitHub Actionsの外部アクションのSHA固定検査，依存追加時のレビュー観点，検出時の対応手順（評価・更新・例外記録）を定める．CIの共通規約（1ファイル1目的，未実行を成功と表示しない）は [`docs/development/reproduce.md`](../development/reproduce.md) に従う．

本書は脆弱性への対応の入口を整備するものであり，依存の安全性を保証するものではない．アドバイザリ検査はRustSecのデータベースに登録済みの既知の問題だけを検出し，未登録の脆弱性・悪意のあるコードは検出しない．

## 1. 範囲

| 対象 | 本書 | 別Issue |
|---|---|---|
| 依存crateの脆弱性アドバイザリ検査（`cargo-audit`） | §2，§5 | なし |
| 外部アクションのSHA固定の検査 | §3 | なし |
| 依存追加時のレビュー観点（保守状況・`unsafe` 量） | §4 | なし |
| 依存ライセンスの許可リスト検査・SBOM生成 | 含まない | E27-04（`deny.toml`，`docs/legal/dependency-policy.md`） |
| 脅威分析 | 含まない | E26-01 |

ライセンス検査はE27-04が `cargo-deny` と `deny.toml` で行う予定である．本Issueは `deny.toml` を作らず，アドバイザリ検査には `cargo-audit` を使う．同じファイルを並列に編集しないためである（`AGENTS.md` §6）．E27-04で `cargo-deny` の `advisories` 検査に一本化する場合は，本書と §2 のワークフローを同時に更新する．

## 2. アドバイザリ検査

### 2.1 コマンドとツールの版

```sh
scripts/security/install-cargo-audit.sh     # cargo-audit 0.22.2 を --locked で導入（導入済みなら何もしない）
scripts/security/audit.py                   # ./Cargo.lock を検査
scripts/security/audit.py --lockfile PATH   # 別のlockfileを検査
scripts/security/audit.py --check-exceptions  # 例外記録（§5.3）の形式と期限だけを検査
```

- `audit.py` は `cargo audit --json --file <lockfile> --deny unsound [--ignore <例外ID>...]` を実行し，JSONの結果から判定する．
- `cargo-audit` の版は `scripts/security/install-cargo-audit.sh` の `CARGO_AUDIT_VERSION` だけに書く（0.22.2．crates.ioでの公開日2026-06-05，2026-12-07に crates.io API で確認．0.23.0 が2026-11-10に公開済みだが，ローカルで動作を確かめた0.22.2に固定した）．
- アドバイザリデータベース（RustSec advisory-db）は実行のたびに取得するため，固定しない．同じlockfileでも，新しいアドバイザリの公開により結果が変わる．このため検査ログにデータベースのコミットSHAを書く．

### 2.2 判定

| 結果 | 条件 | 終了コード |
|---|---|---|
| `failed` | 脆弱性（`vulnerabilities`）が1件以上，または `unsound` の警告が1件以上，または例外記録が不正・期限切れ | 1 |
| `passed` | 上記がない | 0 |
| `not_run` | `cargo-audit` がない，lockfileがない，`cargo-audit` がJSONの報告を返さない（データベースの取得失敗等） | 2 |

- `unmaintained`（保守終了）・`yanked`（取り下げ）・その他の警告は表に出すが失敗にしない．週次の結果確認（§2.3）で §5 の手順により評価する．保守終了は直ちに悪用可能な欠陥を意味しないため，CIの恒常的な失敗を避ける（Issueのリスク「誤検知・対応不能なアドバイザリによるCIの恒常的失敗」）．
- `not_run` を成功として扱わない．CIでは終了コードが0以外になるためジョブは失敗する．
- ログは `target/ci-logs/security-audit.log`（gitの追跡対象外）．コミットSHA，日時（UTC），lockfileのSHA-256，`cargo-audit` の版，実行コマンド，advisory-dbのコミットSHA，検出の表，結果を書く．

### 2.3 CIの構成

| ワークフロー | 起動 | 内容 |
|---|---|---|
| `.github/workflows/security-audit.yml` | `develop`・`main` へのpush，pull request，**毎週月曜 03:17 UTC**（`schedule`），手動 | `scripts/ci/setup-rust.sh` → `install-cargo-audit.sh` → `audit.py`．ログを実行サマリとartifact `security-audit-log`（保存90日）に残す |
| `.github/workflows/security-audit-selftest.yml` | 同上（週次を含む） | `test_audit.py` の単体テスト，負例（§2.4）が終了コード1で `RUSTSEC-2021-0003` を報告すること，同じ負例が有効な例外記録で `passed` になること |
| `.github/workflows/security-action-pins.yml` | push，pull request，手動 | §3 の検査と単体テスト |

- 週次実行の理由: lockfileを変えなくても，新しいアドバイザリの公開で結果が変わるため．
- 事実（出典 [GH-EVENTS]）: `schedule` のワークフローは既定ブランチ（本リポジトリでは `develop`．2026-12-07に `gh repo view` で確認）の最新コミットで実行される．公開リポジトリで60日間活動がないと自動で無効になる．通知はcronの記述を最後に変更した利用者に送られる．
- 週次の失敗は通知を受けた担当者が §5 の手順で処理する．通知先は上記の仕様により，`security-audit.yml` のcron行を最後に変更した者になる．

### 2.4 負例

`scripts/security/tests/fixtures/vulnerable/` は `smallvec = "=1.6.0"` を指定したCargoパッケージで，`Cargo.lock` は `cargo generate-lockfile` で生成した．`smallvec` 1.0.0以上1.6.1未満には RUSTSEC-2021-0003（`SmallVec::insert_many` のバッファオーバーフロー）が登録されている（出典 [RUSTSEC-2021-0003]）．このパッケージはワークスペースのメンバーではなく（空の `[workspace]` を持つ），ビルドしない．`Cargo.lock` だけを検査する．

## 3. 外部アクションのSHA固定の検査

`scripts/security/check_action_pins.py` は `.github/workflows/` と `.github/actions/` の全YAMLの `uses:` を検査する．

| 参照 | 判定 |
|---|---|
| `./...`（ローカルのアクション・再利用ワークフロー） | 可 |
| `owner/repo[/path]@<40桁の小文字16進>` で，版のコメントがある | 可 |
| `docker://image@sha256:<64桁>` | 可 |
| タグ・ブランチ・短縮SHA・refなし，版のコメントがないSHA，digestのないdocker参照 | 不可（終了コード1） |

- 版のコメントは，`uses:` 行末の `# v4.2.2`，または `uses:` 行かそのステップの開始行（`- name:` 等）の直上のコメント行（`# actions/checkout v4.2.2`）のどちらかに書く．既存のワークフローは両方の書き方を使っている．
- 事実（出典 [GH-HARDENING]）: GitHubの文書は，サードパーティのアクションをフルレングスのコミットSHAで固定することを，アクションのリポジトリに裏口を加えられるリスクを下げる手段として挙げている．同文書は，SHAがフォークではなくアクションのリポジトリのものであることを確かめるよう勧めている．
- 未確認: 同文書は，ワークフローの依存のlockfileがSHA固定に代わる手段であるとも述べている（要約のみ確認．機能の詳細・提供状況は読んでいない）．採否は本Issueの範囲外とし，必要なら別Issueで調べる．
- アクションの更新手順: 新しい版のタグが指すコミットSHAを，アクションのリポジトリ（フォークではない）で確かめ（例: `gh api repos/<owner>/<repo>/git/ref/tags/<tag>`．注釈付きタグはタグオブジェクトをたどってコミットSHAを得る），SHAと版のコメントを同時に変更し，確認日をPRに書く．同じアクションを使う全ファイルを1つのPRで揃える．

## 4. 依存追加時のレビュー観点

`Cargo.lock` に外部のcrateが加わるPR（直接依存の追加と，推移的依存の増加の両方）では，PR本文に次の表を書き，実装担当と別のレビュー担当が確かめる．2026-12-07時点で外部のcrateへの依存はない（`Cargo.lock` はワークスペースの6パッケージだけ）．

| 観点 | 確認内容 | 確認方法の例 |
|---|---|---|
| 必要性 | 標準ライブラリ・既存の依存で代替できない理由．ターゲット（MCU）側の依存かホストツール側の依存か（ADR-0004，ADR-0005） | 設計文書・ADRへの参照 |
| 既知のアドバイザリ | §2 の検査が `passed`．警告（保守終了・取り下げ）があれば §5 で評価した結果 | `scripts/security/audit.py` のログ |
| 保守状況 | 最新リリースの日付，未解決のセキュリティ報告，保守者の数，RustSecの `unmaintained` 登録の有無 | crates.io，リポジトリ，RustSec |
| `unsafe` の量 | 依存crate（推移的依存を含む）の `unsafe` ブロック・関数の有無と量，その理由が文書化されているか | ソースを読む．補助として `cargo geiger` 等の集計ツールを使える（未導入・未評価．使った場合はツールと版を記録する） |
| 推移的依存 | 追加で入るcrateの数と，それぞれの上記観点 | `cargo tree -e normal`，`Cargo.lock` の差分 |
| 版の固定 | `Cargo.lock` をコミットし，CIが `--locked` で通ること | `scripts/ci/check.sh clippy test` |
| 取得元 | crates.io以外（git・path）から取得する場合はその理由 | `Cargo.lock` の `source` |
| ライセンス | E27-04の許可リストに従う（本書の範囲外） | E27-04の検査 |

判断の基準（例: 何件の `unsafe` まで許すか）は数値で固定しない．用途・代替手段との比較で判断し，判断と根拠をPRに残す．ターゲット側の依存はホストツール側より厳しく見る．

## 5. 検出時の対応手順

アドバイザリ検査が `failed` になった場合，または週次の結果に警告が出た場合は，次の順に処理する．記録はPRとPRコメントに残す（`AGENTS.md` §3）．

### 5.1 評価

1. アドバイザリのID・対象crate・影響を受ける版・修正版を確かめる（RustSecのページ，ログの表）．
2. 影響の有無を判断する: 該当する関数・機能を使っているか，ターゲット側かホストツール側か，テストやツールだけで使う依存か．判断は事実・推測・未確認を分けて書く．
3. `unsound`・脆弱性は原則として更新（§5.2）で解消する．更新できない場合だけ例外（§5.3）を検討する．

### 5.2 更新

1. 修正版へ更新する（`cargo update -p <crate> --precise <版>`，または `Cargo.toml` の要求版の変更）．推移的依存の場合は，依存元の更新や代替crateを検討する．
2. `scripts/ci/check.sh all` と `scripts/security/audit.py` をローカルで実行し，結果をPRに書く．
3. 依存を外す・別のcrateに替える場合は §4 の観点で再レビューする．

### 5.3 例外記録

更新できない（修正版がない，更新に大きな変更が要る）が影響がない・緩和できる場合に限り，`docs/security/advisory-exceptions.toml` に例外を記録する．

- 必須の項目: `id`（`RUSTSEC-YYYY-NNNN`），`crate`（名前@版），`reason`（影響がない理由または緩和策），`decided_by`（承認者．PRの作成者以外），`recorded`，`expires`（TOMLの日付），`tracking`（追跡するIssue・PR）．
- 有効期間は最長90日．期限切れ・項目不足・重複・不正なIDがあると検査は `failed` になり，再評価を強制する．
- 例外はレビュー済みのPRでだけ追加・延長する．延長時は §5.1 の評価をやり直し，結果をPRに書く．
- 不要になった例外（更新済み・依存の削除）は削除する．`cargo-audit` は無視したIDの該当有無を報告しないため，週次の結果確認と期限の到来時に人が確かめる．

### 5.4 その他

- 誤検知・データベースの取得失敗で `not_run` になった場合は，CIを再実行し，続く場合は原因をIssueに記録する．`not_run` を成功として扱わない．
- 本リポジトリの成果物の脆弱性を外部から受け付ける窓口（`SECURITY.md` 等）はE26-01・E21系の範囲であり，本書では定めない．

## 6. 検証の記録

2026-12-07，macOS 26.5（arm64），Python 3（`tomllib` を使うため3.11以上が必要），`cargo-audit` 0.22.2（ローカル導入済みのもの），advisory-db コミット `4e303291df2a8cec04bbd72212a43a2fc540b8f9`（1618件）で実行した．結果の詳細はPR本文に記録する．

| 確認 | コマンド | 結果 |
|---|---|---|
| 正例（ワークスペース） | `python3 scripts/security/audit.py` | `passed`，終了コード0（6パッケージ，検出なし） |
| 負例 | `python3 scripts/security/audit.py --lockfile scripts/security/tests/fixtures/vulnerable/Cargo.lock` | `failed`，終了コード1，`RUSTSEC-2021-0003`（smallvec 1.6.0）を報告 |
| 負例＋有効な例外記録 | 上に `--exceptions <一時ファイル> --no-fetch` を付けて実行 | `passed`，終了コード0 |
| 単体テスト | `python3 -m unittest discover -s scripts/security/tests -v` | 全件成功 |
| SHA固定 | `python3 scripts/security/check_action_pins.py` | 全ワークフローで問題0件，終了コード0 |

- 未実行: GitHub Actions上の3つのワークフロー（このアカウントのジョブにランナーが割り当てられず，2026-12-07時点で待機状態のまま進まない）．`schedule` による週次実行がGitHub上で起動することは，ワークフローの定義（cron）と出典 [GH-EVENTS] の仕様に基づく推測であり，実際の起動は未確認である．
- 未実行: CIでの `cargo install cargo-audit --version 0.22.2 --locked` によるビルド（ローカルでは導入済みのバイナリを使った）．
- 未確認: Ubuntu 24.04 ランナーでの `date -u -d '+30 days'`（GNU date）を使う自己テストの手順．ローカルのmacOSでは同等の一時ファイルを手で作って確認した．

## 7. 出典

- [GH-EVENTS] GitHub Docs, "Events that trigger workflows"（`schedule`）．https://docs.github.com/en/actions/writing-workflows/choosing-when-your-workflow-runs/events-that-trigger-workflows （確認日 2026-12-07．ページ内容の要約で確認）
- [GH-HARDENING] GitHub Docs, "Security hardening for GitHub Actions"．https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions （確認日 2026-12-07．ページ内容の要約で確認）
- [RUSTSEC-2021-0003] RustSec, "RUSTSEC-2021-0003: Buffer overflow in SmallVec::insert_many"．https://rustsec.org/advisories/RUSTSEC-2021-0003.html （確認日 2026-12-07．ローカルの `cargo audit` の出力でも同じIDと修正版 `>=1.6.1` を確認）
- cargo-audit（RustSec）．https://github.com/rustsec/rustsec/tree/main/cargo-audit （確認日 2026-12-07．オプションはローカルの `cargo audit --help`（0.22.2）で確認）
- cargo-audit の版と公開日: crates.io API https://crates.io/api/v1/crates/cargo-audit （確認日 2026-12-07）
- cargo-deny（E27-04で使用予定．本Issueでは未使用）．https://github.com/EmbarkStudios/cargo-deny （確認日 2026-12-07．本文は読んでいない）
