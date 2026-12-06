# 名称・商標・crate名の重複調査（KataDrive）

状態: 簡易調査（2026-12-07実施）．Issue E27-03（要求ID `GOV-03`）の成果物．仕様書§21の未決事項「クレート名・商標・名称重複は未調査」に対応する．

本書は法的意見ではない．商標の類否や侵害の判断は行っておらず，その判断には弁理士など専門家の確認が必要である．商標出願とcrate名の予約公開は本Issueの範囲外である（Non-goals）．

## 1. 結論と推奨

| 項目 | 結論 |
|---|---|
| 完全一致（`katadrive` / `KATADRIVE` / `KataDrive`）の衝突 | 調査した全データベースで**見つからなかった**（検索範囲は§3） |
| 類似名称 | 「KATA」単独や「KATA＋語」の商標は多数ある．このうちソフトウェア分野（第9類・第42類）で生きている登録・出願があり，特に The Linux Foundation 名義の「KATA」（米国，第9類，クラウド向けソフトウェア，Kata Containersに関連すると推測）が最も近い（§4） |
| **推奨** | **継続**．名称KataDriveとcrate名 `katadrive` を引き続き使用する．ただし，(a) 商用の提供や商標出願を行う前，(b) ロゴ・表記を「Kata」部分を強調する形に変える前，には**要専門家確認**とする（§5） |
| 改名 | 現時点では推奨しない．完全一致の先行例がなく，近い先行商標とは結合語としての外観・称呼・対象分野が異なるため（ただしこの評価は計画作成者の推測であり，法的判断ではない） |

## 2. 方法

- 検索日: すべて2026-12-07（日本時間）．
- 検索語: 完全一致 `katadrive`，表記揺れ `kata-drive` / `kata_drive` / `kata drive`，カナ表記「カタドライブ」，構成要素 `kata`．
- レジストリとGitHubは公開APIを `curl` / `gh api` で照会した．商標データベース（USPTO，TMview，J-PlatPat）はブラウザで検索画面を操作し，表示された件数と一覧を読んだ．
- J-PlatPat では，結果0件が検索の不具合でないことを確かめるため，必ずヒットする検索語（`?KATA?`，`?ドライブ`）を陽性対照として同じ手順で実行した．
- Web検索（WebSearch）は検索エンジンの結果要約のみを読んだ．個々のページの全文は読んでいない．

## 3. 検索記録

区分: **確認** = 2026-12-07に当該データベースへ直接照会し，結果を本人が読んだ．**要約のみ** = 検索エンジンの結果要約に基づく．

### 3.1 パッケージレジストリ・コード共有

| # | データベース | 検索語・照会先 | 結果（2026-12-07） | 区分 |
|---|---|---|---|---|
| R1 | crates.io | `GET https://crates.io/api/v1/crates/katadrive` | HTTP 404（未登録） | 確認 |
| R2 | crates.io | `.../crates/kata-drive`，`.../crates/kata_drive` | いずれもHTTP 404 | 確認 |
| R3 | crates.io | `GET https://crates.io/api/v1/crates?q=katadrive` | 0件 | 確認 |
| R4 | crates.io | `GET https://crates.io/api/v1/crates?q=kata` | 102件．`kata`（「Multi-project template applier with AI-delegated merge」，2026-05-04作成），`kata-rs`，`katac`（コーディング演習用CLI），`kata-tui` など．いずれも自動車・トレーサビリティ分野ではない | 確認 |
| R5 | npm | `GET https://registry.npmjs.org/katadrive`，`.../kata-drive` | いずれもHTTP 404 | 確認 |
| R6 | npm | `GET https://registry.npmjs.org/-/v1/search?text=katadrive` | 0件 | 確認 |
| R7 | PyPI | `GET https://pypi.org/pypi/katadrive/json`，`.../kata-drive/json`，`https://pypi.org/simple/katadrive/` | いずれもHTTP 404 | 確認 |
| R8 | RubyGems | `GET https://rubygems.org/api/v1/gems/katadrive.json`，`kata-drive` | いずれもHTTP 404 | 確認 |
| R9 | Docker Hub | `GET https://hub.docker.com/v2/users/katadrive/`，`kata-drive` | いずれもHTTP 404（同名の利用者・組織なし） | 確認 |
| R10 | Homebrew | `GET https://formulae.brew.sh/api/formula/katadrive.json`，`kata-drive` | いずれもHTTP 404 | 確認 |
| R11 | GitHub（利用者・組織） | `gh api users/katadrive` | HTTP 404（アカウント名 `katadrive` は未使用） | 確認 |
| R12 | GitHub（リポジトリ） | `gh api "search/repositories?q=katadrive"` | 1件．本プロジェクトの `yukiharada1228/katadrive` のみ | 確認 |
| R13 | GitHub（リポジトリ） | `gh api "search/repositories?q=kata-drive"` | 427件．「Device-Driver-Kata」などコーディング演習（kata）と「driver」を含むものが中心で，KataDriveという名称のプロジェクトは見当たらない（先頭30件を確認） | 確認 |
| R14 | GitHub（リポジトリ） | `gh api "search/repositories?q=%22kata+drive%22"` | 9件．Katanaロボットアームのドライバ等で，同名のものはない | 確認 |

