# AUTOSAR Classic環境・仮想ECU・RTEツールの入手計画

状態: 調査結果と入手計画（確認日 2026-12-07）．Issue E03-03（#43）の成果物．要約は `docs/research/industrial-requirements.md` §4 に置く．

要求ID: `INT-04`（特定のAUTOSAR ClassicツールチェーンとのSW-C/Runnable統合の実証．模擬RTEと区別），`AUT-01`（証拠レベルL0〜L4の区別．L0/L1をAUTOSAR準拠と呼ばない．未入手はBLOCKED），`AUT-03`（ARXML生成は権利・対象版・ツール互換性の確認後），`AG-03`（依存ライセンスが承認可能）．

本書は公開情報だけを使った机上調査である．ベンダー・AUTOSAR事務局への問い合わせ，評価版の申請，ツール・ボードの購入はしていない（Issueの Non-goals．プロジェクトオーナーの承認事項）．規格・仕様の原文は転載せず，要約と出典のみを示す（`docs/legal/standards-usage-rules.md`）．本書は法的助言ではない．

前提: 証拠レベルの定義は仕様書§6のとおり（L0 = host C harness，L1 = 自作mock RTE，L2 = 実際のベンダーRTE生成コードとビルド，L3 = 仮想ECUまたは対象ECUで実行，L4 = 利用企業の独立レビュー）．詳細な定義と表現ルールはE18-01で定める．先行調査 `docs/research/landscape/automotive-platforms.md`（E02-02）の結論を前提にする．

## 読み方

| 区分 | 意味 |
|---|---|
| **公式ページ要約** | 公式ページを2026-12-07に取得したが，内容の把握は取得ツールによる要約に依存している |
| **一次確認** | 資料（PDF，GitHub APIのメタデータ）を取得し，該当箇所を自分で読んだ |
| **検索要約のみ** | Web検索結果の要約しか読めていない．利用前に本文で再確認する |
| **ベンダー発表** | 製品を売る当事者のページ・ブログ．第三者の裏付けはない |
| **推測** | 上記の事実から本書の作成者が導いた解釈 |
| **未確認** | 調べたが確認できなかった，または調べていない |

到達見込みは次の3値で書く．

- **可**: 公開情報の範囲で，承認さえ得れば入手経路と条件が揃っている
- **不明**: 入手経路の候補はあるが，対象者の資格・利用条件・結果の公開可否のいずれかが公開情報では確認できない
- **不可**: 現在の体制（個人運営のOSS）では入手経路の候補がない

出典は§9の番号［A1］〜で示す．

## 0. 結論

1. **L2・L3・L4のいずれも「可」と言える経路は見つからなかった．全て「不明」である**．現時点の到達度はL2〜L4とも未到達で，E18-04（L2）とE18-05（L3）は §7 の着手条件が揃うまでBLOCKEDとして扱う．
2. L2の最有力経路は**ベンダーの評価版**である．Elektrobitは「無償・非商用」の評価パッケージを承認制で提供していると公式ページに記載がある［A7］．Vectorも MICROSAR Classic の評価バンドルをフォームで申請させている［A5］．ただし，(a) 個人・OSSプロジェクトが申請資格を持つか，(b) 評価版にRTE生成が含まれるか，(c) 評価版で得た結果（ログ・測定値・手順）を公開できるかは，いずれも公開ページに記載がなく未確認である．
3. AUTOSARのパートナーシップは企業単位の制度とみられ（FAQの記述が「your company」），会費なしの区分は Associate Partner [Light] と Attendee の2つである［A1］［A2］．Lightで商用利用できる範囲はバス・プロトコル関連の文書に限られ，RTEの仕様は含まれない［A3］．Attendeeは大学・非営利団体の参加が多いが，資格と権利は公式ページに記載がない［A4］．KataDriveがパートナーになれるか，なる必要があるかは未確認であり，問い合わせ（§6）で確かめる．
4. L3は，仮想ECU（Synopsys Silver の無償トライアル［A10］，Vector vVIRTUALtarget［A5］［A6］，dSPACE VEOS［A12］）か，評価ボード＋ベンダー評価版（ElektrobitはNXP S32K14X等の評価パッケージを列挙［A7］）のどちらかで到達し得る．いずれもL2の成立が前提である．
5. L4（利用企業の独立レビュー）は，ツールではなく協力企業が必要で，候補はまだない．インタビュー（E01-03）とパートナー評価の段階（`industrial-requirements.md` §1）で協力先が得られるまで「不明」とする．
6. 入手できない場合の代替として，**OSEK風OSS（Trampoline）上でC ABIをタスクから呼ぶ実証**と，**Eclipse OpenBSW（POSIX版）上での実行**を挙げる（§5）．どちらもAUTOSAR互換性の証拠にはならず，L1とも別の記録にする．
7. ホスト側の価値検証（M2〜M3）はL2以降の成否に依存させない（`docs/project-mission.md`「計画上の原則」）．L2以降が恒久的にBLOCKEDでも，L0/L1と代替実証の結果を「AUTOSAR互換性は未実証」と明記して公開する．

