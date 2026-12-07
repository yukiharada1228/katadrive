## edge: StrictDoc ReqIF (string) -> generic reader

- entries: {'original': 5, 'recovered': 5, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 1/5
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=5 |  |
| parent | equal=5 |  |
| version | equal=5 |  |
| status | equal=5 |  |
| statement | changed=4, equal=1 | {"id": "ZZZ-01.1", "original": "廃止済みの要求．後継は ZZZ-01.2 と ZZZ-01.3 である", "recovered": "\\u5ec3\\u6b62\\u6e08\\u307f\\u306e\\u8981\\u6c42\\uff0e\\u5f8c\\u7d99\\u306f ZZZ-01.2 \\u3068 ZZZ-01.3 \\u3067\\u3042\\u308b"} |
| statement_sha256 | equal=5 |  |
| verification.text | changed=4, equal=1 | {"id": "ZZZ-01.1", "original": "レビュー", "recovered": "\\u30ec\\u30d3\\u30e5\\u30fc"} |
| verification.methods | equal=5 |  |
| source.path | equal=5 |  |
| source.section | equal=5 |  |
| source.table | absent=4, equal=1 |  |
| deprecated.reason | absent=4, changed=1 | {"id": "ZZZ-01.1", "original": "分割のため廃止 <理由> & \"引用\"", "recovered": "\\u5206\\u5272\\u306e\\u305f\\u3081\\u5ec3\\u6b62 <\\u7406\\u7531> & \"\\u5f15\\u7528\""} |
| deprecated.issue | absent=4, equal=1 |  |
| deprecated.superseded_by | absent=4, equal=1 |  |
## edge: StrictDoc ReqIF (xhtml) -> generic reader

- entries: {'original': 5, 'recovered': 5, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 3/5
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=5 |  |
| parent | equal=5 |  |
| version | equal=5 |  |
| status | equal=5 |  |
| statement | changed=2, equal=3 | {"id": "ZZZ-01.3", "original": "複数行の本文．\n二行目．\n\n空行のあとの三行目", "recovered": "複数行の本文．\n                二行目．\n\n空行のあとの三行目"} |
| statement_sha256 | equal=5 |  |
| verification.text | equal=5 |  |
| verification.methods | equal=5 |  |
| source.path | equal=5 |  |
| source.section | equal=5 |  |
| source.table | absent=4, equal=1 |  |
| deprecated.reason | absent=4, equal=1 |  |
| deprecated.issue | absent=4, equal=1 |  |
| deprecated.superseded_by | absent=4, equal=1 |  |
## edge: generic writer -> generic reader (control)

- entries: {'original': 5, 'recovered': 5, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 5/5
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=5 |  |
| parent | equal=5 |  |
| version | equal=5 |  |
| status | equal=5 |  |
| statement | equal=5 |  |
| statement_sha256 | equal=5 |  |
| verification.text | equal=5 |  |
| verification.methods | equal=5 |  |
| source.path | equal=5 |  |
| source.section | equal=5 |  |
| source.table | absent=4, equal=1 |  |
| deprecated.reason | absent=4, equal=1 |  |
| deprecated.issue | absent=4, equal=1 |  |
| deprecated.superseded_by | absent=4, equal=1 |  |
## edge: generic ReqIF (integer version) -> StrictDoc import

- entries: {'original': 5, 'recovered': 5, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 1/5
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=5 |  |
| parent | equal=5 |  |
| version | equal=5 |  |
| status | equal=5 |  |
| statement | changed=4, equal=1 | {"id": "ZZZ-01.1", "original": "廃止済みの要求．後継は ZZZ-01.2 と ZZZ-01.3 である", "recovered": "å»æ­¢æ¸ã¿ã®è¦æ±ï¼å¾ç¶ã¯ ZZZ-01.2 ã¨ ZZZ-01.3 ã§ãã"} |
| statement_sha256 | equal=5 |  |
| verification.text | changed=4, equal=1 | {"id": "ZZZ-01.1", "original": "レビュー", "recovered": "ã¬ãã¥ã¼"} |
| verification.methods | equal=5 |  |
| source.path | equal=5 |  |
| source.section | equal=5 |  |
| source.table | absent=4, equal=1 |  |
| deprecated.reason | absent=4, changed=1 | {"id": "ZZZ-01.1", "original": "分割のため廃止 <理由> & \"引用\"", "recovered": "åå²ã®ããå»æ­¢ <çç±> & \"å¼ç¨\""} |
| deprecated.issue | absent=4, equal=1 |  |
| deprecated.superseded_by | absent=4, equal=1 |  |
## edge: generic ReqIF (string version) -> StrictDoc import

- entries: {'original': 5, 'recovered': 5, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 1/5
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=5 |  |
| parent | equal=5 |  |
| version | equal=5 |  |
| status | equal=5 |  |
| statement | changed=4, equal=1 | {"id": "ZZZ-01.1", "original": "廃止済みの要求．後継は ZZZ-01.2 と ZZZ-01.3 である", "recovered": "å»æ­¢æ¸ã¿ã®è¦æ±ï¼å¾ç¶ã¯ ZZZ-01.2 ã¨ ZZZ-01.3 ã§ãã"} |
| statement_sha256 | equal=5 |  |
| verification.text | changed=4, equal=1 | {"id": "ZZZ-01.1", "original": "レビュー", "recovered": "ã¬ãã¥ã¼"} |
| verification.methods | equal=5 |  |
| source.path | equal=5 |  |
| source.section | equal=5 |  |
| source.table | absent=4, equal=1 |  |
| deprecated.reason | absent=4, changed=1 | {"id": "ZZZ-01.1", "original": "分割のため廃止 <理由> & \"引用\"", "recovered": "åå²ã®ããå»æ­¢ <çç±> & \"å¼ç¨\""} |
| deprecated.issue | absent=4, equal=1 |  |
| deprecated.superseded_by | absent=4, equal=1 |  |
## edge: registry -> SDoc -> StrictDoc JSON -> registry

- entries: {'original': 5, 'recovered': 5, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 5/5
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=5 |  |
| parent | equal=5 |  |
| version | equal=5 |  |
| status | equal=5 |  |
| statement | equal=5 |  |
| statement_sha256 | equal=5 |  |
| verification.text | equal=5 |  |
| verification.methods | equal=5 |  |
| source.path | equal=5 |  |
| source.section | equal=5 |  |
| source.table | absent=4, equal=1 |  |
| deprecated.reason | absent=4, equal=1 |  |
| deprecated.issue | absent=4, equal=1 |  |
| deprecated.superseded_by | absent=4, equal=1 |  |
## edge: StrictDoc ReqIF (string) -> StrictDoc import

- entries: {'original': 5, 'recovered': 5, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 4/5
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=5 |  |
| parent | equal=5 |  |
| version | equal=5 |  |
| status | equal=5 |  |
| statement | changed=1, equal=4 | {"id": "ZZZ-01.4", "original": "末尾に空白がある本文 ", "recovered": "末尾に空白がある本文"} |
| statement_sha256 | equal=5 |  |
| verification.text | equal=5 |  |
| verification.methods | equal=5 |  |
| source.path | equal=5 |  |
| source.section | equal=5 |  |
| source.table | absent=4, equal=1 |  |
| deprecated.reason | absent=4, equal=1 |  |
| deprecated.issue | absent=4, equal=1 |  |
| deprecated.superseded_by | absent=4, equal=1 |  |
## edge: StrictDoc ReqIF (xhtml) -> StrictDoc import

- entries: {'original': 5, 'recovered': 5, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 4/5
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=5 |  |
| parent | equal=5 |  |
| version | equal=5 |  |
| status | equal=5 |  |
| statement | changed=1, equal=4 | {"id": "ZZZ-01.4", "original": "末尾に空白がある本文 ", "recovered": "末尾に空白がある本文"} |
| statement_sha256 | equal=5 |  |
| verification.text | equal=5 |  |
| verification.methods | equal=5 |  |
| source.path | equal=5 |  |
| source.section | equal=5 |  |
| source.table | absent=4, equal=1 |  |
| deprecated.reason | absent=4, equal=1 |  |
| deprecated.issue | absent=4, equal=1 |  |
| deprecated.superseded_by | absent=4, equal=1 |  |
## lighting: StrictDoc ReqIF (string) -> generic reader

- entries: {'original': 22, 'recovered': 22, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 0/22
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=22 |  |
| parent | equal=22 |  |
| version | equal=22 |  |
| status | equal=22 |  |
| statement | changed=22 | {"id": "LGT-001.1", "original": "要求モードはOFF・MANUAL・AUTO・FAULTのちょうど一つであり，同時に二つを取らない", "recovered": "\\u8981\\u6c42\\u30e2\\u30fc\\u30c9\\u306fOFF\\u30fbMANUAL\\u30fbAUTO\\u30fbFAULT\\u306e\\u3061\\u3087\\u3046\\u3069\\u4e00\\u3064\\u3067\\u3042\\u308a\\uff0c\\u540c\\u6642\\u306b\\u4e8c\\u3064\\u3092\\u53d6\\u3089\\u306a\\u3044"} |
| statement_sha256 | equal=22 |  |
| verification.text | changed=22 | {"id": "LGT-001.1", "original": "型またはデータ表現のレビュー，表現できない組合せのcompile-fail（言語が対応する場合）または不正状態の構築失敗テスト", "recovered": "\\u578b\\u307e\\u305f\\u306f\\u30c7\\u30fc\\u30bf\\u8868\\u73fe\\u306e\\u30ec\\u30d3\\u30e5\\u30fc\\uff0c\\u8868\\u73fe\\u3067\\u304d\\u306a\\u3044\\u7d44\\u5408\\u305b\\u306ecompile-fail\\uff08\\u8a00\\u8a9e\\u304c\\u5bfe\\u5fdc\\u3059\\u308b\\u5834\\u5408\\uff09\\u307e\\u305f\\u306f\\u4e0d\\u6b63\\u72b6\\u614b\\u306e\\u69cb\\u7bc9\\u5931\\u6557\\u30c6\\u30b9\\u30c8"} |
| verification.methods | equal=22 |  |
| source.path | equal=22 |  |
| source.section | equal=22 |  |
| source.table | equal=22 |  |
| deprecated.reason | absent=22 |  |
| deprecated.issue | absent=22 |  |
| deprecated.superseded_by | absent=22 |  |
## lighting: StrictDoc ReqIF (xhtml) -> generic reader

- entries: {'original': 22, 'recovered': 22, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 22/22
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=22 |  |
| parent | equal=22 |  |
| version | equal=22 |  |
| status | equal=22 |  |
| statement | equal=22 |  |
| statement_sha256 | equal=22 |  |
| verification.text | equal=22 |  |
| verification.methods | equal=22 |  |
| source.path | equal=22 |  |
| source.section | equal=22 |  |
| source.table | equal=22 |  |
| deprecated.reason | absent=22 |  |
| deprecated.issue | absent=22 |  |
| deprecated.superseded_by | absent=22 |  |
## lighting: generic writer -> generic reader (control)

- entries: {'original': 22, 'recovered': 22, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 22/22
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=22 |  |
| parent | equal=22 |  |
| version | equal=22 |  |
| status | equal=22 |  |
| statement | equal=22 |  |
| statement_sha256 | equal=22 |  |
| verification.text | equal=22 |  |
| verification.methods | equal=22 |  |
| source.path | equal=22 |  |
| source.section | equal=22 |  |
| source.table | equal=22 |  |
| deprecated.reason | absent=22 |  |
| deprecated.issue | absent=22 |  |
| deprecated.superseded_by | absent=22 |  |
## lighting: generic ReqIF (integer version) -> StrictDoc import

- entries: {'original': 22, 'recovered': 22, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 0/22
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=22 |  |
| parent | equal=22 |  |
| version | equal=22 |  |
| status | equal=22 |  |
| statement | changed=22 | {"id": "LGT-001.1", "original": "要求モードはOFF・MANUAL・AUTO・FAULTのちょうど一つであり，同時に二つを取らない", "recovered": "è¦æ±ã¢ã¼ãã¯OFFã»MANUALã»AUTOã»FAULTã®ã¡ããã©ä¸ã¤ã§ããï¼åæã«äºã¤ãåããªã"} |
| statement_sha256 | equal=22 |  |
| verification.text | changed=22 | {"id": "LGT-001.1", "original": "型またはデータ表現のレビュー，表現できない組合せのcompile-fail（言語が対応する場合）または不正状態の構築失敗テスト", "recovered": "åã¾ãã¯ãã¼ã¿è¡¨ç¾ã®ã¬ãã¥ã¼ï¼è¡¨ç¾ã§ããªãçµåãã®compile-failï¼è¨èªãå¯¾å¿ããå ´åï¼ã¾ãã¯ä¸æ­£ç¶æã®æ§ç¯å¤±æãã¹ã"} |
| verification.methods | equal=22 |  |
| source.path | equal=22 |  |
| source.section | equal=22 |  |
| source.table | equal=22 |  |
| deprecated.reason | absent=22 |  |
| deprecated.issue | absent=22 |  |
| deprecated.superseded_by | absent=22 |  |
## lighting: generic ReqIF (string version) -> StrictDoc import

- entries: {'original': 22, 'recovered': 22, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 0/22
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=22 |  |
| parent | equal=22 |  |
| version | equal=22 |  |
| status | equal=22 |  |
| statement | changed=22 | {"id": "LGT-001.1", "original": "要求モードはOFF・MANUAL・AUTO・FAULTのちょうど一つであり，同時に二つを取らない", "recovered": "è¦æ±ã¢ã¼ãã¯OFFã»MANUALã»AUTOã»FAULTã®ã¡ããã©ä¸ã¤ã§ããï¼åæã«äºã¤ãåããªã"} |
| statement_sha256 | equal=22 |  |
| verification.text | changed=22 | {"id": "LGT-001.1", "original": "型またはデータ表現のレビュー，表現できない組合せのcompile-fail（言語が対応する場合）または不正状態の構築失敗テスト", "recovered": "åã¾ãã¯ãã¼ã¿è¡¨ç¾ã®ã¬ãã¥ã¼ï¼è¡¨ç¾ã§ããªãçµåãã®compile-failï¼è¨èªãå¯¾å¿ããå ´åï¼ã¾ãã¯ä¸æ­£ç¶æã®æ§ç¯å¤±æãã¹ã"} |
| verification.methods | equal=22 |  |
| source.path | equal=22 |  |
| source.section | equal=22 |  |
| source.table | equal=22 |  |
| deprecated.reason | absent=22 |  |
| deprecated.issue | absent=22 |  |
| deprecated.superseded_by | absent=22 |  |
## lighting: registry -> SDoc -> StrictDoc JSON -> registry

- entries: {'original': 22, 'recovered': 22, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 22/22
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=22 |  |
| parent | equal=22 |  |
| version | equal=22 |  |
| status | equal=22 |  |
| statement | equal=22 |  |
| statement_sha256 | equal=22 |  |
| verification.text | equal=22 |  |
| verification.methods | equal=22 |  |
| source.path | equal=22 |  |
| source.section | equal=22 |  |
| source.table | equal=22 |  |
| deprecated.reason | absent=22 |  |
| deprecated.issue | absent=22 |  |
| deprecated.superseded_by | absent=22 |  |
## lighting: StrictDoc ReqIF (string) -> StrictDoc import

- entries: {'original': 22, 'recovered': 22, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 22/22
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=22 |  |
| parent | equal=22 |  |
| version | equal=22 |  |
| status | equal=22 |  |
| statement | equal=22 |  |
| statement_sha256 | equal=22 |  |
| verification.text | equal=22 |  |
| verification.methods | equal=22 |  |
| source.path | equal=22 |  |
| source.section | equal=22 |  |
| source.table | equal=22 |  |
| deprecated.reason | absent=22 |  |
| deprecated.issue | absent=22 |  |
| deprecated.superseded_by | absent=22 |  |
## lighting: StrictDoc ReqIF (xhtml) -> StrictDoc import

- entries: {'original': 22, 'recovered': 22, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 22/22
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=22 |  |
| parent | equal=22 |  |
| version | equal=22 |  |
| status | equal=22 |  |
| statement | equal=22 |  |
| statement_sha256 | equal=22 |  |
| verification.text | equal=22 |  |
| verification.methods | equal=22 |  |
| source.path | equal=22 |  |
| source.section | equal=22 |  |
| source.table | equal=22 |  |
| deprecated.reason | absent=22 |  |
| deprecated.issue | absent=22 |  |
| deprecated.superseded_by | absent=22 |  |
