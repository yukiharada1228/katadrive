# 車載基盤OSS・AUTOSAR Rust連携の調査

状態: 調査結果（確認日 2026-12-07）．Issue E02-02（#37）の成果物．`docs/research/competitive-landscape.md` §2の初期調査を詳細化したもので，同文書への統合はE02-05で行う．

要求ID: RES-01（公開資料の調査で事実・推測・未確認を分離し，競合ごとに比較），NG-01（AUTOSAR全体の再実装をしない），INT-04（ツールチェーンとのSW-C/Runnable統合の実証．模擬RTEと区別）．

本書は公開資料だけを使った机上調査である．商用ツールは入手しておらず（E03-03の範囲），実行・測定は一切していない．AUTOSAR文書の原文は転載せず，要約と出典のみを示す（利用条件の扱いはE27-02で確定する）．

## 読み方

各記述に根拠の区分を付ける．

| 区分 | 意味 |
|---|---|
| **一次確認** | 一次資料（公式PDF，リポジトリのメタデータ，公式ページ本文）を2026-12-07に取得し，該当箇所を自分で読んだ．取得方法を出典欄に示す |
| **公式ページ要約** | 公式ページを取得したが，内容の把握は取得ツールによる要約に依存している．原文の該当文を逐語では確認していない |
| **検索要約のみ** | Web検索結果の要約しか読めていない．ページ本文は取得していない，または取得に失敗した |
| **ベンダー発表** | 出典が当事者（製品を売る企業やその提携先）の発表・ブログ・製品ページであり，第三者による裏付けを確認していない |
| **推測** | 上記の事実から本書の作成者が導いた解釈．事実として扱わない |
| **未確認** | 調べたが確認できなかった，または調べていない |

KataDriveとの関係は次の3区分で示す．

- **競合**: KataDriveが提供しようとする機能と同じ層・同じ目的を持つ
- **補完**: KataDriveが利用する，接続する，または統合実証の対象にできる
- **無関係**: 層または目的が異なり，KataDriveの計画に直接影響しない

## 0. 結論の要約

1. **AUTOSAR Classic Platform（CP）向けのRust文書は，R24-11とR25-11の公開標準には見当たらなかった**（一次確認．CPのリリース概要文書に「Rust」の語が出現しないことを確かめた）．Rust関連の公開標準文書はAdaptive Platform（AP）向けの説明文書（Document ID 1079）のみで，R23-11で初版，R24-11とR25-11は「内容変更なし」の改版である（一次確認）．
2. Classic上のRust利用は，**RTE・BSW・MCALをCのまま残し，SW-CのRunnableをRustで書いてRTEのC APIへFFIで接続する**構成が商用ベンダー各社から発表されている．この構成の実績・安全面の主張はすべて**ベンダー発表のみ**が根拠であり，第三者による検証は見つからなかった（§3）．
3. 車載基盤OSSのうち，Eclipse S-COREは高性能ECU向けのOS上の基盤（ミドルウェア層），Eclipse OpenBSWはマイコン向けのC++製BSWでAUTOSARのBSW/RTEを含まない．いずれもKataDriveが対象とするアプリ層の判断ロジックや開発支援（意味的依存グラフ・影響分析）とは層が異なる．ただしS-COREのdocs-as-code（要求追跡）は開発支援の層で重なる可能性があり，E02-03で比較する．
4. KataDriveはRTE/BSW/OSを作らない（NG-01）．Classic統合の方式（C shim，FFIの隔離）も既知で独自性はない．KataDriveの位置は，**アプリ層の純粋な判断ロジック，標準非依存のC ABI境界，証拠レベルを区別した統合手順と証跡，および開発支援**に限定する（§5）．
5. 実際のベンダーRTEでの統合（INT-04，証拠レベルL2以上）には商用ツールが必要で，入手経路はE03-03で調べる．OSEK/VDX風のOSSスタック（Trampoline等）は代替の統合実証先になり得るが，それは「AUTOSAR互換」の証拠ではない（§4）．

## 1. AUTOSARのRust関連文書の有無と版

### 1.1 文書の有無