## 1. 証拠レベル別の必要資産・入手経路・条件・到達見込み

| レベル | 必要な資産 | 入手経路の候補 | 概算条件（公開情報） | 到達見込み | BLOCKEDとする条件 | 再開条件 |
|---|---|---|---|---|---|---|
| **L2**（ベンダーRTE生成コードとのビルド） | (1) RTE生成器を含むAUTOSAR Classicツールチェーン（SW-C記述・Runnable設定・RTE生成）．(2) 生成RTEとリンクできるCコンパイラ（ホストまたはターゲット）．(3) Rust静的ライブラリをビルドできるRustツールチェーン（upstreamで可）．(4) 評価・研究目的での利用と，結果の公開範囲を認める利用許諾 | (a) Elektrobit EB tresos 評価パッケージ（無償・非商用・承認制）［A7］．(b) Vector MICROSAR Classic 評価バンドル（フォームで申請．vVIRTUALtargetのパッケージあり）［A5］．(c) Synopsys Silver のトライアル（ARXMLから仮想化RTEを生成するとベンダーが発表）［A10］［A11］．(d) ETAS RTA-CAR（評価版の公開情報なし）［A13］．(e) dSPACE SystemDesk（大学向けClassRoom Kitsのみ確認）［A12］．(f) 商用ライセンスの購入 | (a) 費用は無償と記載．期間・RTE生成の有無・申請資格・結果公開の可否は記載なし．(b) Classic評価バンドルの費用・期間・資格は記載なし（同じ一覧ページで無償と明記されているのは別製品）．(c) トライアルは無償・コミットメントなしと記載．期間・機能制限は未確認．(d)(e) 不明．(f) 価格はいずれも非公開．購入はオーナー承認事項であり本Issueでは検討の対象外 | **不明** | (1) 評価版の申請が承認されない，(2) 評価版にRTE生成が含まれない，(3) 許諾が研究目的の利用または結果の公開を認めない，(4) AUTOSAR事務局がKataDrive側にパートナーシップを要すると回答する，のいずれか．または §6 の問い合わせがオーナー承認されていない | §7のチェックリストが全て満たされたとき |
| **L3**（仮想ECUまたは対象ECUで実行） | L2の成果物に加え，(1) 仮想ECU環境（vECUの生成・実行），または (2) 評価ボード＋そのボード向けのBSW/MCAL/OS＋ターゲット用Cコンパイラ＋デバッガ，(3) Rustのターゲット対応（Cortex-M4のS32K14Xは upstream Tier 2 の `thumbv7em-none-eabihf`．AURIXはHighTec等の商用コンパイラが必要） | 仮想: Synopsys Silver トライアル［A10］，Vector vVIRTUALtarget（評価バンドルの1パッケージ）［A5］［A6］，EB評価パッケージの Silver・VEOS 向け版［A7］，dSPACE VEOS［A12］．実機: EB評価パッケージ（AURIX TC38XQ，TC47D，RH850/F1KM，NXP S32K14X）［A7］，Vector評価パッケージ（TC397，TC4D9，S32K344，S32N55/N79，RH850 U2A）［A5］．NXPのMCAL（RTD）はS32購入者に追加費用なしとNXPが記載［A15］ | 仮想ECUの実行にはCANoe等の別製品が要る場合がある（vVIRTUALtargetは CANoe または同等のシミュレーション環境，Visual Studio 等を前提と記載［A6］）．実機は評価ボードの購入が必要（オーナー承認）．Rust SW-CをAURIXで動かすEBの評価パッケージはHighTecのRustコンパイラを前提と記載［A7］ | **不明** | L2がBLOCKED．または仮想ECUの許諾が得られない，評価ボードの購入が承認されない | L2到達後，§7の該当項目と仮想ECUまたはボードの入手が確認されたとき |
| **L4**（利用企業の独立レビュー） | KataDriveと独立した利用企業（OEM/Tier 1等）のレビュー担当．その企業が保有するツールチェーン・ECUでの再現．レビュー結果を公開してよいという合意 | インタビュー（E01-03）・外部評価（E20系）の協力者からの紹介．パートナー評価の段階（`industrial-requirements.md` §1）での協力 | 公開情報からは条件を見積もれない．協力企業のNDA・社内承認が前提になると推測 | **不明**（候補企業なし） | 協力企業がいない，またはレビュー結果の公開が認められない | 協力企業と公開範囲の合意が得られたとき |

