# ADR-0008: 状態モデル（要求状態・確認済み出力・保留中指令の分離とTypestateの適用範囲）

## ステータス

提案

- 日付: 2026-12-07
- Issue: E08-01（#74）
- 要求ID: CORE-03，LGT-005（関連: LGT-003，LGT-004，CORE-02，CORE-04，RT-01，LGT-006，SIM-01）

## 文脈

- 事実: 仕様書v0.2§5は，Stateに要求モードと観測済みの出力と（必要なら）保留中の指令IDを区別して保持し，型上の状態を物理状態と同一視しないこと，応答・タイムアウト・重複・順序違いを仕様化すること，Errorと安全側の判断を混同しないことを求める．§4のCORE-03は，動的イベントを網羅的matchと明示的エラーで処理し，Typestateは静的な操作順序に限って適用すると定める．
- 事実: 照明例題の要求仕様 [`lighting.md`](../requirements/lighting.md)（E06-01，確定版v1）は，状態を5つの変数（要求モード，確認済み出力，保留中指令，最終環境光，次の指令ID）の組とし（§4），判断を（判断種別，次状態，指令，理由コード）の組とし（§5.5），判断種別をACCEPTED・SAFE_SIDE・REJECTED・IGNORED・ERRORの5種とする．REJECTED・IGNORED・ERRORは状態を変えず指令を出さない．遷移表 [`lighting-transitions.csv`](../requirements/lighting-transitions.csv) は4状態×9イベントの36組を69行で網羅する．応答と応答期限切れは指令IDで保留中指令と照合し，一致しないものはIGNOREDとする（§6.2）．
- 事実: [ADR-0004](0004-architecture-and-dependency-rules.md)（E04-01）は，照明制御の判断関数と状態・イベント・判断の型を `domain` 層に置き，期限監視のロジックを `application` 層（時刻は引数），時刻源を `adapter` 層に置くと決めた．ドメインは時刻を受け取らず，期限切れはINPUT_TIMEOUT・ACK_TIMEOUTのイベントとして受ける（§4）．
- 事実: [ADR-0002](0002-differentiation-and-reuse.md)（E02-05）は，Typestate補助（F-05）を作らず，必要な箇所は通常Rustのジェネリクスと `PhantomData` で書くと決めた．代表的なtypestate系crate（typestate，sm）はリポジトリがarchivedである（[`landscape/rust-embedded.md`](../research/landscape/rust-embedded.md) §5.5，E02-02で確認）．
- 推測（E02-02の調査による）: 照明例題の状態はイベント（実行時の入力列）で決まるため，要求モードを型パラメータにしても実行時の分岐で型を選ぶ必要があり，Typestateの利点は限られる（[`landscape/rust-embedded.md`](../research/landscape/rust-embedded.md) §5.5）．本ADRの机上確認（下記「確認の記録」）はこの推測と矛盾しなかった．
- 未確認: 型の最終的な表現（E07-02），数値の幅と演算（E07-03），C ABIで状態をどう受け渡すか（E16-01），状態を値で受け渡すコピーコスト（E17-05）は未決である．本ADRはこれらを前提にせず，構成要素とその責務を決める．

## 決定

本ADRは照明例題のドメインについて，状態・イベント・判断の**構成要素と責務**を決める．以下のRustのコードは構成を示すための説明であり，名前・整数の幅・可視性の最終形はE07-02・E07-03が決める．ドメインのcrate名と置き場所はADR-0004・E04-02に従う（E08-02のDeliverablesにある `crates/domain-core` は，ADR-0002・ADR-0004により「`domain` 層の例題crate」と読み替える）．

### 1. 状態（State）の構成

状態は次の5つのフィールドの直積とする．要求モードは物理的な出力を表さない．照明制御が物理的な出力について知り得るのは確認済み出力だけである（`lighting.md` §4）．

```rust
pub struct State {
    mode: Mode,                      // 要求モード（目標）
    confirmed: ConfirmedOutput,      // 確認済み出力（観測）
    pending: Option<PendingCommand>, // 保留中指令（最大1件）
    last_ambient: Option<Lux>,       // 最終環境光（None = 未受信）
    next_id: CommandId,              // 次の指令ID（1〜65535）
}
pub enum Mode { Off, Manual(Brightness), Auto(Brightness), Fault(FaultReason) }
pub enum ConfirmedOutput { Unknown, Known(Brightness) }
pub struct PendingCommand { id: CommandId, target: Brightness }
pub enum FaultReason { ActuatorFailed, ActuatorNoResponse }
```