| 対象 | 文書 | 版 | 存在 | 確認方法 | 区分 |
|---|---|---|---|---|---|
| AP | Explanation of ARA Applications in Rust（AUTOSAR_AP_EXP_ARARustApplications，Document ID 1079） | R23-11（2023-11-23，初版） | あり | R23-11のPDFのURLがHTTP 200を返すことを確認 | 一次確認（存在） |
| AP | 同上 | R24-11（2024-11-27，内容変更なし） | あり | PDFのURLがHTTP 200．R25-11版の変更履歴に記載 | 一次確認 |
| AP | 同上 | R25-11（2025-11-27，内容変更なし） | あり | PDF（42ページ）を取得し，表紙の文書情報と変更履歴を読んだ．AP R25-11リリース概要の文書一覧にも掲載され，変更点は「内容変更なし」 | 一次確認 |
| CP | Rustを題材とする文書 | R24-11 | **見当たらない** | CPリリース概要（AUTOSAR_CP_TR_ReleaseOverview，47ページ）を取得し全文をテキスト化して「Rust」を単語として検索．0件 | 一次確認（リリース概要の範囲） |
| CP | Rustを題材とする文書 | R25-11 | **見当たらない** | CPリリース概要（52ページ）について同上．0件．同文書は「CP EXP」「CP SWS」等で始まる文書名の行を494行含み，その中にRustを含む名前はない | 一次確認（リリース概要の範囲） |
| CP | 推測したURL（R24-11/CP/AUTOSAR_CP_EXP_RustApplications.pdf） | R24-11 | HTTP 404 | 命名規則からの推測URL．不在の補助的な傍証にすぎない | 一次確認（弱い傍証） |
| 共通 | AUTOSARの作業部会WG-SAF内のRustサブグループ | 2022-04-06のニュース | あり | 2022年4月に機能安全作業部会（WG-SAF）内にサブグループを設け，AP向けのRust利用の説明と，Rustのコーディング指針の案の2文書を作るとの告知．Classicへの言及はない | 公式ページ要約 |
| 共通 | WG-SAF-Rustの活動をClassicへ広げるという記述 | — | 未確認 | 既存の初期調査（competitive-landscape.md §2）は二次情報として記録していたが，今回の確認ではAUTOSARの一次資料で裏付けられなかった | 未確認 |
| 外部 | SAE JA1020（SAfEr Rust Task Forceの推奨事項の草案） | 草案 | 草案の存在のみ | SAE会員でないと閲覧できないとの記述を検索で見た | 検索要約のみ |

確認コマンドと結果（2026-12-07）．PDFはリポジトリに置かず，作業用ディレクトリにだけ保存した．再現時の照合用にSHA-256を記す．

```sh
# 存在確認（HTTPステータス）
curl -s -o /dev/null -w "%{http_code}\n" -I -L https://www.autosar.org/fileadmin/standards/R23-11/AP/AUTOSAR_AP_EXP_ARARustApplications.pdf  # 200
curl -s -o /dev/null -w "%{http_code}\n" -I -L https://www.autosar.org/fileadmin/standards/R24-11/AP/AUTOSAR_AP_EXP_ARARustApplications.pdf  # 200
curl -s -o /dev/null -w "%{http_code}\n" -I -L https://www.autosar.org/fileadmin/standards/R25-11/AP/AUTOSAR_AP_EXP_ARARustApplications.pdf  # 200
curl -s -o /dev/null -w "%{http_code}\n" -I -L https://www.autosar.org/fileadmin/standards/R24-11/CP/AUTOSAR_CP_EXP_RustApplications.pdf      # 404
# CPリリース概要に「Rust」が単語として現れるか
pdftotext R25-11_CP_AUTOSAR_CP_TR_ReleaseOverview.pdf - | grep -wic rust   # 0
pdftotext R24-11_CP_AUTOSAR_CP_TR_ReleaseOverview.pdf - | grep -wic rust   # 0
# 参考: AP R25-11リリース概要には「AP EXP ARARustApplications」が文書一覧と変更点（内容変更なし）に出現する
```

| ファイル（取得元URLの末尾） | SHA-256 |
|---|---|
| R25-11/AP/AUTOSAR_AP_EXP_ARARustApplications.pdf | `275bf5dc4ca78b7e3c0e2d7d67bba966acdc058339588b762c27a0e9573c0e00` |
| R25-11/AP/AUTOSAR_AP_TR_ReleaseOverview.pdf | `9c83bd983a006ccb72db77db171c5d313e116d5dc86ee7d1db5b6e2bd58b5b3d` |
| R25-11/CP/AUTOSAR_CP_TR_ReleaseOverview.pdf | `f13582ce582e117476250e23e23428616e08370d00c0fa96db7567874f236a74` |
| R24-11/CP/AUTOSAR_CP_TR_ReleaseOverview.pdf | `1dbf779fd3c303c1941a30f94606f44f54d5a0b7016e4022dfb76c801597633a` |

解釈と限界:

- **事実**: CPのR24-11・R25-11のリリース概要文書には，Rustという語が一度も出てこない．AP向けのRust説明文書はR23-11以降3版あり，R24-11以降は内容が変わっていない．
- **推測**: R25-11時点で，Classic向けのRust文書は公開標準として発行されていない．Classic上でRustを使う方法は，標準のRTEのC APIをFFIで呼ぶ実装上の工夫として扱われている．
- **未確認**: (a) CPの各仕様書本文（SWS RTE等）にRustへの言及があるか（本文検索はしていない）．(b) R25-11より後の版，非公開の作業文書，会員向け資料の状況．(c) R25-11のリリース告知（2025年12月のリリースイベント）でRustが話題になったか．

### 1.2 AUTOSAR CPの構成要素とRust連携の接点

AUTOSAR CPの用語（SW-C，RTE，Runnable，ARXML，BSW）とRust連携の接点を，公開されている業界記事から整理する．仕様書の原文は参照していない．

| 要素 | Rust連携で起きること（公開資料の記述） | 区分 |
|---|---|---|
| SW-C / Runnable | Runnableの本体をRustで実装し，静的ライブラリとしてビルドしてCのオブジェクトとリンクする例がある（Intellias．HighTecのRustコンパイラでSW-Cをビルドし，BSWはTASKINGコンパイラでビルドしてリンク．対象はAURIX TC375） | ベンダー発表 |
| RTE | RTEは生成されたCのままで，RTEの読み書きAPIとRunnableの宣言をbindgenでRustのFFI宣言にする例がある．Runnableのインターフェース生成にはVector DaVinci Developerの設定を使ったと記述されている | ベンダー発表 |
| unsafeの隔離 | 生成したFFI宣言を低レベルのbindings crateに分け，アプリケーションのロジックをunsafeなしに保つ構成が推奨されている | ベンダー発表（Intellias，検索要約のみ） |
| ARXML | Rustからの読み書きにはOSSのcrate（autosar-data）がある（§2）．ARXMLのスキーマや仕様由来のデータをリポジトリに置けるかはE27-02で判断する | 一次確認（crateの存在とライセンス） |
| BSW / MCAL / OS | 商用の構成ではCのまま残す．Rust化の対象はアプリ層のSW-C | ベンダー発表 |
| 仮想ECU | ARXMLから仮想化したRTEを生成し，Rust SW-Cを載せてPC上でシミュレーションできるとする商用製品がある（Synopsys Silver） | ベンダー発表（検索要約のみ） |

推測: 公開情報の範囲では，ClassicのRust連携は「RTEのC APIへのFFI＋Rustで書いたSW-C」という一つの方式に収束している．仕様書§6のC shim方式もこの方向であり，方式自体に新規性はない．

### 1.3 AUTOSAR文書の利用条件（要約）

R25-11のAP Rust説明文書の免責条項を読み，要旨を次のように理解した（原文は転載しない）．AUTOSARの他の文書にも同じ条項があるかは個別に確認していない．

- 文書は情報提供のみを目的とし，利用についてAUTOSARと寄与企業は責任を負わない
- 内容は著作権等で保護され，商業的な利用には権利のライセンスが必要とされる
- 情報提供目的に限り，無改変での複製が認められている．それ以外の目的では出版者の書面による許可が必要とされる
- 「AUTOSAR」の語とロゴは登録商標とされる

含意（推測）: 本リポジトリには要約と出典URLだけを置き，PDF・抜粋・ヘッダ・スキーマは置かない．具体的な可否はE27-02で確定し，必要なら専門家に確認する．

## 2. プロジェクト・製品の比較

RES-01の比較観点（対象層，ライセンス，実行時コスト，検証，統合，保守）に沿って整理する．「実行時コスト」は本調査では一切測定していない．資料に記述があればそれを要約し，なければ「未確認」とした．

### 2.1 車載基盤OSS

