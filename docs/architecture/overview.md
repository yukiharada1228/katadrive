# KataDrive アーキテクチャ概要

状態: 初版（2026-12-07）．Issue E04-01（#50）の成果物．要求ID: `ARCH-01`，`ARCH-02`，`CORE-04`．判断と検査可能な規則は [ADR-0004](../adr/0004-architecture-and-dependency-rules.md) を正とし，本書はその説明と図を置く．本書は設計であり，KataDriveのcrateはまだ実装していない．

本書の図はMermaidで書く．C4モデルの「コンテキスト」と「コンテナ」に相当する図を，C4専用の記法ではなく通常のflowchartで描いた（C4の記法がGitHubで描画されるかは確かめていないため）．

## 1. 範囲

- 対象: 照明例題（[`lighting.md`](../requirements/lighting.md)）を実行する「ターゲット側」の構造（ドメイン・アプリケーション・アダプタ・Composition root）と，開発支援の「ホスト側」のツールとの関係．
- 対象外: crateの分割と名前（E04-02），ホストツールの内部構成とデータの流れ（E04-06），検査の実装（E09-03），コンテキストの最終定義（E07-01），C ABIの契約（E16-01）．
- 比較実験のベースラインA（C）・B（通常のRust）・D（状態機械ライブラリ）は本書の構造に従わなくてよい．ただし同じ要求と入力列を使う（仕様書§8）．

## 2. 層の責務

| 層（`layer`） | 責務 | 持たないもの | 照明例題での例 |
|---|---|---|---|
| ドメイン（`domain`） | 状態とイベントから判断を返す純粋な関数，型，不変条件 | 時刻の取得，I/O，ログ，乱数，大域的な可変状態，RTE/HAL/RTOSの型，`unsafe` | 照明制御の判断関数，状態・イベント・判断・輝度・照度・指令IDの型 |
| アプリケーション（`application`） | 1イベントの処理手順．ドメインを呼び，判断を出力Portへ渡す．出力Port（`trait`）を所有する．時刻を引数で受ける純粋な補助ロジック | ドメインと同じ．加えて具体的なアダプタの型 | イベント処理の手順，アクチュエータ出力Port，期限監視Port，期限監視のロジック |
| アダプタ（`adapter`） | 外部表現⇄ドメインの型の変換，副作用の実行，出力Portの実装，時刻源 | 判断の規則（ドメインの仕事） | 入力受信，アクチュエータ駆動，時刻源（MCUタイマ・仮想時計），C ABI境界，C shim，シナリオ再生器 |
| Composition root（`composition`） | 具体的なアダプタを選んで接続し，実行単位の入口になる | 判断の規則，変換の規則 | ホストの `main`，MCUのエントリ，C向け静的ライブラリの入口 |
| ホストツール（`host-tool`） | ソース・要求・証跡をデータとして読む開発支援 | ターゲットへのリンク | グラフ，影響分析，生成，CLI，追跡，検証の呼出し |
| テスト支援（`test-support`） | テスト・検証専用の部品 | 本番の経路 | 自作mock RTE（証拠レベルL1），ゴールデン入力列の読み込み |

許可するソース依存の向きと禁止依存の規則（DR-00〜DR-10）はADR-0004 §1〜§3にある．

## 3. 実行時データフロー

仕様書§3の図に，期限監視と時刻源（`lighting.md` §3，§7.4），C ABI境界とC shim（仕様書§6），ホストツールの位置を加えたもの．矢印は実行時にデータが流れる向きであり，ソース依存の向きではない．

```mermaid
flowchart LR
  subgraph EXT[外部: RTE / RTOS / HAL / 機器]
    RIN[入力元<br/>要求・環境光センサー]
    ACT[アクチュエータ<br/>（卓上LED）]
    CLK[クロック・タイマ]
  end
  subgraph ADP[adapter]
    IA[入力アダプタ<br/>生の値→イベント]
    OA[出力アダプタ<br/>指令→機器・応答→イベント]
    TS[時刻源<br/>now_ms]
  end
  subgraph APP[application]
    SH[イベント処理の手順<br/>出力Portを所有]
    DM[期限監視のロジック<br/>時刻は引数]
  end
  subgraph DOM[domain]
    D[照明制御の判断関数<br/>decide（状態，イベント）→判断]
  end
  RIN --> IA --> SH
  SH -- 状態・イベント --> D
  D -- 判断 --> SH
  SH -- 指令（出力Port） --> OA --> ACT
  ACT -- 応答 --> OA -- ACK_OK/ACK_FAIL --> SH
  CLK --> TS -- now_ms --> DM
  SH -- 判断種別・指令ID・時刻 --> DM
  DM -- INPUT_TIMEOUT/ACK_TIMEOUT --> SH
  HT[ホストのテスト・シナリオ再生] -. アダプタの差し替え .-> IA
  HT -. 仮想時計 .-> TS
  V[検証ツール（Kani等）] -.-> D
```

