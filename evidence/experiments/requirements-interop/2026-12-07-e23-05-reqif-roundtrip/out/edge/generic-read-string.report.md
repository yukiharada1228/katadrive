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