| プロジェクト | 対象層 | ライセンス | 実行時コスト | 検証・安全の位置づけ | 統合 | 保守 | KataDriveとの関係 | 根拠 |
|---|---|---|---|---|---|---|---|---|
| Eclipse S-CORE | 高性能ECU向けの基盤．OSの上のミドルウェア層（通信，永続化，ログ，ライフサイクル等のモジュール）．ADAS等の安全関連領域を対象とする記述 | 本体リポジトリ（eclipse-score/score）はApache-2.0（GitHub API）．公式サイトのフッタはEPL-2.0にリンクしている．モジュールごとのライセンスは未確認 | 未確認 | 各リリースは品質管理（QM）水準で，安全認証済みではないと明記．v1.0は「安全認証可能な状態へ向けた段階」と位置づけられ，2026年12月が目標とされている | Bazelによるビルド．QNX 8への対応記述あり．C++とRustの両方のAPIを目指し，Ferroceneの統合を計画（0.6の記述） | 活発（0.5: 2025-11-06，0.7: 2026-05-12，0.9: 2026-09-07，0.10: 2026-11-03．0.6.0は取り下げ）．本体リポジトリの最終push 2026-12-04 | **無関係**（実行基盤の層）．ただし開発支援のdocs-as-code（要求追跡）は**競合**候補としてE02-03で比較する | 公式ページ要約，一次確認（GitHub API） |
| Eclipse OpenBSW | マイコン向けの基本ソフトウェア（BSW）．C++（C++14まで） | Apache-2.0（GitHub APIとプロジェクトページ）．一部のファイルは異なる条件の可能性があり，ファイルヘッダとNOTICEを参照するよう記載 | 未確認 | 未確認 | NXP S32K148とPOSIX（SocketCANによるCAN/UDS）．STM32はCIバッジの記述のみ | Eclipseでインキュベーション中．最終push 2026-12-03 | **補完**（AUTOSARを使わないマイコン向けスタックとして，L2に届かない場合の統合実証先の候補．AUTOSAR互換の証拠にはならない） | 公式ページ要約，一次確認（GitHub API） <!-- claims-allow: CLM-AUT-03 理由: 第三者製品・文献の公開情報の要約，または否定の文脈であり，本OSSの主張ではない --> |
| （OpenBSWとAUTOSAR） | AUTOSARのBSWとRTEは，AUTOSARのライセンス条件のためプロジェクトに含めないとの記述（ガバナンスページ）．任意で軽量なICC1相当のAUTOSAR層を追加できるとの記述（公開時の告知） | — | — | — | — | — | — | 検索要約のみ（ガバナンスページと告知記事は本文を取得していない．告知記事はHTTP 403） |
| （OpenBSWとRust） | Rustの採用を評価中で，将来対応予定との記述（公開時の告知）．リポジトリにCargoのファイルがあるが，用途はREADMEに説明がなく未確認 | — | — | — | — | — | — | 検索要約のみ，公式ページ要約 |
| Veecle OS | アクターベースのRust実行時フレームワーク．OS抽象化層（OSAL）でFreeRTOS，Embassy，std（Linux）上に載る | Apache-2.0（GitHub API） | 未確認 | 未確認 | crate（veecle-os 0.1.0，2025-09-16） | 最終push 2026-08-10 | **無関係**（実行基盤．KataDriveの判断ロジックは特定の実行基盤に依存しない．将来の実行例の候補にはなり得る） | 一次確認（GitHub API），公式ページ要約（docs.rs） |
| veecle-pxros | HighTecのPXROS-HRカーネル上でRustを書くための実行時（Infineon AURIX） | Apache-2.0（GitHub API） | 未確認 | 未確認 | AURIXとHighTecのツールチェーンが前提 | 最終push 2026-05-29 | **無関係**（特定ターゲット向け） | 一次確認（GitHub API） |
| autosar-data | ARXMLを読み書きするRust crate | crateのCargo.toml（0.21.2）は「MIT OR Apache-2.0」．GitHubリポジトリのメタデータはApache-2.0と表示．最新版0.23.0のライセンス表記は未確認 | ホスト上のツール．該当しない | 未確認 | Rustから直接利用 | 最終push 2026-12-06 | **補完**（ARXMLの読み取り・生成を行う場合の第一候補．ARXML生成は仕様書§6のとおりライセンス確認後．仕様データを同梱しているかはE27-02で確認） | 一次確認（GitHub API），検索要約のみ（Cargo.toml） |

### 2.2 商用のRust統合（ベンダー発表）

この節の項目は，§3で「ベンダー発表のみが根拠」として再掲する．