補足（推測）:

- 評価版での結果は「評価ライセンスでのL2（またはL3）」として，ツール名・版・ライセンス種別を記録する．評価版の制限（機能・期間）が結果に影響する可能性があるため，製品版での結果と同一視しない．
- 生成RTEコード・生成ヘッダ・ツールのログ本文・ARXMLは，許諾を確認するまで公開リポジトリに置かない（`docs/legal/standards-usage-rules.md` §2.2，§5 Q9）．公開できない場合の証跡は，数値・手順・ツール版・ハッシュに限る．
- 商用製品の価格はどれも公開ページに載っていない（未確認）．評価版以外の経路は費用の見積もりができない．

## 2. AUTOSARパートナーシップの種別と費用・権利

### 2.1 種別と費用（公式ページ要約［A1］）

| 区分 | 年間管理費 | 年間の人的貢献 | 権利（公開情報の範囲） |
|---|---|---|---|
| Core Partner | ページに記載なし（創設10社） | 記載なし | 記載なし |
| Premium Partner Plus | 90,000ユーロ | 5 FTE＋プロジェクトリーダー1 FTE | 表の最初の列は「Royalty-Free Exploitation License」と読めるが，列見出しとチェックの対応は取得ツールの要約に依存（未確認） |
| Premium Partner | 31,000ユーロ（FTEの代わりに補償金も可と注記） | 1.5 FTE | 同上．作業部会への参加 |
| Development Partner | 10,000ユーロ（同上） | 0.5 FTE | 同上 |
| Associate Partner | 21,000ユーロ | なし | 公開済みの成果物の利用（Associate Partnerのページの記述［A2］）．ライセンス範囲の詳細は記載なし |
| Associate Partner [Light] | 無料 | なし | 公開済み成果物の全体の商用利用を放棄し，定められた一部だけを特定の用途で利用できる（§2.2） |
| Attendee | 無料 | 個別合意 | 標準の策定に協力する区分．権利の記載なし［A4］ |
| Subscriber | 3,000ユーロ | なし | 作業部会の会議参加が目的と読める（要約） |

注: Web検索の要約はLightの会費を3,000ユーロとしていたが，公式ページの表（要約）ではLightは無料，3,000ユーロはSubscriberであり，2025年2月20日のLightの告知も「会費なし」としている［A2］［A9］．公式ページの記述を採る．会費・区分は変わり得るため，申請前に事務局へ確認する（§6）．

### 2.2 Associate Partner [Light] の利用範囲（一次確認［A3］）

- 「AUTOSAR Associate Partner [Light] Cross Reference」1.1.1版（2025-02-25．2025-01-01から有効）のPDF（5ページ）を読んだ．文書には「AUTOSAR Confidential Proprietary」の表示があるが，AUTOSARの公式サイトで公開されている．原文は転載しない．
- 定められた用途は1つで，AUTOSARベースのシステムと相互運用でき，AUTOSARのバス・プロトコルと互換な製品の販売である．利用できる文書はプロトコル仕様（PRS）を中心とする10件で，**RTE・BSWモジュール・OSのソフトウェア仕様（SWS）は含まれない**．
- 用途と対象文書はCore Partnerが追加でき，追加はWebサイトでの公開または書面で有効になると書かれている．

含意（推測）: Lightに加入しても，RTEとSW-Cの統合（INT-04）に関わる仕様の商用利用権は得られない．KataDriveにとってLightは解決策にならない．

### 2.3 誰がパートナーシップを必要とするか（公式ページ要約［A8］）

- FAQ 1.2.1: 企業がAUTOSARの成果を利用（exploit）したい場合，例えば部品の統合・加工にAUTOSARの成果が必要で，それが部品に組み込まれていない場合はパートナーになる必要があるとしている．
- FAQ 1.2.2〜1.2.4: 区分は企業の種類・規模・専門性・関心で異なり，partner@autosar.org が適切な区分を案内する．申請には企業に関する書類と情報が要る．
- FAQに大学・研究・非商用利用・オープンソースを扱う項目はない（`docs/legal/standards-usage-rules.md` §1.1 と同じ結果）．

未確認・推測:

- 個人がパートナーになれるか（推測: 企業・団体単位の制度で，個人運営のOSSは対象外の可能性が高い．未確認）．
- ベンダーの評価版・商用版を使う利用者自身が，ベンダーとは別にAUTOSARのパートナーシップを要するか（ベンダー製品のライセンスに含まれるのかを含め未確認）．
- 非商用の研究目的での利用がFAQ 1.2.1の「利用」に当たるか（`docs/legal/standards-usage-rules.md` §5 Q1）．