- イベントは1つずつ処理する（`lighting.md` §7.1）．期限切れのイベントも，要求・サンプル・応答と同じ経路でドメインへ渡る（§7.4）．
- ドメインは時刻を受け取らない．時刻を受け取るのは期限監視のロジックであり，それも引数で受ける．時刻を「読む」のは時刻源アダプタだけである．
- ログ・記録（判断の理由コード，シナリオ再生の結果）はアダプタが行う．ドメインは判断に理由コードを含めて返すだけである．

AUTOSAR Classicとの統合時は，入力・出力アダプタの位置にC shim（Runnableから入力取得→C ABI呼出し→出力反映）とC ABI境界が入る（仕様書§6）．

```mermaid
flowchart LR
  RTE[RTE（ベンダー生成コード<br/>または自作mock RTE）] --> SHIM[C shim<br/>adapter（C）]
  SHIM --> ABI[C ABI境界<br/>adapter（Rust）]
  ABI --> SH[application]
  SH --> D[domain]
  D --> SH
  SH --> ABI --> SHIM --> RTE
```

C ABI境界は固定幅整数・明示タグの値と内部の型を変換し，不正タグ・範囲を検査し，panicを越えさせない（AG-02）．`extern "C"`・`unsafe` はこの層に閉じる（ADR-0004 DR-05）．自作mock RTEで確かめた結果は証拠レベルL1であり，AUTOSAR互換とは呼ばない．

## 4. ソース依存

```mermaid
flowchart TB
  subgraph TGT[ターゲット側（ターゲットにリンクされ得るもの）]
    C_H[composition: host]
    C_M[composition: mcu]
    C_C[composition: C staticlib]
    A_H[adapter: host<br/>シナリオ再生・仮想時計]
    A_M[adapter: mcu<br/>embedded-hal・Embassy/RTIC]
    A_C[adapter: C ABI境界・C shim]
    APP[application<br/>出力Port・処理手順・期限監視]
    DOM[domain<br/>判断関数・型]
  end
  subgraph HOST[ホスト側]
    TOOLS[host-tool<br/>graph・impact・generate・cli・trace・verify]
    TSUP[test-support<br/>mock RTE 等]
  end
  C_H --> A_H
  C_M --> A_M
  C_C --> A_C
  C_H & C_M & C_C --> APP
  A_H & A_M & A_C --> APP
  A_H & A_M & A_C --> DOM
  APP --> DOM
  TOOLS -. ソースをファイルとして読む .-> DOM
  TOOLS -. ソースをファイルとして読む .-> APP
  TSUP -. dev依存 .-> A_C
```

- 出力の向き（application → adapter）とソース依存の向き（adapter → application）は逆になる．applicationが出力Portの `trait` を所有し，アダプタがそれを実装する（仕様書§3）．
- Composition rootには誰も依存しない（DR-07）．ホストツールにはターゲット側の誰も依存しない（DR-08）．ホストツールはターゲット側のcrateをCargoの依存として持たず，ソースをファイルとして読む．
- `domain`・`application` は `no_std`・`unsafe` 禁止で，ホストとターゲットの両方でビルドする（DR-04）．`target = "mcu"` のアダプタは `target = "host"` のcrateに依存しない（DR-06）．

## 5. C4相当の図

### 5.1 コンテキスト