| 製品・発表 | 対象層 | ライセンス | 実行時コスト | 検証・安全の主張 | 統合 | 保守 | KataDriveとの関係 | 根拠 |
|---|---|---|---|---|---|---|---|---|
| HighTec Rustコンパイラ | ツールチェーン（LLVMベース）．Infineon AURIX，STのArmベースのStellar，Armマイコン | 商用．30日の評価ライセンスがあると記載 | 未確認 | ISO 26262 ASIL Dで適格性評価済みとベンダーが主張．版番号の記載なし | Rust SW-CをRTEの上で動かし，既存のC製ClassicスタックとHighTecのツールでリンクできると記載．Vector，Elektrobit，ETASを提携先として列挙 | 未確認 | **補完**（MCU選定・ツールチェーン候補．E04-03） | ベンダー発表（製品ページ） <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品・文献の公開情報の要約，または否定の文脈であり，本OSSの主張ではない --> |
| Vector MICROSAR Classic Safe＋HighTec | Classic BSW（C）＋Rust SW-C | 商用 | 未確認 | 両社ともISO 26262 ASIL Dで認証済みと発表．第三者の評価・測定結果は示されていない | AURIX TC3x/TC4xでRustアプリケーションをC製BSWと統合したと発表（2024-08-06） | 未確認 | **補完**（L2統合先の候補．統合層ではKataDriveは競合しない） | ベンダー発表（HighTecのブログ．報道は二次情報） <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品・文献の公開情報の要約，または否定の文脈であり，本OSSの主張ではない --> |
| Elektrobit EB tresos AutoCore＋Ferrocene | Classic BSW（C）にRustのバインディングとClippyの支援を追加 | 商用（BSW）．Ferroceneは別製品 | 未確認 | ASIL-Dの機能安全を維持できる，チームで生産性向上があったとElektrobitが主張．根拠データは示されていない | C/Rustの言語バインディング（2024-10-30発表） | 未確認 | **補完**（L2統合先の候補） | ベンダー発表 |
| ETAS（RTA-CAR） | Classic BSW | 商用 | 未確認 | 未確認 | HighTecの製品ページが提携先としてETASを挙げているのみ．ETAS自身のRust対応の発表は見つからなかった | 未確認 | **補完**（候補．対応有無は未確認） | ベンダー発表（第三者企業による言及のみ） |
| Intellias＋HighTecのデモ | Rust SW-C（Runnable）の移行例 | 該当なし（デモ） | 未確認 | 未確認 | AURIX TC375，Vector Classicスタック，bindgenによるFFI，HighTecのRustコンパイラで静的ライブラリ化しTASKINGでリンク．超音波センサのSW-CをCからRustへ置き換えたと記述 | 該当なし | **補完**（方式の参考．C shim方式が既知であることの根拠） | ベンダー発表（提携企業の記事） |
| Synopsys Silver（仮想ECU） | 仮想ECU．ARXMLから仮想RTEを生成しRust SW-Cをシミュレーション | 商用 | 未確認 | 未確認 | Synopsysが「AUTOSAR WG-SAF-Rustに参加している」とも記述 | 未確認 | **補完**（L3の候補．E03-03） | ベンダー発表（検索要約のみ） |
| Ferrocene | 適格性評価済みとされるRustツールチェーン | 商用サポート付き．ツールチェーン自体はOSSとの記述（検索要約のみ） | 未確認 | 詳細は `competitive-landscape.md` §4 | — | — | **補完**（将来の移行先．E04-03） | `competitive-landscape.md` §4を参照．本Issueでは再確認していない <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品・文献の公開情報の要約，または否定の文脈であり，本OSSの主張ではない --> |

### 2.3 その他（AUTOSARの文書）

| 対象 | 対象層 | 利用条件 | KataDriveとの関係 | 根拠 |
|---|---|---|---|---|
| AP「Explanation of ARA Applications in Rust」 | Adaptive Platformのアプリケーション（ARA API）をRustで書くためのプログラマ向けインターフェース案の説明 | §1.3の免責条項 | **無関係**（KataDriveの初期対象はClassicのアプリ層．Adaptive対応は計画にない） | 一次確認（PDFの表紙・変更履歴・目次の範囲．本文の内容は読み込んでいない） |

## 3. ベンダー発表のみが根拠の項目

次の項目は当事者の発表・ブログ・製品ページ以外に根拠を見つけられなかった．KataDriveの文書で引用するときは「〜と発表されている」と書き，事実として扱わない．報道記事（eeNews Europe等）は発表の転載と判断し，独立した裏付けとして数えていない．

| ID | 主張 | 発表元 | 確認できなかったこと |
|---|---|---|---|
| V-01 | HighTecのRustコンパイラがISO 26262 ASIL Dで適格性評価済み | HighTec | 評価機関の証明書，対象版，対象ターゲット，適用条件 <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品・文献の公開情報の要約，または否定の文脈であり，本OSSの主張ではない --> |
| V-02 | Rust SW-CをRTEの上で動かし，既存のC製Classicスタックとリンクできる | HighTec | 公開された再現可能な例，対象RTE・BSWの版 |
| V-03 | Vector・Elektrobit・ETASが提携先である | HighTec | ETAS自身による発表（見つからなかった） |
| V-04 | Vector MICROSAR Classic SafeとHighTecのRustでRustアプリケーションをC製BSWに統合した（2024-08-06） | Vector，HighTec | 第三者による評価，性能・メモリ使用量の測定値，デモの詳細 |
| V-05 | MICROSAR Classic SafeがISO 26262 ASIL Dで適格性評価済み | Vector（HighTecのブログ経由） | 証明書と適用条件 <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品・文献の公開情報の要約，または否定の文脈であり，本OSSの主張ではない --> |
| V-06 | EB tresos AutoCoreがRustを「第一級」に支援し，ASIL-Dの機能安全を維持できる．社内で生産性が向上した | Elektrobit | 生産性の測定方法とデータ，安全面の根拠 |
| V-07 | AURIX TC375で超音波センサのSW-CをRustへ移行し，bindgenのFFIとTASKINGリンクで統合した | Intellias（HighTecの提携先） | 公開コード，測定結果 |
| V-08 | 仮想ECU上でRust SW-Cを含むClassic ECUを検証できる | Synopsys | 製品文書での確認（検索要約のみ） |
| V-09 | 生成FFI宣言をbindings crateに隔離し，アプリケーションをunsafeなしに保つ構成 | Intellias | 実例のコード（方式の提案としては妥当と推測するが，実績は未確認） |