| ID | 決定 | 理由 |
|---|---|---|
| S-1 | 要求モード・確認済み出力・保留中指令を**別のフィールド**として持つ．要求モードの値から確認済み出力を推定しない | LGT-005（要求状態と確認状態の区別），仕様書§5 |
| S-2 | 確認済み出力は `Unknown` を持つ直和型とする．初期値と，一致した失敗応答・応答期限切れの後は `Unknown` | `lighting.md` §4，§6.2．0（消灯を確認）と不明を区別しないと復帰条件（LGT-003.2）を判定できない |
| S-3 | 保留中指令は `Option<PendingCommand>` とし，配列や待ち行列にしない．構造上，最大1件になる | LGT-005.2（最大1件・置き換えない） |
| S-4 | 保留中指令は指令IDだけでなく目標輝度を持つ | 一致した成功応答で確認済み出力をその目標輝度に更新するため（§6.2．機器は実際の輝度を返さない，§7.2） |
| S-5 | 指令IDの型は0を表現できない型（例: `NonZeroU16` を包む型）を第一候補とする．巡回（65535の次は1）はこの型の関数とする | 指令ID 0を発行に使わない（LGT-005.2）．最終形はE07-02 |
| S-6 | 最終環境光と次の指令IDも状態に含める | 遷移表の状態更新（`最終環境光:=…`）とCMD(t)の規則（§5.3）が参照するため．仕様書§5の最小構成（要求モード＋観測済み出力＋保留指令）に対する追加であり，E06-01の確定仕様に従う |
| S-7 | 状態は時刻・期限・タイマを持たない．期限の計測は期限監視（`application`）が持つ | ADR-0004 §4，CORE-04 |
| S-8 | フィールドは非公開とし，ドメインの外から状態を変える手段は初期状態の構築と判断関数（§3）だけとする | 保留中指令・FAULTの不変条件の所有者を照明制御に限る（`lighting.md` §3）．C ABIやシナリオ再生で任意の状態を復元する必要が出た場合の検証付き構築関数はE16-01・E15-01で決める（仮定A-3） |
| S-9 | 状態は所有権を持つ値（`Copy` 可能な小さな値）として扱い，参照や内部可変性で共有しない | 純粋関数（CORE-04），C ABI・シナリオ再生での受け渡し（LGT-006，SIM-01）．コピーコストはE17-05で計測する |

### 2. イベント（Event）の構成

イベントは9種（`lighting.md` §5.1）の直和型とし，**値は検証前の整数**で持つ．

```rust
pub enum Event {
    ReqOff, ReqManual { level: u32 }, ReqAuto, Sample { lux: u32 }, InputTimeout,
    AckOk { id: u32 }, AckFail { id: u32 }, AckTimeout { id: u32 }, Reset,
}
```

- E-1: イベントの値は，範囲外の値（輝度101以上，照度100001以上，指令ID 0と65536以上）を少なくとも1つ表現できる型にする．検証済みの型（`Brightness`，`CommandId` 等）をイベントに入れない．理由: 範囲外の値に対するERRORの判断は照明制御が下し，ホスト直接呼出しとC ABI経由で一致させる必要がある（`lighting.md` §5.2，§7.3，LGT-006.1）．検証済みの型をイベントに入れると，ERRORを判断する場所がアダプタに移り，経路ごとの一致を判断関数の差分テストで確かめられなくなる．整数の幅はE07-03・E16-01で決める．
- E-2: 負値・小数・欠損はアダプタの受信エラーとし，照明制御へ渡さない（`lighting.md` §7.1）．このため符号なし整数でよい．

### 3. 判断（Decision）の構成

判断関数の形を次のとおりとする．

```rust
pub fn decide(state: &State, event: Event) -> Decision;

#[must_use]
pub enum Decision {
    Accepted { next: State, command: Command, reason: AcceptedReason },
    SafeSide { next: State, command: Command, reason: SafeSideReason },
    Rejected(RejectedReason),
    Ignored(IgnoredReason),
    Error(InputError),
}
pub enum Command { NoChange, Set { id: CommandId, level: Brightness }, Off { id: CommandId } }
```