```mermaid
flowchart TB
  DEV([制御SW開発者])
  VER([検証担当者])
  INTG([ECU統合担当者])
  KD[[KataDrive<br/>例題のターゲット側コード＋ホスト側の開発支援ツール]]
  GIT[(Gitリポジトリ<br/>ソース・要求・証跡)]
  RT[(要求追跡ツール<br/>StrictDoc等)]
  VT[(検証ツール<br/>cargo test・Kani)]
  CB[(既存のCビルド<br/>CMake/Make)]
  VS[(ベンダーRTE・仮想ECU<br/>未入手)]
  MCU[(評価ボード<br/>NUCLEO-F446RE)]
  DEV -- 実装・変更 --> KD
  VER -- 影響分析・検証結果の確認 --> KD
  INTG -- 静的ライブラリと公開ヘッダを組み込む --> CB
  KD -- 読む・生成物を書く --> GIT
  KD -- 要求とリンクを読む --> RT
  KD -- 呼び出し結果を読む --> VT
  KD -- 静的ライブラリ・Cヘッダ --> CB
  CB -- C shim経由 --> VS
  KD -- ターゲットのビルド --> MCU
```

ベンダーRTE・仮想ECUは未入手であり（E03-03），その接続は証拠レベルL2以降として扱う．

### 5.2 コンテナ

```mermaid
flowchart TB
  subgraph KD[KataDrive]
    subgraph RUN[ターゲット側]
      DOMC[domain＋application<br/>Rust，no_std]
      HOSTRUN[ホスト実行<br/>composition＋adapter: host<br/>シナリオ再生・仮想時計]
      MCURUN[MCU実行<br/>composition＋adapter: mcu<br/>embedded-hal・Embassy/RTIC]
      CLIB[C向け静的ライブラリ<br/>composition＋C ABI境界<br/>公開ヘッダはcbindgen]
      SHIM[C shim<br/>adapter（C）]
    end
    subgraph DEVT[ホスト側（host-tool）]
      CLI[CLI<br/>check・graph・impact・generate]
      GRAPH[遷移抽出・グラフIR<br/>パーサはtree-sitter等を再利用]
      IMP[影響分析]
      GEN[生成・陳腐化検査]
      PROV[来歴記録]
    end
    MOCK[mock RTE<br/>test-support，L1]
  end
  HOSTRUN --> DOMC
  MCURUN --> DOMC
  CLIB --> DOMC
  SHIM --> CLIB
  MOCK --> SHIM
  CLI --> GRAPH & IMP & GEN
  GRAPH -. ソースを読む .-> DOMC
  IMP --> GRAPH
  GEN --> GRAPH
  GEN --> PROV
  IMP --> PROV
  CLI -. 呼ぶだけ .-> EXT[(cargo test・Kani・StrictDoc・cargo-semver-checks)]
```

ホスト側のコンテナの内部の分け方と入出力はE04-06で決める．本図はターゲット側との境界（ソースをファイルとして読むだけで，ターゲットの依存グラフに入らない）を示すためのものである．

## 6. 照明例題の入出力の配置

Verification Planの「照明例題の入出力をこの構造に当てはめ，配置に迷う要素がないか」を確かめるための表．要素は `lighting.md` §2〜§7から拾った．

| 要素（`lighting.md`） | 層 | 備考 |
|---|---|---|
| 要求モード・確認済み出力・保留中指令・最終環境光・次の指令ID（§4） | domain | 状態は引数で受け，次状態を返す |
| 輝度・照度・指令IDの値型と範囲検査（§5.2，LGT-002） | domain | 範囲外の非負整数はドメインへ渡し，ERRORの判断を返す |
| 自動輝度の換算式（§5.2） | domain | 整数演算のみ |
| 判断種別・理由コード（§5.5） | domain | ログはアダプタが判断から作る |
| 要求・環境光サンプルの受信と値の取り出し（§7.1） | adapter（入力） | 負値・小数・欠損はアダプタの受信エラーとし，ドメインへ渡さない |
| 生のセンサー値から照度（lx）への変換 | adapter（入力） | 例題では照度が整数lxで届く前提．変換が要る場合の丸めはアダプタの仕様 |
| 指令の送信と応答の受信（§7.2） | adapter（出力）．Portの `trait` はapplication | 応答は指令ID付きのイベントとして同じ経路で戻す |
| 1イベントの処理手順（判断→出力→期限監視への通知．§7.4） | application | `lighting.md` は「照明制御を呼び出すアダプタ（各実装の組立て部分）」と書く．本構造ではapplication層に当たる．用語の対応はE07-01で確定する |
| 入力期限・応答期限の監視と期限切れイベントの生成（§5.4，§7.4） | application（ロジック，時刻は引数）＋adapter（時刻源） | 照明制御の状態を参照しない（§7.4）．期限値は設定値として渡す |
| 時刻の取得・単調性の確認（§5.2の時刻） | adapter（時刻源） | 巻き戻りの扱いはE15-01 |
| 言語間境界（§7.3，LGT-006） | adapter（C ABI境界） | ホスト直接呼出しとC ABI経由で同じapplication・domainを通す |
| 判断の記録・シナリオ再生の結果の保存（SIM-01） | adapter（host） | 要求状態・指令・応答を別のフィールドで記録（E15-01） |
| 実行単位の入口（ホスト `main`，MCUのエントリ，Runnable） | composition | 周期は統合契約に記録（RT-03） |