## 3. 評価ライセンス・アカデミックライセンス（公開情報の範囲）

| ベンダー・製品 | 評価版 | アカデミック | 公開情報で分かること | 未確認 | 区分 | 出典 |
|---|---|---|---|---|---|---|
| Elektrobit EB tresos（Studio，AutoCore，AutoCore OS） | あり．「無償・非商用」．承認制で条件が付き得ると記載 | 大学向けの記載なし | 評価パッケージに EB tresos AutoCore，EB tresos Studio（構成・検証・コード生成），AutoCore OS，サンプルプロジェクトを含む．対象: Infineon AURIX TC38XQ，TC47D（HighTecのRustコンパイラ前提と記載），Renesas RH850/F1KM，NXP S32K14X，Synopsys Silver（Windows・Linux），dSPACE VEOS | RTE生成の有無（ページに記載なし），期間，申請資格（個人・OSSを含むか），結果の公開可否 | 公式ページ要約 | A7 |
| Vector MICROSAR Classic（DaVinci 系ツール） | 評価バンドルをフォームで申請．vVIRTUALtarget（物理ハードウェア不要，MSVC，ライセンス込み）とボード別パッケージ | 大学向けの記載なし（検索で見つからなかった） | 評価バンドルの一覧ページは，バンドルに DaVinci の構成ツールが含まれるとする．Classicの各パッケージの対象ボード・コンパイラを列挙 | Classic評価バンドルの費用・期間・資格・利用制限（Classicの個別ページに記載なし），RTE生成の有無 | 公式ページ要約 | A5 |
| Vector vVIRTUALtarget | 上記バンドルに含まれる | — | AUTOSAR Classicのソフトウェア部品や構成済みECUを仮想化する．vECUは Windows のDLL または Linux の共有オブジェクト．仮想化したOS・MCALを持つ．DaVinci Configurator Classic，CANoe（または同等の環境），対応IDEを前提とする．実機と実行時の振る舞いが大きく異なり得ると注記 | RTEを含むかの明示，ライセンス条件 | 公式ページ要約 | A6 |
| Synopsys Silver | 無償トライアルあり（コミットメント不要と記載） | 記載なし | Level 1〜3のvECUを作れると記載．ARXMLから仮想化したClassic RTEを生成し，Rust SW-CがそのC APIを呼べると2025-01-27のブログで発表．BSWは，ソースの入手可否に応じて一部をPCへ移植できると記載 | トライアルの期間・機能制限・申請資格，結果の公開可否．仮想化RTEが「ベンダーRTE生成コード」としてL2に数えられるか（§4の注） | ベンダー発表（公式ページ要約） | A10，A11 |
| ETAS RTA-CAR（RTA-RTE，RTA-OS，ISOLAR-A/B） | 公開情報で確認できず．スターターキットの存在を示す過去の記事のみ | 確認できず | RTA-CARは RTA-BSW・RTA-OS・RTA-RTE・RTA-FBL を束ねる製品とされる | 評価版・アカデミックの有無，価格 | 検索要約のみ | A13 |
| dSPACE SystemDesk / VEOS | 評価版の記載は見つからず | 大学向けの ClassRoom Kits（大幅な割引）がある | SystemDesk で V-ECU を作り，VEOS でPC上で実行できるとされる | 個人・OSSへの提供の有無，評価版 | 検索要約のみ | A12 |
| MathWorks AUTOSAR Blockset（Embedded Coder） | 未調査 | Campus-Wide License の製品一覧に含まれるとの検索要約 | SW-Cのコードとモデルの生成．Classic RTEの生成は本調査では確認できなかった | KataDriveは大学に属さないため Campus-Wide License の対象外と推測 | 検索要約のみ | A14 |
| NXP Real-Time Drivers（MCAL） | — | — | S32製品の購入者は追加費用なしで利用でき，AUTOSAR構成には EB tresos Studio を使う．NXPのフォーラムでは EB tresos は評価ライセンスのみ提供との回答がある | RTEは含まない（MCALのみ）．本Issueでは補助的な情報 | 検索要約のみ | A15 |

推測: 評価版の公開ページには，研究目的での利用や結果の公開を明示的に許す記述は見当たらない．評価版を使ってもL2の証跡を公開できない可能性がある．その場合でも，ツール名・版・ビルドの成否・数値を記録できるかを問い合わせで確認する（§6）．

## 4. 仮想ECU環境の候補（L3）