推測: Classic上のRust SW-Cという構成が商用で提供されていることは複数の当事者の発表で一致しているが，性能・安全面の主張はどれも独立に検証されていない．KataDriveの比較実験でこれらを前提にしない．

## 4. OSEK/Classic風のOSSスタック（統合実証の代替候補）

ベンダーRTE（L2）が入手できない場合の代替として，OSEK/VDXやAUTOSAR OSに近いAPIを持つOSSを調べた．これらで動かした結果は「AUTOSAR互換」「AUTOSAR準拠」の証拠にはならない（仕様書§6，E18-01）．L1（自作mock RTE）とも別のものとして，「OSEK風のOSS上での実行」と呼ぶ． <!-- claims-allow: CLM-AUT-01,CLM-AUT-03 理由: 第三者製品・文献の公開情報の要約，または否定の文脈であり，本OSSの主張ではない -->

| プロジェクト | 内容 | ライセンス | 保守 | 実証候補としての評価 | 根拠 |
|---|---|---|---|---|---|
| Trampoline | 小規模組み込み向けの静的RTOS．APIはOSEK/VDX OSとAUTOSAR OS 4.2に合わせたと記載 | GPL-2.0（GitHub API） | 最終push 2026-10-19 | OS層の候補．RTEはない．GPLのためKataDriveのリポジトリには取り込まず，別リポジトリ・別ビルドで扱う必要がある（推測．E27で確認） | 一次確認（GitHub API） |
| ERIKA Enterprise v3 | OSEK/VDX系のRTOS | GPLv2系＋リンク例外と商用ライセンス．例外の範囲について資料間で記述が食い違う | 公式リポジトリをGitHub APIで特定できなかった．保守状況は未確認 | 候補だが，ライセンスと保守状況の確認が先 | 検索要約のみ |
| autoas/as（Simple AUTOSAR Basic Software） | 個人が開発するClassic風のBSW一式 | GPLv3と商用のデュアルライセンス（LICENSEファイルを確認） | 最終push 2026-12-05 | BSW/RTE相当を持つ可能性があるが内容は未評価．AUTOSAR仕様との関係・権利関係は未確認で，E27-02の判断が必要 | 一次確認（ライセンスとpush日のみ） |
| Da-Vinci-Engineering/openAUTOSAR | 「AUTOSAR Classic Playground」と称するリポジトリ | GitHub APIでライセンスが検出されない（未確認） | 最終push 2022-05-29 | ライセンス不明のため候補から外す | 一次確認（GitHub API） |
| Eclipse OpenBSW | §2.1を参照．AUTOSARのBSW/RTEを含まない | Apache-2.0 | 活発 | ライセンス面では最も扱いやすい．ただしAUTOSARのRTE APIを持たないため，SW-C/Runnable統合の実証にはならない | §2.1 |

推測: INT-04が求める「特定のAUTOSAR ClassicツールチェーンとのSW-C/Runnable統合」は，上記のOSSでは代替できない．代替できるのは「C ABI境界が実際のRTOS上のタスクから呼べる」ことの確認までである．入手条件と到達見込みはE03-03で評価する．

## 5. KataDriveの位置づけ

層ごとに既存の担い手とKataDriveの役割を整理する．