| ID | 決定 | 理由 |
|---|---|---|
| D-1 | 判断は判断種別ごとのバリアントを持つ直和型とする．状態を変えうるACCEPTED・SAFE_SIDEだけが次状態と指令のフィールドを持つ．REJECTED・IGNORED・ERRORは理由コードだけを持つ | 「REJECTED・IGNORED・ERRORは状態を変えず指令を出さない」（`lighting.md` §5.5，LGT-004.4）を，判断関数の実装の正しさではなく型の構造で満たす |
| D-2 | 理由コードは判断種別ごとに別の列挙型とする（`AcceptedReason` 4種，`SafeSideReason` 5種，`RejectedReason` 2種，`IgnoredReason` 3種，`InputError` 3種．`lighting.md` §5.5の17種を分割） | 判断種別と理由コードの不整合（例: SAFE_SIDEでINVALID_SAMPLE）を構築できなくする |
| D-3 | 判断関数は状態を参照で受け，次状態を新しい値で返す．REJECTED・IGNORED・ERRORの次状態は呼出し元が持つ現在の状態そのものとする．比較・記録用に，判断種別・理由コード・指令・次状態を平坦な値として取り出す関数（例: `kind()`，`reason()`，`command()`，`next_state(current)`）を `Decision` に置く | 期限監視へ判断種別と指令IDを渡す契約（§7.4），ゴールデン期待値との比較（E06-02），C ABIでの表現（E16-01）が平坦な組を必要とするため |
| D-4 | 判断関数は1回の呼出しで指令を高々1つ返す．待ち行列・再送・ループを持たない | RT-01（無制限リトライ禁止），`lighting.md` §5.4 |
| D-5 | 判断関数はイベントの全バリアントと要求モードの全バリアントを，ワイルドカード腕なしのmatchで扱う．遷移表の各組の行の判定順（priority）をmatchの腕またはif列の順序に対応させる | CORE-03．ワイルドカード禁止の確認方法はE08-02 |
| D-6 | `Command::Set` の輝度は1〜100とし，0のSETを返さない．型で0を除くか（例: 1〜100の別の値型），判断関数の不変条件とテストで保証するかはE07-02で決める | `lighting.md` §5.3（0のSETは存在しない） |

却下した選択肢:

| 選択肢 | 却下の理由 |
|---|---|
| 判断を（判断種別，次状態，指令，理由コード）の4フィールドの直積で返す | ERRORで次状態や指令を変えた値を構築でき，LGT-004.4を型で防げない．判断種別と理由コードの不整合も構築できる |
| `decide(state, event) -> Result<Decision, InputError>` とする | ERRORも判断の一種であり（`lighting.md` §5.5），期限監視と差分テストは全ての判断を同じ形で受け取る．`Result` にすると呼出し側で `Err` の経路だけ記録や期限監視への通知が漏れやすい．ただしドメインの内部では §4のとおり `Result` を使う |
| 要求モードと保留中指令を1つの列挙型に合成する（例: `ManualAwaitingAck`） | 要求モード4種×保留中指令の有無×確認済み出力の組合せでバリアントが増え，遷移表の行と型の対応が崩れる．要求モードの変化（保留中でも変わる，§5.3）と保留中指令の解消が独立に起こるため，直積で持つ方が仕様に一致する |
| 状態機械ライブラリ（statig等）で状態を表す | ADR-0002でベースラインDとしてのみ使うと決めた．本ADRは通常Rustの直和型・直積型で書く |

### 4. Error（入力不正）と安全側判断（消灯）の区別

| 区分 | 判断種別 | 発生する場所 | 状態と指令 | 型での表現 |
|---|---|---|---|---|
| エラー（入力不正） | ERROR | イベントの値の検証（判断関数の最初の段階） | 変えない・出さない | 検証は `fn validate(Event) -> Result<ValidEvent, InputError>` とし，`Err` を `Decision::Error` に写す |
| 安全側判断（消灯） | SAFE_SIDE | 検証済みのイベントに対する遷移（INPUT_TIMEOUT，一致した失敗応答・応答期限切れ） | 更新しうる．CMD(0)を判定しうる | `Decision::SafeSide`．`Result` の `Err` ではなく通常の判断として返す |
| 拒否 | REJECTED | 遷移（FAULT中の点灯要求，条件を満たさないRESET） | 変えない・出さない | `Decision::Rejected` |
| 無視 | IGNORED | 遷移（一致しない応答，FAULT以外のRESET） | 変えない・出さない | `Decision::Ignored` |