この表を作る過程で配置に迷った要素は，(1) 期限監視（`lighting.md` はアダプタのコンテキストとするが，ロジックは時刻を引数にすれば純粋に書けるため，ロジックをapplication，時刻源をadapterに分けた）と，(2) `lighting.md` §7.4の「組立て部分」（Composition rootかapplicationか．処理手順はターゲットごとに重複させないためapplicationに置いた）の2つである．いずれもADR-0004で決めた．独立レビュー担当による当てはめは未実施である（PRのレビューで行う）．

既存技術（ADR-0002で再利用・接続とした技術）の配置はADR-0004 §6の表を正とする．要点は次のとおり．

- embedded-hal（F-07），Embassy/RTIC（F-08）: `target = "mcu"` のアダプタとComposition rootにだけ現れる．
- statig・smlang（F-04）: KataDriveの構造には入れない（ベースラインDのみ）．
- パーサ（F-09），StrictDoc等（F-17，F-20），cargo-semver-checks（F-12），Kani（F-35），cargo test（F-23，F-26），autosar-data（F-33）: ホストツールの側．Kaniのハーネスだけは `#[cfg(kani)]` でドメインのソースに置いてよい．
- cbindgen（F-18）: C向け静的ライブラリの公開ヘッダを生成するホストのツール．
- ベンダーRTE・仮想ECU（F-32）: KataDriveの外部．C shimの向こう側．

## 7. ホストとターゲットの分離

- ターゲットにリンクされ得るのは `domain`・`application`・`target = "mcu"` または `"any"` のアダプタとComposition rootだけである．
- `target = "mcu"` のComposition rootを `thumbv7em-none-eabihf`（ADR-0006）向けに解決した依存木に，`host-tool` 層のcrateと `tools/` 配下のパッケージが現れないことを検査する（ADR-0004 DR-08(b)）．no_std・allocなしのビルド検査はE10-01で行う．
- ホストツールはターゲット側のcrateをCargoの依存に持たない．ソースをファイルとして読む．これにより，ホストツールの依存（パーサ，JSON，CLIの引数解析等）がターゲットの依存グラフへ入る経路を作らない．

## 8. 層が過剰な場合の選択肢

照明例題の規模では6層は多い可能性がある（Issue E04-01のリスク）．ADR-0004 §8に，`domain` と `application` を1つのcrateにまとめてモジュールで分ける選択肢と，その場合に弱まる検査（ドメインがPortを呼ばないことをcrate境界でなく語句の照合で確かめることになる）を残した．採否はE04-02またはE07-05で判断する．

## 9. 未確認事項

- crateの名前と分割，`package.metadata.katadrive` の宣言方式を採るか（E04-02）
- 規則の検査を既存ツールだけで実装できるか．DR-03の推移的依存，DR-06，DR-08(b)，DR-09，DR-10は机上実験で試していない（E09-03）
- 期限監視のロジックを時刻の引数だけでI/Oなしに書けるか（E05-03，E15-01）
- Mermaidの図がGitHubで描画されるか（本書の作成時には描画を確認していない）
- 独立レビュー担当による照明例題の当てはめ（Verification Plan）

## 参考

- [ADR-0004](../adr/0004-architecture-and-dependency-rules.md)（判断と規則の正本）
- 仕様書 `docs/katadrive_agent_spec_v0.2.md` §3，§4，§5，§6
- [ADR-0002](../adr/0002-differentiation-and-reuse.md)，[`build-reuse-integrate.md`](../research/build-reuse-integrate.md)
- [ADR-0006](../adr/0006-toolchain-and-target.md)
- [`docs/requirements/lighting.md`](../requirements/lighting.md)
- C4モデルの「コンテキスト」「コンテナ」は図の水準を指す名称として使った．本書の図はC4の記法に従っておらず，C4モデルの一次資料は本書の作成時に確認していない（未確認）