| 層 | 既存の担い手（本調査の範囲） | KataDriveの役割 |
|---|---|---|
| アプリ層の判断ロジック（SW-Cの中身） | 各社のC/C++またはRust．商用ではRust SW-Cの例が発表されている | **作る**: 通常のRustのADTと純粋な遷移関数による判断ロジックの書き方と例題．独自フレームワークにしない（E07-05） |
| C ABI境界とC shim | 商用（HighTec，Vector，Elektrobit等）とIntelliasの例がFFI方式を示している | **作る（限定）**: 標準非依存のC ABI契約と異常系テスト．方式に新規性はないため，契約・テスト・証跡に価値を置く |
| RTE / BSW / OS / MCAL | AUTOSARベンダー，OpenBSW，Trampoline等 | **作らない**（NG-01）．統合対象としてのみ扱う |
| 実行基盤（高性能ECU・Rustランタイム） | S-CORE，Veecle OS | **作らない**．無関係 |
| ツールチェーン | HighTec，Ferrocene，rustc | **作らない**．選定条件として扱う |
| ARXML | 商用ツール，autosar-data | 必要になった場合のみ既存crateを使う．ライセンス確認が先 |
| 開発支援（追跡・影響分析・成果物生成） | S-COREのdocs-as-code，要求追跡OSS，商用ALM | **KataDriveの独自価値の候補**．既存技術との差はE02-03で検証する |
| 統合の証拠 | ベンダー発表は多いが，第三者の検証は見当たらない | **作る**: 証拠レベルL0〜L4を区別した記録（E18-01）．L0/L1をAUTOSAR互換と呼ばない |

INT-04への含意:

- L2（実際のベンダーRTE生成コードでのビルド）には，Vector・Elektrobit・ETAS等の商用ツールのいずれかが必要である（推測．各社の評価ライセンスの有無は未確認，E03-03）
- L1の自作mock RTEとL2の結果は記録上で区別する．OSEK風OSS上の結果はどちらとも別に記録する
- 商用各社のRust対応の発表があるため，KataDriveが「Classic上でRustを動かせる」ことを示しても差別化にはならない（推測）

## 6. 事実・推測・未確認の一覧（RES-01）

| 区分 | 内容 |
|---|---|
| 事実（一次確認） | AP Rust説明文書（ID 1079）はR23-11初版，R24-11・R25-11は内容変更なし．CPのR24-11・R25-11リリース概要に「Rust」の語はない．S-CORE本体・OpenBSW・Veecle OS・veecle-pxrosのリポジトリはApache-2.0，TrampolineはGPL-2.0，autoas/asはGPLv3と商用のデュアル．各リポジトリの最終push日は本文のとおり |
| 事実（公式ページ要約） | S-COREの各リリースはQM水準で安全認証済みではない．v1.0は2026年12月目標．OpenBSWはC++のマイコン向けBSWでインキュベーション中．WG-SAFのRustサブグループは2022年4月にAP向けの説明とコーディング指針案を目的に発足 |
| ベンダー発表 | §3のV-01〜V-09 |
| 検索要約のみ | OpenBSWがAUTOSARのBSW/RTEをライセンス条件のため含めないこと，Rust対応を評価中であること．ERIKA v3のライセンス．Synopsys Silverの機能．SAE JA1020の草案．autosar-data 0.21.2のライセンス表記 |
| 推測 | Classic向けRust文書はR25-11時点で公開標準にない．Classic上のRust連携はRTEのC APIへのFFIに収束している．C shim方式に新規性はない．OSEK風OSSはINT-04の代替にならない |
| 未確認 | CP仕様書本文でのRustへの言及．R25-11以降の版．S-COREの各モジュールのライセンス．ベンダー各社の評価ライセンスの条件．各製品の実行時コスト（全項目）．ETAS自身のRust対応．ERIKA v3の保守状況 |

## 7. 未確認事項と次のアクション

| 項目 | 担当Issue |
|---|---|
| AUTOSAR文書の利用条件の確定，リポジトリに置いてよいものの一覧，autosar-data等が仕様由来のデータを含むかの確認 | E27-02 |
| ベンダーの評価ライセンス・仮想ECU・OSEK風OSSでの代替実証の入手条件と到達見込み | E03-03 |
| S-CORE docs-as-codeと要求追跡OSSの詳細比較 | E02-03 |
| 本書の内容の `competitive-landscape.md` への統合と build/reuse/integrate 判断 | E02-05 |
| 証拠レベルの定義と表現ルール | E18-01 |
| 版・ライセンスの再確認（M3・M5・M7開始時） | 各Milestoneのゲート |

## 出典（確認日はすべて2026-12-07）

確認方法の記号: [PDF] PDFを取得して該当箇所を読んだ，[HTTP] HTTPステータスのみ確認，[API] GitHub APIでメタデータを取得，[頁] ページを取得し要約を読んだ，[検索] 検索結果の要約のみ．

AUTOSAR:

- [PDF] AUTOSAR AP EXP ARARustApplications R25-11: https://www.autosar.org/fileadmin/standards/R25-11/AP/AUTOSAR_AP_EXP_ARARustApplications.pdf
- [HTTP] 同 R24-11: https://www.autosar.org/fileadmin/standards/R24-11/AP/AUTOSAR_AP_EXP_ARARustApplications.pdf
- [HTTP] 同 R23-11: https://www.autosar.org/fileadmin/standards/R23-11/AP/AUTOSAR_AP_EXP_ARARustApplications.pdf
- [PDF] AUTOSAR AP TR ReleaseOverview R25-11: https://www.autosar.org/fileadmin/standards/R25-11/AP/AUTOSAR_AP_TR_ReleaseOverview.pdf
- [PDF] AUTOSAR CP TR ReleaseOverview R25-11: https://www.autosar.org/fileadmin/standards/R25-11/CP/AUTOSAR_CP_TR_ReleaseOverview.pdf
- [PDF] AUTOSAR CP TR ReleaseOverview R24-11: https://www.autosar.org/fileadmin/standards/R24-11/CP/AUTOSAR_CP_TR_ReleaseOverview.pdf
- [HTTP] 推測URL（404）: https://www.autosar.org/fileadmin/standards/R24-11/CP/AUTOSAR_CP_EXP_RustApplications.pdf
- [頁] AUTOSARのWG-SAFにおけるRust検討の告知（2022-04-06）: https://www.autosar.org/news-events/detail/autosar-investigates-how-the-programming-language-rust-could-be-applied-in-adaptive-platform-context-within-the-working-group-safety
- [検索] AUTOSAR Classic Platform: https://www.autosar.org/standards/classic-platform
- [検索] R25-11リリースイベント: https://www.autosar.org/news-events/release-event

車載基盤OSS:

- [頁] Eclipse S-CORE: https://eclipse.dev/score/
- [頁] Eclipse S-CORE 記事一覧（リリース・マイルストーン）: https://eclipse.dev/score/articles.html
- [API] eclipse-score/score: https://github.com/eclipse-score/score
- [頁] Eclipse OpenBSW プロジェクトページ: https://projects.eclipse.org/projects/automotive.openbsw
- [検索] Eclipse OpenBSW ガバナンス: https://projects.eclipse.org/projects/automotive.openbsw/governance
- [検索] OpenBSWの公開告知（ESR Labs，本文はHTTP 403で取得できず）: https://medium.com/@ESRLabs/openbsw-a-code-first-software-platform-for-automotive-microcontrollers-609d3406cf0d
- [API][頁] eclipse-openbsw/openbsw: https://github.com/eclipse-openbsw/openbsw
- [頁] Veecle（GitHub組織）: https://github.com/veecle
- [API] veecle/veecle-os: https://github.com/veecle/veecle-os
- [API] veecle/veecle-pxros: https://github.com/veecle/veecle-pxros
- [頁] veecle-os crate: https://docs.rs/crate/veecle-os/latest
- [API] DanielT/autosar-data: https://github.com/DanielT/autosar-data
- [検索] autosar-data 0.21.2 Cargo.toml: https://docs.rs/crate/autosar-data/0.21.2/source/Cargo.toml
- [API] TrampolineRTOS/trampoline: https://github.com/TrampolineRTOS/trampoline
- [検索] ERIKA Enterprise v3 ライセンス: https://www.erika-enterprise.com/index.php/erika3/licensing.html
- [API] autoas/as: https://github.com/autoas/as
- [API] Da-Vinci-Engineering/openAUTOSAR: https://github.com/Da-Vinci-Engineering/openAUTOSAR

ベンダー発表:

- [頁] HighTec Rust: https://hightec-rt.com/rust
- [頁] Vector・HighTecの発表（HighTecブログ，2024-08-06）: https://hightec-rt.com/news/blog/item/vector-hightec-rust-autosar-functional-safety
- [検索] 同 報道（eeNews Europe）: https://www.eenewseurope.com/en/vector-hightec-team-on-functional-safety-with-rust-and-autosar/
- [頁] Elektrobit「Elektrobit integrates support for Rust」（2024-10-30）: https://www.elektrobit.com/newsroom/elektrobit-integrates-support-for-rust/
- [頁] Intellias「Integrating Rust-Based Applications with AUTOSAR Classic Environment」: https://intellias.com/integrating-rust-based-applications-with-autosar-classic-environment/
- [検索] Intellias「Rust AUTOSAR migration」: https://intellias.com/rust-autosar-migration/
- [検索] Synopsys「Validation of AUTOSAR Classic ECUs Running Rust SWCs」: https://synopsys.com/blogs/chip-design/validation-of-autosar-classic-ecus-running-rust-swcs-a-safer-path-to-automotive-software.html