- X-1: 判断関数は内部で「検証」と「遷移」の2段階に分ける．検証は `Result` を返し，失敗は入力不正（ERROR）だけを表す．遷移は検証済みのイベントだけを受け取り，全ての組で `Decision` のERROR以外のバリアントを返す（遷移が `InputError` を作らない）．これによりCORE-03の「明示的エラー」を `Result` の型で表し，検証の段階と判定の順序（遷移表で範囲外の判定がpriority 1にあること）を一致させる．
- X-2: 安全側判断を `Err` として返さない．`Err` を `?` で上位へ渡す書き方をすると，同時に返すべき消灯指令と次状態が失われるためである．安全側判断の消灯指令は，アダプタが通常の指令として実行する（ADR-0004，ARCH-02）．
- X-3: 期限切れ（INPUT_TIMEOUT・ACK_TIMEOUT）はイベントであり，エラーではない．ACK_TIMEOUTの指令IDが範囲外であればERROR，範囲内で一致しなければIGNOREDとする（`lighting.md` §5.2，§6.2）．

### 5. 重複応答・順序違い応答の扱い

応答（ACK_OK・ACK_FAIL）と応答期限切れ（ACK_TIMEOUT）は次の順で扱う．`lighting.md` §6.2と遷移表をこのモデルでの決定として固定する．

| ID | 決定 |
|---|---|
| R-1 | 最初に指令IDの範囲を検証する．0または65536以上はERROR（INVALID_COMMAND_ID）とし，状態を変えない．照合（R-2）より前に行う |
| R-2 | 範囲内の指令IDは**保留中指令とだけ**照合する．一致（保留中指令があり，指令IDが等しい）したものだけを処理する．過去に発行した指令IDの履歴は持たない |
| R-3 | 一致しない応答はIGNORED（STALE_OR_DUPLICATE_ACK），一致しない応答期限切れはIGNORED（STALE_ACK_TIMEOUT）とし，確認済み出力を含む状態を一切変えない |
| R-4 | 次の場合は全てR-3に該当する: 同じ応答の2回目（1回目の処理で保留中指令がなしになるため），同じ指令IDへの成功応答の後の失敗応答（とその逆），応答期限切れで解消した指令への遅延応答，応答の後に届いた応答期限切れ，保留中指令がない状態での応答，まだ発行していない指令IDの応答 |
| R-5 | 応答期限切れの後に届いた成功応答で確認済み出力を更新しない．確認済み出力は `Unknown` のまま残り，FAULTからの復帰には消灯指令（REQ_OFF）の成功応答が必要になる（復帰条件．LGT-003.2）．機器が実際に点灯した可能性はあるが，照合できない応答を出力の根拠にしない（保守的な側に倒す） |
| R-6 | 同じ時刻に入力と期限切れが重なった場合の処理順（入力が先），要求・SAMPLEの到着順の保証は，判断関数ではなく呼出し側（入力受信アダプタと期限監視）の責務とする（`lighting.md` §5.4，§6.2）．判断関数は渡された順に1つずつ処理する |
| R-7 | 指令IDの巡回による誤一致（65535回の発行後に古い応答が届く）は起こらない前提とし，判断関数では検出しない（`lighting.md` §9の未検証の前提．検証はE25-03） |

却下した選択肢:

| 選択肢 | 却下の理由 |
|---|---|
| 直近に発行した指令IDの履歴（有限長の配列）を持ち，「重複」と「未知のID」を区別する | 仕様の理由コードは両者を区別しない（STALE_OR_DUPLICATE_ACK）．履歴の長さという新しい仮値と状態の大きさが増える．区別が必要になった場合は新しいADRで追加する |
| 一致しない応答をERRORとする | 値は仕様の範囲内であり，ERRORの定義（値が範囲外）に当たらない．ERRORにすると入力不正と通信の遅延・重複を区別できなくなる |
| 遅延した成功応答で確認済み出力を更新する | 保留中指令が既になく，どの目標輝度の応答かを状態から決められない．R-2の「保留中指令とだけ照合」と矛盾する |

### 6. Typestateの適用基準

Typestate（状態を型パラメータで表し，許さない操作をコンパイルエラーにする書き方）は，次の**全て**を満たす操作列にだけ適用する．満たさない場合は直和型と網羅的match（§3）で表す．