### 3.2 公開商標データベース

| # | データベース（地域） | 検索条件 | 結果（2026-12-07） | 区分 |
|---|---|---|---|---|
| T1 | USPTO Trademark Search（米国）<https://tmsearch.uspto.gov/> | Wordmark，`katadrive` | 「No results found」（生存・死亡とも0件） | 確認 |
| T2 | 同上 | Wordmark，`katadrive*` | 「No results found」 | 確認 |
| T3 | 同上 | Wordmark，`kata drive`（語のOR検索として扱われる） | 7,200件（Live 1,997，Dead 5,203）．先頭は「KATA」単独の商標で，`KATADRIVE` や `KATA DRIVE` という商標は表示されなかった．ただし全件は確認していない | 確認（先頭部分のみ） |
| T4 | 同上 | Wordmark，`kata` | 107件．表示された先頭50件のうち第9類・第42類・第12類に関わるものを§4に記録した．残り57件は未確認 | 確認（先頭50件） |
| T5 | TMview（EUIPO，EU加盟国官庁，日本国特許庁ほか参加官庁の横断検索）<https://www.tmdn.org/tmview/> | 商標名・部分一致，`katadrive` | 0件（「行が見つかりません」）．1回目はサーバ側エラーが同時に出たため再実行し，2回目はエラーなしで0件 | 確認 |
| T6 | 同上 | 商標名・部分一致，`kata drive` / `kata-drive` | 2件．フランスの「BODY-FIT, BODY-DRIVE, … BODY-KATA …」（第41類，終了），日本の自動車教習所関連の標章（第35類，期限切れ）．いずれもKataDriveとは無関係 | 確認 |
| T7 | 同上 | 商標名・部分一致，`kata` | 49,580件．先頭30件のみ確認．各国に第9類の「KATA」がある（例: Videndum Media Solutions のカメラバッグ等のブランドと推測されるもの，中国・韓国・豪州の登録） | 確認（先頭30件） |
| T8 | J-PlatPat 商標検索（日本）<https://www.j-platpat.inpit.go.jp/t0100> | 出願・登録情報，商標(検索用) `?KATADRIVE?` | 0件 | 確認 |
| T9 | 同上 | 商標(検索用) `?カタドライブ?` | 0件 | 確認 |
| T10 | 同上 | 称呼(単純文字列検索) `?カタドライブ?`，`カタドライブ` | いずれも0件 | 確認 |
| T11 | 同上（陽性対照） | 商標(検索用) `?KATA?` / 称呼 `?ドライブ` | 814件 / 1,374件．検索自体は機能している | 確認 |

EUIPOの独自検索（eSearch plus）は個別には照会していない．TMviewはEUIPOのデータを含む横断検索であるため，EU商標はT5〜T7で代替した（TMviewの注記どおり，これは正式な登録簿ではない）．

### 3.3 Web上の同名・類似名称（自動車・ソフトウェア分野）

| # | 検索語 | 結果の要約（2026-12-07） | 区分 |
|---|---|---|---|
| W1 | `"KataDrive"` | KataDriveという製品・企業・プロジェクトは見つからなかった．似た名称として Katasi（運転中の注意散漫防止製品），Warframe の「K-Drive」，Cata Global（送迎アプリ）が挙がった | 要約のみ |
| W2 | `"Kata Drive" automotive OR software` | 同名のものはない．RTI Connext Drive，NVIDIA DRIVE，Drako DriveOS など「Drive」を含む車載ソフトウェア製品が挙がった | 要約のみ |
| W3 | `KATADRIVE trademark` | KATADRIVEの記録はない．類似として KEDRIVE（米国出願79417430，産業機械），K-DRIVE（米国79342967，STX Engine，第7・12・42類と要約に記載），CATDRIVE（米国87288563，死亡）が挙がった．これらは本人がUSPTOで個別に開いて確かめてはいない | 要約のみ |
| W4 | `Kata Containers trademark OpenInfra Foundation Linux Foundation` | OpenInfraの商標ポリシーでは同財団の商標は OpenStack Foundation d/b/a Open Infrastructure Foundation が保有するとされる．OpenInfra Foundation は Linux Foundation に加わった．Kata Containers 4.0 でRust製ランタイムに言及した報道がある | 要約のみ |
| W5 | `KataOS Google embedded operating system Rust` | Google が2022年に発表した，seL4上のRust製組込みOS「KataOS」がある（実験段階と報じられている） | 要約のみ |
| W6 | ドメイン（参考） | `dig NS katadrive.com / .dev / .jp` はNXDOMAIN．`.io` `.org` もNSなし．DNS上は未使用だが，未登録であることまでは確かめていない | 確認（DNSのみ） |