| 候補 | 形態 | KataDriveでの使い方（案） | 前提 | 区分 |
|---|---|---|---|---|
| Synopsys Silver | Windows・LinuxのSIL．Level 1〜3のvECU | L2の成果物（RTE＋C shim＋Rust静的ライブラリ）を vECU として実行し，ゴールデンシナリオを再生する | トライアルの承認．Rustのホスト向けビルド（x86_64）．EBの評価パッケージにSilver向け版がある | ベンダー発表［A10］［A7］ |
| Vector vVIRTUALtarget | Windows DLL / Linux .so のvECU | 同上．MICROSAR Classic評価バンドルと組み合わせる | CANoe等のシミュレーション環境が要る可能性（費用未確認） | 公式ページ要約［A6］ |
| dSPACE VEOS | PC上のV-ECUシミュレーション | 同上．EBの評価パッケージにVEOS向け版がある | VEOSのライセンス（個人向け評価版は未確認） | 検索要約のみ［A12］，公式ページ要約［A7］ |
| 評価ボード（NXP S32K14X 等）＋EB評価パッケージ | 実機 | 実機上の周期実行と入出力の確認．Cortex-M4はupstream Rustで扱える | ボード購入（オーナー承認），デバッガ | 公式ページ要約［A7］ |

注（推測）:

- Silverの「仮想化RTE」はSilver自身がARXMLから生成するものとされ，ベンダーの製品RTE（MICROSAR，EB tresos AutoCore等）の生成コードと同じではない可能性がある．仕様書§6のL2は「実際のベンダーRTE生成コード」であり，Silverの仮想化RTEだけで得た結果をL2と呼ぶかはE18-01で判断する．本書では「L2相当か未判定」とする．
- 仮想ECUは実機と振る舞いが異なり得るとベンダー自身が注記している［A6］．L3の記録には仮想か実機かを必ず書く．

## 5. 入手できない場合の代替実証案

いずれも**AUTOSAR互換性の証拠ではない**．記録上はL0・L1とも別に「代替実証（OSEK風OSS上の実行）」等として残し，「AUTOSAR準拠」「AUTOSAR対応」と呼ばない（AUT-01）．

| ID | 案 | 示せること | 示せないこと | ライセンス上の扱い | 必要な資源 |
|---|---|---|---|---|---|
| ALT-1 | **Trampoline（OSEK/VDX OS・AUTOSAR OS 4.2にAPIを合わせたと記載，GPL-2.0）上で，周期タスクからC shim経由でRustコアを呼ぶ**．POSIX向けのビルド（ホスト）から始め，可能なら評価ボードへ | C ABI境界が実際のRTOSのタスク・アラーム・資源の下で呼べること．周期実行と再初期化．L0/L1のハーネスとの結果の一致 | RTE経由の入出力，ベンダーRTEのマクロ・生成ヘッダとの適合（INT-04の本体） | GPLのため KataDrive のリポジトリには取り込まず，別リポジトリ・別ビルドで扱う（推測．E27-01・E27-04で確認）．Trampolineの由来とAUTOSAR仕様との権利関係は未確認 | ホストPCのみ（ボードは任意，オーナー承認） |
| ALT-2 | **Eclipse OpenBSW（Apache-2.0，AUTOSARのBSW/RTEを含まない）のPOSIX版上で，アプリケーションからC ABI経由でコアを呼ぶ** | AUTOSARを使わないマイコン向けスタックへの組み込み手順と工数．ライセンス面では最も扱いやすい | AUTOSARのRTE APIを持たないため，SW-C/Runnable統合の実証にはならない | Apache-2.0．AG-03の許可リストに沿う見込み（E27-04で確認） | ホストPCのみ |
| ALT-3 | **L1（自作mock RTE）の異常系テストを，評価版で得たRTEの公開情報（呼び出し規約の差異の一覧など，公開可能な範囲）で補強する** | mock RTEと実RTEの差異の一覧（E18-04の受入条件の一部） | 実RTEでのビルド | 生成コード・ヘッダは置かない | L2の評価版が一時的に得られた場合のみ |

候補から外したもの（E02-02 §4 と本調査の確認）:

- openAUTOSAR/classic-platform（Arctic Coreのフォーク，GPL-2.0，最終push 2024-08-06．一次確認［A16］）: AUTOSAR仕様由来のBSW実装を含む可能性があり，その権利関係が未確認．`docs/legal/standards-usage-rules.md` §5 Q1の確認まで使わない．
- autoas/as（GPLv3と商用のデュアル．GitHub APIのライセンス表示は NOASSERTION［A16］）: 同上．
- ERIKA Enterprise v3: ライセンス例外の記述が資料間で食い違い，保守状況も未確認（E02-02 §4）．

推奨（推測）: L2がBLOCKEDの間は ALT-1 を第一候補とする．ただし着手はE18-03（L1）完了後とし，マニフェストへの追加はE00系のIssueで提案する（本Issueでは追加しない）．