| ID | 基準 |
|---|---|
| TC-1 | 操作の順序がプログラムの組立て（Composition rootや呼出し手順のコード）で決まり，外部からの入力の値や到着順で決まらない |
| TC-2 | 次の状態の型を，実行時の値で分岐せずに決められる（遷移が一本道，または分岐が呼出し側のコードで静的に決まる） |
| TC-3 | 順序の違反はプログラムの誤りであり，ERROR・REJECTED等の判断として記録すべき入力ではない |
| TC-4 | その状態をC ABIを越えて受け渡したり，シナリオ再生や証跡のために値として保存・比較したりする必要がない |

具体的な実装と，同じ禁止を実行時検査で書いた場合との比較はE08-03が行う．E08-03は下表の「適用」の行だけを対象とし，「不適用」の行にTypestateを使わない．

| 区分 | 対象 | 基準の判定 | 決定 |
|---|---|---|---|
| 適用 TS-1 | 照明制御の呼出し手順（`application`）の準備: 未設定 → 設定済み（期限値を検証して受け取った） → 実行中（起動時刻を受け取り，入力期限の起点を設定した）．禁止する操作: 設定前のイベント処理，起動前のイベント処理，設定の二重適用，起動の二重実行 | TC-1〜TC-4を全て満たす（Composition rootが一度だけ行う一本道の手順．入力期限の起点は起動時刻（`lighting.md` §5.4）であり，起動前にイベントを処理すると起点が未定義になる） | 適用する．E08-03で実装し，禁止する4操作それぞれのcompile-failテストを置く |
| 候補 TS-2 | 1イベントの処理手順（`application`）: 判断 → 期限監視への通知（`lighting.md` §7.4） → 指令の実行．通知を省いて次のイベントへ進むことを禁止する | TC-1・TC-3・TC-4を満たす．TC-2も満たすが，1つの関数の中の順序であり，通常の関数の逐次実行と `#[must_use]` で足りる可能性が高い（推測） | E08-03が実行時検査・通常のコードと比較して採否を決める．採らない場合もその理由を記録する |
| 不適用 NT-1 | 要求モード（Off／Manual／Auto／Fault）を型パラメータにする（例: `Light<Fault>`） | TC-1・TC-2を満たさない．次の要求モードはイベントの種類と値，保留中指令・確認済み出力の値（条件MATCHES_PENDING・RECOVERY_CONDITION）で決まり，結局は実行時の直和型で型を選ぶ必要がある．TC-4も満たさない（LGT-006，SIM-01で状態を値として比較する） | 適用しない．§3の直和型と網羅的matchで表す |
| 不適用 NT-2 | 保留中指令の有無（応答待ち／応答待ちでない）を型で表し，応答待ちでない状態では応答を受け付けない | TC-1・TC-3を満たさない．応答・重複応答・遅延応答・応答期限切れはいつでも届く外部入力であり，コンパイルエラーではなくIGNORED等の判断として記録する必要がある（§5） | 適用しない |
| 不適用 NT-3 | FAULTからの復帰（RESET）を，復帰条件を満たした型でだけ呼べるようにする | TC-2・TC-3を満たさない．復帰条件は確認済み出力と保留中指令の実行時の値で決まり，満たさないRESETはREJECTEDとして記録する（LGT-003.2） | 適用しない |
| 不適用 NT-4 | C ABIの境界で，初期化前・初期化後のハンドルを型で区別する | TC-4を満たさない．Cの呼出し側にRustの型の区別は届かない | 適用しない．順序の違反は境界での実行時検査とエラーコードで扱う（E16-01） |

### 7. 要求と構成要素の対応（LGT-003〜005）