## 4. 類似名称の一覧と評価

USPTO（T4）で確認した，第9類（ソフトウェア等）・第42類（SaaS等）・第12類（乗物）に関わる「KATA」を含む主な記録．状態は2026-12-07時点の一覧表示による．

| 商標 | 番号 | 状態 | 区分・指定商品（一覧の抜粋） | 名義 |
|---|---|---|---|---|
| KATA | 87839921 | LIVE / REGISTERED | 009: Downloadable computer software for securing cloud computing... | The Linux Foundation |
| KATA | 87697666 | DEAD / ABANDONED | 009: Downloadable computer software platforms for creating,... | OpenStack Foundation |
| KATA | 98414296 | LIVE / PENDING | 009, 010, 041, 042: 医療用ソフトウェア | VisionHealth GmbH |
| KATA | 99865688 | LIVE / PENDING | 042: SaaS | Notice Ninja, Inc. |
| KATA | 99932036 | LIVE / PENDING | 009, 042: センサー付き機器 | Ommo Technologies, Inc. |
| KATA | 99477514 | LIVE / PENDING | 012: ドローン | Zhejiang kata technology co., Ltd. |
| KATA | 97405053 | LIVE / REGISTERED | 027: 自動車用フロアマット | KATA VIETNAM TRADING COMPANY LIMITED |
| SATLYS KATA | 88248460 | LIVE / REGISTERED | 009, 035, 042: 通信機器（ゲートウェイ等） | Toshiba Digital Solutions Corporation |
| KATA FRIENDS | 50119054 | LIVE / PENDING | 042: SaaS | Woan Technology (Shenzhen) Co., Ltd. |
| CARD KATA | 90633286 | LIVE / REGISTERED | 009, 041: ゲームソフトウェア | Hands-On Games, LLC |

評価（推測を含む．法的判断ではない）:

- **最も注意すべき先行例は Kata Containers 系の「KATA」**（87839921）．名義がThe Linux Foundationで，指定商品がクラウド向けのセキュリティソフトウェアであることから，Kata Containersに関するものと推測する（名義と指定商品の一覧表示から推測．登録内容の全文は読んでいない）．Kata Containersは同じRustエコシステムで知られたOSSであり，名称の想起は起こり得る．一方，KataDriveは開発支援ツール（トレーサビリティ・影響分析）であり，コンテナ・仮想化の分野とは異なる．
- **Google KataOS** は製品名として知られているが，USPTOの `kata` 先頭50件には現れなかった．商標登録の有無は未確認．
- 「Drive」は車載ソフトウェアで広く使われる語（NVIDIA DRIVE，RTI Connext Drive 等）であり，それ自体の識別力は弱いと推測する．
- 「kata」はソフトウェア開発で「コード・カタ（練習課題）」の意味で一般的に使われ，crates.io・GitHubに多数ある．この意味の一般性は，特定の主体との混同を弱める方向に働くと推測するが，専門家の判断を得ていない．

## 5. 推奨の詳細

1. **継続**: 名称KataDrive，crate名・リポジトリ名 `katadrive` を継続して使用する．完全一致の衝突は調査範囲で見つからなかった（R1〜R14，T1〜T11）．
2. **表記の扱い**: 一語の「KataDrive」として表記し，「Kata」部分だけを強調したロゴや略称（例: 「Kata」単独）を使わない．Kata Containers / KataOSとの関係があるかのような表現をしない．
3. **要専門家確認とする時点**: 次のいずれかの前に，弁理士等による商標調査（類似称呼検索，区分第9類・第42類の審査基準に沿った類否判断）を受ける．
   - 商用での提供，有償サポート，製品名としての外部発表
   - 商標出願（本Issueの範囲外）
   - ロゴ・表記の変更