## 6. 問い合わせが必要な相手と質問内容（送信しない）

送信はプロジェクトオーナーの承認後に別途行う（Issueの Non-goals，`docs/project-mission.md`）．本書では送信していない．問い合わせにはKataDriveの名称・リポジトリURLを含める必要があるため，公開範囲（`AGENTS.md` §2）もオーナーが判断する．

| # | 相手 | 窓口（公開情報） | 質問 | 回答で決まること |
|---|---|---|---|---|
| Q-AUT-1 | AUTOSAR事務局 | partner@autosar.org（FAQ 1.2.2［A8］） | (1) 個人が運営するApache-2.0のOSSプロジェクトがパートナーシップ（特にAttendee，Associate Partner [Light]）を申請できるか．(2) ベンダーの評価版・商用版でRTEを生成し，自作のC shimとビルドする研究目的の利用に，利用者側のパートナーシップが要るか．(3) Lightの用途の追加予定にRTE・SW-C統合が含まれるか．(4) 公開仕様の免責事項にある「車載用途のみを想定」がホスト上の研究デモに影響するか | L2の権利上の前提（BLOCKED条件(4)），`standards-usage-rules.md` §5 Q1・Q10 |
| Q-EB-1 | Elektrobit | 評価版ページの「Contact us」［A7］ | (1) 個人・OSSプロジェクトが「無償・非商用」の評価パッケージを申請できるか．(2) 評価パッケージにRTE生成が含まれるか．含まれない場合の入手方法．(3) 評価期間．(4) 評価版で得た結果（ビルドの成否，ツール名・版，数値，手順）を公開リポジトリやPRに記録してよいか．生成コードを含めない前提で．(5) Rust SW-C（静的ライブラリ）をリンクする利用が評価条件の範囲内か．(6) Silver・VEOS向けパッケージの利用に別途ライセンスが要るか | L2・L3の到達見込み（不明→可/不可） |
| Q-VEC-1 | Vector | 評価バンドルのフォーム，Contact［A5］ | (1) MICROSAR Classic評価バンドルの費用・期間・申請資格（個人・OSS）．(2) RTE生成（DaVinci）が含まれるか．(3) vVIRTUALtargetのパッケージに CANoe 等の追加ライセンスが要るか．(4) 結果の公開範囲．(5) Rust静的ライブラリのリンクが評価条件の範囲内か | 同上 |
| Q-SNPS-1 | Synopsys | Silverページの Free Trial / Get Started［A10］ | (1) トライアルの期間・機能制限・申請資格．(2) 仮想化RTEはSilver独自の生成物か，ベンダーRTEを取り込めるか．(3) 結果の公開範囲．(4) Linux版のトライアル可否 | L3（およびL2相当の判定材料） |
| Q-ETAS-1 | ETAS | 営業窓口（検索要約で sales.de@etas.com 等［A13］．公式ページで再確認が必要） | (1) RTA-CAR・ISOLAR の評価版・スターターキットの有無と条件．(2) 個人・OSSへの提供．(3) 結果の公開範囲 | L2の代替経路 |
| Q-DS-1 | dSPACE | 大学向け担当（ClassRoom Kitsのページ［A12］） | (1) 大学に属さない研究・OSSへの評価版の有無．(2) SystemDesk・VEOSでのV-ECU作成にRTE生成が含まれるか | L3の代替経路 |
| Q-LEGAL-1 | 知的財産・ライセンスに詳しい法律専門家 | （オーナーが選定） | (1) 評価版の使用許諾と結果の公開の両立．(2) AUTOSARのパートナーシップ要否についての解釈（Q-AUT-1の回答を受けて）．(3) GPLのOSEK風OSS（ALT-1）を別リポジトリで扱う場合のApache-2.0本体への影響 | E27-01，E27-04，`standards-usage-rules.md` §5 |
| Q-IND-1 | 協力企業の候補（OEM/Tier 1の開発者） | インタビュー（E01-03）の協力者 | (1) KataDriveの成果物の独立レビュー（L4）に協力できるか．(2) 社内のツールチェーンでの再現と，結果の公開範囲 | L4 |

## 7. E18-04（L2）の着手可否の判断

E18-04は，次の全てが満たされたときに着手できる．1つでも満たされない間は，E18-04を「BLOCKED」とし，満たされていない項目を理由として記録する．2026-12-07時点の状態を右列に示す．