| 要求ID | 担う構成要素 | 構造で満たす部分 | 判断関数とテストで満たす部分 | 遷移表の行 |
|---|---|---|---|---|
| LGT-003.1 FAULT中のREQ_MANUAL・REQ_AUTOの拒否 | `Mode::Fault`，`Decision::Rejected(FaultActive)` | 拒否は次状態を持たないバリアントのため，状態を変えられない（D-1） | 範囲外の輝度を先にERRORとする判定順（X-1） | T-053〜T-055 |
| LGT-003.2 復帰条件を満たすRESETのみ許可 | 条件RECOVERY_CONDITIONが読む `pending`（`None`）と `confirmed`（`Known(0)`），`Decision::Accepted(ResetAccepted)`／`Rejected(RecoveryConditionNotMet)`／`Ignored(NotInFault)` | 確認済み出力の「不明」と「0」を区別できる（S-2） | 条件の判定．FAULTから抜ける唯一の行がRESETの受理であること（モデル検査はE24系） | T-017，T-034，T-051，T-052，T-068，T-069 |
| LGT-003.3 FAULTへは一致した失敗応答・応答期限切れでのみ遷移 | `Mode::Fault(FaultReason)`，`Decision::SafeSide(ActuatorFailed／ActuatorNoResponse)`，照合（R-2） | 故障理由を必ず持つ（`Fault(FaultReason)`） | 遷移の条件（MATCHES_PENDING） | T-012，T-015，T-029，T-032，T-046，T-049 |
| LGT-003.4 FAULT中に指令を出すのはREQ_OFFのみ | `Mode::Fault`，`Command`，CMD(t)の規則 | なし（指令を出す行と出さない行はどちらもACCEPTED・SAFE_SIDEであり，型では区別しない） | 判断関数の実装と遷移表検査（`check_lighting_spec.py`）・行単位テスト | T-052，T-058，T-060，T-063，T-066 |
| LGT-004.1 入力期限切れで消灯を目標とする | `Event::InputTimeout`，`Decision::SafeSide(InputTimeoutSafeOff)`，`last_ambient` | 安全側判断は次状態と指令を持つ通常の判断（X-2） | 次の要求モードをOFF（FAULTは維持）にし，CMD(0)を判定する | T-007，T-024，T-041，T-058 |
| LGT-004.2 期限監視が500 msで1回生成 | 期限監視（`application`）．状態は時刻を持たない（S-7） | `Decision` の判断種別（ERRORか否か）を期限監視へ渡せる（D-3） | 期限監視の境界値テスト（E15系） | （遷移表の外．`lighting.md` §5.4，§7.4） |
| LGT-004.3 入力回復後も自動で点灯に戻らない | `last_ambient`（未受信に戻す），`Mode::Off` | なし | OFFでのSAMPLEは最終環境光だけを更新する | T-006，T-007，T-024，T-041，T-058 |
| LGT-004.4 SAFE_SIDEとERRORの区別 | `Decision::SafeSide` と `Decision::Error`（別バリアント），検証の `Result`（X-1） | ERRORは次状態・指令を持たない（D-1）．理由コードの型が別（D-2） | 検証を遷移より先に行う | 全ERROR行（20行）と全SAFE_SIDE行（12行） |
| LGT-005.1 要求モードと確認済み出力を別に保持 | `mode` と `confirmed`（S-1，S-2） | 別のフィールドである | 確認済み出力を一致した成功応答でのみ値にし，失敗・期限切れで `Unknown` にする | T-009，T-026，T-043，T-060 |
| LGT-005.2 保留中指令は最大1件，置き換えない．指令IDは1〜65535を巡回 | `pending: Option<PendingCommand>`（S-3），`next_id: CommandId`（S-5），CMD(t)の規則1 | 最大1件．指令ID 0を表現できない（S-5を採った場合） | 保留中の間に新しい指令を出さない．65535の次は1 | T-009，T-026，T-043 ほかCMD(t)を持つ行 |
| LGT-005.3 一致しない応答・応答期限切れはIGNORED | 照合（R-2〜R-4），`Decision::Ignored` | 無視は次状態を持たない（D-1） | 照合の実装 | T-010，T-013，T-016，T-027，T-030，T-033，T-044，T-047，T-050，T-061，T-064，T-067 |
| LGT-005.4 一致した失敗応答・期限切れで確認済み出力を不明に．再送しない | `confirmed = Unknown`，D-4 | 1回の判断で指令は高々1つ（D-4） | 状態更新の実装 | T-012，T-015，T-029，T-032，T-046，T-049，T-063，T-066 |
| LGT-005.5 指令IDの範囲外はERROR | `Event` の値は検証前の整数（E-1），`InputError::InvalidCommandId` | 範囲外の値をイベントで表現できる | 検証（R-1） | T-008，T-011，T-014，T-025，T-028，T-031，T-042，T-045，T-048，T-059，T-062，T-065 |
| LGT-005.6 発行した全ての指令が解消される | `pending` を置き換えない（S-3，CMD(t)の規則1），期限監視のACK_TIMEOUT | 置き換える操作を持たない | 一致した応答・期限切れがIGNOREDにならないことのプロパティテスト（E08-02） | T-015，T-032，T-049 |