4. **crate名の予約**: `katadrive` は2026-12-07時点で未登録（R1）．予約公開は本Issueの範囲外であり，プロジェクトオーナーの承認後に別途行う（crates.ioの名前は先着順であり，公開までに他者が取得する可能性がある点はリスクとして残る）．
5. **改名の判断基準**: 再調査で次のいずれかが見つかった場合は改名を検討する．(a) `KATADRIVE` または称呼「カタドライブ」の第9類・第42類の先行商標，(b) 同名の自動車・開発支援ツール，(c) 専門家が類似と判断した先行商標．

## 6. 未確認事項と既知の制限

- 簡易検索であり，類似商標を見落とす可能性がある（IssueのRisksに記載のとおり）．特に称呼の類似検索（J-PlatPatの「称呼(類似検索)」），図形商標，区分・類似群コードを指定した検索は行っていない．
- USPTOの `kata` は107件中先頭50件，TMviewの `kata` は49,580件中先頭30件しか確認していない．
- EUIPO eSearch plus，WIPO Global Brand Database，中国（CNIPA）・韓国の個別データベースは直接照会していない．
- 商標の状態は各データベースの一覧表示に基づく．個々の登録の全文（指定商品の全体，権利者の変更）は読んでいない．87839921がKata Containersに関するものかどうかは推測である．
- Web検索（W1〜W5）は結果要約のみに基づく．非公開の社内製品名や未出願の名称は調べられない．
- ドメインはDNS応答のみ確認し，WHOISでの登録状況は確認していない．
- 本書は法的助言ではなく，商標の類否・侵害の有無を判断していない．

## 7. 再実行の手順（Verification Plan用）

別担当が1件を再実行して結果を照合する際は，次のいずれかを使う．結果は時間とともに変わり得るため，再実行日を併記する．

```sh
# R1: crates.io（期待: 404）
curl -s -o /dev/null -w '%{http_code}\n' -A 'name-check' https://crates.io/api/v1/crates/katadrive

# R3: crates.io 検索（期待: 0）
curl -s -A 'name-check' 'https://crates.io/api/v1/crates?q=katadrive' | python3 -c 'import sys,json;print(json.load(sys.stdin)["meta"]["total"])'

# R12: GitHub リポジトリ検索（期待: 1件，yukiharada1228/katadrive）
gh api 'search/repositories?q=katadrive' --jq '.total_count, .items[].full_name'
```

商標データベース（T1，T5，T8）は画面操作が必要である．T1はUSPTO Trademark Searchで検索項目「Wordmark」に `katadrive` を入力して検索する．T8はJ-PlatPat商標検索で「出願･登録情報」を選び，商標(検索用)に `?KATADRIVE?` を入力して検索する．

## 出典（確認日はすべて2026-12-07）

- crates.io API: <https://crates.io/api/v1/crates/katadrive>，<https://crates.io/api/v1/crates?q=kata>
- npm registry: <https://registry.npmjs.org/katadrive>
- PyPI: <https://pypi.org/pypi/katadrive/json>
- RubyGems: <https://rubygems.org/api/v1/gems/katadrive.json>
- Docker Hub: <https://hub.docker.com/v2/users/katadrive/>
- Homebrew Formulae: <https://formulae.brew.sh/api/formula/katadrive.json>
- GitHub REST API（search/repositories，users）: <https://api.github.com/search/repositories?q=katadrive>
- USPTO Trademark Search: <https://tmsearch.uspto.gov/>
- TMview（EUIPO）: <https://www.tmdn.org/tmview/>
- J-PlatPat 商標検索: <https://www.j-platpat.inpit.go.jp/t0100>
- OpenInfra Foundation Trademark Policy（要約のみ）: <https://openinfra.org/legal/trademark-policy/>
- Linux Foundation「Open Infrastructure Foundation Board Announces Intent to Join the Linux Foundation」（要約のみ）: <https://www.linuxfoundation.org/press/open-infrastructure-foundation-board-announces-intent-to-join-the-linux-foundation>
- Kata Containers: <https://katacontainers.io/>（要約のみ）
- The Register「Google KataOS」（要約のみ）: <https://www.theregister.com/2022/10/17/google_kata_os/>
- Justia Trademarks「KEDRIVE 79417430」（要約のみ）: <https://trademarks.justia.com/794/17/kedrive-79417430.html>
- Markinton「K DRIVE 79342967」（要約のみ）: <https://markinton.com/trademark/k-drive-79342967>