| # | 条件 | 確認方法 | 2026-12-07の状態 |
|---|---|---|---|
| G1 | 先行Issue E18-03（L1）とE27-02（利用条件のルール）が完了している | GitHubのIssueの状態 | E27-02はマージ済み（develop）．E18-03は未完了 |
| G2 | プロジェクトオーナーが §6 の問い合わせ（少なくともQ-AUT-1と，使うベンダーの1件）の送信を承認し，回答を得た | PR・Issueのコメントに記録 | 未承認・未送信 |
| G3 | RTE生成を含むツールチェーンの許諾（評価版または製品版）を，名称・版・ライセンス種別とともに入手した | 許諾書の種別と範囲の記録（本文は公開しない） | 未入手 |
| G4 | 許諾が，研究目的の利用と，Rust静的ライブラリ・自作C shimとのビルドを認めている | 許諾条件の確認（G2の回答） | 未確認 |
| G5 | 結果の公開範囲（ログ・数値・手順・ツール版）が決まっている．生成コード・ヘッダ・ARXMLは公開しない | G2の回答と `standards-usage-rules.md` §2 | 未確認 |
| G6 | AUTOSARのパートナーシップが不要である，または必要な区分を取得した | Q-AUT-1の回答 | 未確認 |
| G7 | 購入が必要な場合はオーナーが承認した（評価版で足りる場合は不要） | 承認の記録 | 該当なし（購入は検討していない） |
| G8 | ライセンス保有者（人間）が作業できる（E18-04の human_action） | 担当者の記録 | 未定 |

判定（2026-12-07）: **E18-04は着手不可（BLOCKED）**．理由はG1〜G6・G8が未充足．再開の最短経路は G1（E18-03完了）と並行して G2（問い合わせの承認と送信）を進め，Elektrobitまたは Vector の評価版で G3〜G5 を満たすことである．

E18-05（L3）は E18-04 の完了に加え，§4のいずれかの環境の許諾（評価ボードの場合は購入の承認）が必要である．

## 8. 事実・推測・未確認の一覧

| 区分 | 内容 |
|---|---|
| 事実（一次確認） | Associate Partner [Light] の利用範囲は1.1.1版でバス・プロトコル関連の文書10件に限られ，RTE・BSW・OSのSWSを含まない［A3］．openAUTOSAR/classic-platform は GPL-2.0・最終push 2024-08-06，Trampoline は GPL-2.0・最終push 2026-10-19，autoas/as は NOASSERTION，OpenBSW は Apache-2.0（GitHub API［A16］） |
| 事実（公式ページ要約） | パートナー区分と年会費・貢献（§2.1）．FAQ 1.2.1〜1.2.4．Lightの告知（2025-02-20，会費なし，新規参入者・スタートアップ向け）．EBの評価パッケージは無償・非商用・承認制で，対象ボードと仮想環境を列挙．Vectorの評価バンドルとvVIRTUALtargetの概要．Silverの無償トライアル．OpenBSWはライセンス条件のためAUTOSARのBSW/RTEを含まない［A17］ |
| ベンダー発表 | SilverがARXMLから仮想化RTEを生成し，Rust SW-Cを実行できる［A11］．EBの TC47D パッケージが HighTec のRustコンパイラを使う［A7］ |
| 検索要約のみ | ETAS・dSPACE・MathWorks・NXPの各記述（§3） |
| 推測 | 個人運営のOSSはパートナーシップの対象外の可能性が高い．Lightは解決策にならない．評価版でも結果の公開に制限がある可能性．Silverの仮想化RTEはL2の定義に当たらない可能性．代替実証はALT-1を第一候補とする |
| 未確認 | 評価版の申請資格・期間・RTE生成の有無・結果の公開可否（全ベンダー）．商用製品の価格．Attendeeの資格と権利．利用者側にパートナーシップが要るか．ETAS・dSPACEの評価版の有無．vVIRTUALtargetがRTEを含むか |

## 9. 出典（確認日はすべて2026-12-07）