### 8. 仕様書§5の例との差分

| 項目 | 仕様書§5の例 | 本ADR | 理由 |
|---|---|---|---|
| `Event` | `Request(Request)`，`Sample(Sample)`，`Timeout`，`Ack(Ack)`，`Reset` | 9種（`lighting.md` §5.1）に分け，値は検証前の整数 | E06-01が期限切れと応答を分けた．ERRORを判断関数で下すため（E-1） |
| `Command` | `Set(Brightness)`，`Off` | `Set { id, level }`，`Off { id }` | 応答との照合に指令IDが必要（§5） |
| `decide` の引数 | `state: State`（値渡し） | `state: &State`（参照），次状態は値で返す | REJECTED・IGNORED・ERRORで呼出し元が現在の状態をそのまま使えるため（D-3）．どちらも純粋関数であり，コピーコストの差はE17-05で測る（仮定A-4） |
| `Decision` | 中身は未定義 | 判断種別ごとの直和型（D-1，D-2） | LGT-004.4を構造で満たすため |

## 影響

- E07-02は，§1〜§3の構成（フィールド，直和型，理由コードの分割）を型として実装する．名前・幅・可視性の最終形と，S-5・D-6の選択はE07-02が決め，本ADRと異なる場合はPRで理由を記録する．
- E08-02は，§3〜§5の判断関数を実装する．X-1の2段階構成，D-5（ワイルドカードなし）と，§7の「判断関数とテストで満たす部分」をテストで確かめる．
- E08-03は，§6の基準に従いTS-1を実装し，TS-2の採否を比較で決める．NT-1〜NT-4にはTypestateを使わない．
- E16-01は，`Decision` の平坦な表現（D-3）をC ABIの判断種別・理由コード・指令の符号化の基にする．状態をハンドルで持つか値で持つかを決める（仮定A-3）．
- E11-06（遷移メタデータ）・E24系（モデル検査）は，§7の対応表と遷移表の行IDを入力にできる．
- 判断の直和型は，平坦な4フィールドの組より型の数が増える（理由コードの列挙型が5つ）．通常Rustとの比較でこの分割の価値を確かめるのはE07-05である．

## 仮定

| ID | 仮定 | 確認方法 | 担当Issue |
|---|---|---|---|
| A-1 | §1〜§3の構成で，遷移表の全69行を表現できる | 机上確認（下記「確認の記録」．実施済み）．実装後はゴールデン全シナリオとの一致で確かめる | E08-02，E06-02 |
| A-2 | 判断種別ごとの直和型と理由コードの分割（D-1，D-2）は，平坦な組より変更の手間を増やさない | 変更タスク（Welcomeモード追加等）で修正箇所数を比べる | E07-05，E06-04 |
| A-3 | 状態はドメインの外で構築せずに済む（S-8）．C ABI・シナリオ再生で任意の状態から始める必要が出たら，検証付きの構築関数を追加する | C ABI契約とシナリオ形式の決定時に確認 | E16-01，E15-01 |
| A-4 | 状態と判断のコピーコストは性能予算の範囲に収まる．参考値として，説明用の型のスケッチ（`aarch64-apple-darwin`，rustc 1.97.1）では `State` が20バイト，`Decision` が28バイトだった．ターゲットでの値と実行時間は未測定 | ターゲット上での計測 | E17-05 |
| A-5 | TS-2を採らなくても，期限監視への通知漏れは通常のコードとテストで防げる | E08-03の比較 | E08-03 |
| A-6 | 指令IDの巡回による誤一致は起こらない（R-7） | 故障モード分析 | E25-03 |

## 確認の記録

### 机上確認1: 遷移表の全行の表現可能性（2026-12-07）

目的: Verification Planの「E06-01の遷移表の全行がこのモデルで表現できることを机上で確認」を，判定の規則を固定したスクリプトで行う．作業はリポジトリ外の作業領域で行い，スクリプトはリポジトリに含めない（内容はPR本文に記録する）．

環境: macOS（aarch64），Python 3.14.2．入力: ソースコミット `cd0529d`（develop）の `docs/requirements/lighting-transitions.csv`（SHA-256 `7666a5ca47de69f0df0975ab55cb0ffa98ca47900a41db608481111a1edb90b1`）．スクリプト `desk_check.py`（SHA-256 `d15124a5138508b5ac816295cf4c7cef35180c5d16782c5f2c004d772b493621`）．