| 番号 | 出典 | URL | 区分 |
|---|---|---|---|
| A1 | AUTOSAR「Partners」（区分・会費・貢献の表） | https://www.autosar.org/about/partners | 公式ページ要約 |
| A2 | AUTOSAR「Lowering the hurdles – Associate Partner [Light] Program within AUTOSAR」（2025-02-20）．および「Associate Partner」一覧ページ https://www.autosar.org/about/partners/associate-partner | https://www.autosar.org/news-events/detail/lowering-the-hurdles-associate-partner-light-program-within-autosar | 公式ページ要約 |
| A3 | AUTOSAR Associate Partner [Light] Cross Reference 1.1.1（PDF 5ページ．作業用ディレクトリに保存し，リポジトリには置かない．SHA-256 `5517a75d443a1d4f9f3ddd92eb0ae20c3278e640d4fc19dca922308fd6d7acf5`）．案内ページ https://www.autosar.org/standards/associate-partner-light-cross-reference | https://www.autosar.org/fileadmin/user_upload/Documents/AUTOSAR_Agreement_AP_Light_V16.1.1_CrossReference_V1.1.1.pdf | 一次確認 |
| A4 | AUTOSAR「Attendee」 | https://www.autosar.org/about/partners/attendee | 公式ページ要約 |
| A5 | Vector「Evaluation bundles and packages overview」．MICROSAR Classic の個別ページ https://www.vector.com/en/business-unit/software-platform/evaluation-bundles-and-packages-overview/evaluation-bundle-and-package-microsar-classic/ | https://www.vector.com/en/business-unit/software-platform/evaluation-bundles-and-packages-overview/ | 公式ページ要約 |
| A6 | Vector「About vVIRTUALtarget」（DaVinci Configurator Classic ユーザーマニュアル） | https://help.vector.com/davinci-configurator-classic/en/latest/user-manual/tools/vvirtualtarget/about-vvirtualtarget.html | 公式ページ要約 |
| A7 | Elektrobit「Try EB tresos for free」 | https://elektrobit.com/?p=30959 | 公式ページ要約 |
| A8 | AUTOSAR FAQ | https://www.autosar.org/faq | 公式ページ要約 |
| A9 | Web検索「AUTOSAR partnership Associate Partner Light annual fee …」の要約（Lightの会費を3,000ユーロとする誤りを含むと判断） | — | 検索要約のみ |
| A10 | Synopsys「Silver」製品ページ | https://www.synopsys.com/verification/virtual-prototyping/virtual-ecu/silver.html | ベンダー発表（公式ページ要約） |
| A11 | Synopsys「Validation of AUTOSAR Classic ECUs Running Rust SWCs」（2025-01-27） | https://www.synopsys.com/blogs/chip-design/validation-of-autosar-classic-ecus-running-rust-swcs-a-safer-path-to-automotive-software.html | ベンダー発表（公式ページ要約） |
| A12 | dSPACE「AUTOSAR at dSPACE」と ClassRoom Kits | https://www.dspace.com/en/pub/home/applicationfields/portfolio/autosaratdspace.cfm ，https://www.dspace.com/en/inc/home/applicationfields/ind-appl/researcheducation/classroomkits.cfm | 検索要約のみ |
| A13 | ETAS RTA-CAR・ISOLAR-A の製品紹介（MathWorks connections，Macnica），ETASスターターキットの記事（MONOist，2016） | https://de.mathworks.com/products/connections/product_detail/isolar-a.html ，https://monoist.itmedia.co.jp/mn/spv/1601/18/news089.html | 検索要約のみ |
| A14 | MathWorks「Campus-Wide License Product List」，「AUTOSAR Blockset」 | https://www.mathworks.com/academia/campus/resources/campus-wide-license-products.html ，https://www.mathworks.com/products/autosar.html | 検索要約のみ |
| A15 | NXP「Real-Time Drivers (RTD)」 | https://www.nxp.com/design/design-center/software/automotive-software/real-time-drivers-rtd:AUTOMOTIVE-RTD | 検索要約のみ |
| A16 | GitHub API（openAUTOSAR/classic-platform，TrampolineRTOS/trampoline，autoas/as，eclipse-openbsw/openbsw） | https://github.com/openAUTOSAR/classic-platform 等 | 一次確認（メタデータ） |
| A17 | Eclipse OpenBSW「Governance」 | https://projects.eclipse.org/projects/automotive.openbsw/governance | 公式ページ要約 |

GitHub APIの確認コマンド（2026-12-07）:

```sh
for r in openAUTOSAR/classic-platform TrampolineRTOS/trampoline autoas/as eclipse-openbsw/openbsw; do
  gh api repos/$r --jq '[.full_name,.license.spdx_id,.pushed_at,.archived]|@tsv'
done
# openAUTOSAR/classic-platform  GPL-2.0     2024-08-06T13:37:01Z false
# TrampolineRTOS/trampoline     GPL-2.0     2026-10-19T12:20:44Z false
# autoas/as                     NOASSERTION 2026-12-05T06:05:14Z false
# eclipse-openbsw/openbsw       Apache-2.0  2026-12-03T14:46:48Z false
```

## 10. 既知の制限

- ベンダーの評価条件は公開ページの範囲でしか確認しておらず，使用許諾書（EULA）本文は読んでいない．
- 公式ページの多くは取得ツールの要約を通じて確認した．表の列見出しとチェックの対応（§2.1の権利）のように，要約に依存する箇所がある．
- 会費・評価条件・製品構成は変わり得る．E18-04着手時（M5開始時）に再確認する．