各行について次を判定した: M1 判断種別が `Decision` のちょうど1つのバリアントに対応する，M2 次状態・指令を持たないバリアント（Rejected・Ignored・Error）に対応する行は状態更新なし・NO_CHANGE・次状態＝元の状態である，M3 理由コードがそのバリアントの理由コードの型に含まれる（D-2），M4 状態更新の変数が全て `State` のフィールドまたは `Mode` のパラメータである，M5 次の要求モードの種類が変わるときにそのパラメータが状態更新で与えられる，M6 指令がNO_CHANGEまたはCMD(t)（tは0・要求輝度・自動輝度・目標出力）である，M7 条件が状態のフィールドとイベントの値だけを読む．

| ケース | 入力 | 結果 |
|---|---|---|
| 正例 | 遷移表（69行） | 違反0件，終了コード0．対応するバリアントの内訳: Accepted 19行，SafeSide 12行，Rejected 3行，Ignored 15行，Error 20行 |
| 負例 | 遷移表の写しを3箇所変更（T-002のERROR行の指令をCMD(0)に，T-054のREJECTED行に状態更新を追加，T-068の理由コードを未定義の値に） | 違反3件（T-002 M2，T-054 M2，T-068 M3），終了コード1 |

制限: 表の列の値と本ADRの構成要素の対応を確かめたものであり，判断関数の動作（CMD(t)の規則の正しさ，状態更新の結果の値）は確かめていない．それはE08-02の実装とゴールデン期待値との比較で確かめる．

### 机上確認2: 型のスケッチとTypestate TS-1の禁止操作（2026-12-07）

目的: §1〜§3の構成が `no_std` のRustの型として書けること，TS-1の禁止操作がコンパイルエラーになることを確かめる．スケッチはリポジトリに含めない（E07-02・E08-03の成果物と重ならないようにするため）．

環境: rustc 1.97.1（8bab26f4f 2026-07-14），ホスト `aarch64-apple-darwin`．スケッチ `types.rs`（SHA-256 `ce109a8304d60d8a047c32bb2367948118c412088c16910f8446f7555ae3ce90`）．

| ケース | 内容 | 結果 |
|---|---|---|
| 正例1 | `#![no_std]`，`#![forbid(unsafe_code)]` のライブラリとしてホストと `thumbv7em-none-eabihf` でコンパイル | 両方とも成功 |
| 正例2 | 未設定 → `configure` → `start` → `handle` の順に呼ぶ | 成功．`size_of::<State>()` = 20，`size_of::<Decision>()` = 28 |
| 負例 | 未設定の状態で `handle` を呼ぶ | コンパイルエラー（`error[E0599]: no method named handle found for struct Shell<Unconfigured>`），終了コード1 |

制限: TS-1の4つの禁止操作のうち確かめたのは「設定前のイベント処理」の1件だけである．残りとエラーメッセージの文書化はE08-03で行う．サイズはホストでの参考値であり，ターゲットでの値は測っていない．

## 参考

- 仕様書 `docs/katadrive_agent_spec_v0.2.md` §4（CORE-02，CORE-03，CORE-04，RT-01，SIM-01），§5
- [`docs/requirements/lighting.md`](../requirements/lighting.md) §2〜§7，§9，[`docs/requirements/lighting-transitions.csv`](../requirements/lighting-transitions.csv)（E06-01）
- [ADR-0002](0002-differentiation-and-reuse.md)，[`docs/research/build-reuse-integrate.md`](../research/build-reuse-integrate.md)（F-04，F-05）
- [ADR-0004](0004-architecture-and-dependency-rules.md)，[`docs/architecture/overview.md`](../architecture/overview.md)
- [`docs/research/landscape/rust-embedded.md`](../research/landscape/rust-embedded.md) §5.5（typestate系crateの調査．E02-02）
- Rust標準ライブラリ `core::num::NonZeroU16` — https://doc.rust-lang.org/core/num/type.NonZeroU16.html （確認日: 2026-12-07．型の存在はローカルのrustc 1.97.1で確認した．ページ本文は本ADRでは読んでいない）
- `core::marker::PhantomData` — https://doc.rust-lang.org/core/marker/struct.PhantomData.html （確認日: 2026-12-07．ローカルのrustc 1.97.1でスケッチをコンパイルして使用を確認した．ページ本文は本ADRでは読んでいない）
