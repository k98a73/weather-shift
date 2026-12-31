# ハッカソン調査と題材選定

国内はJPHACKSの受賞作品とHack Uの開催テーマ、海外はNASA Space Appsの世界大会受賞作品を参照した。各行のリンクは主催者の発表資料。APIへの応用は今回の独自案。

## 国内

| 出典 | 作品・テーマ | 着想 | APIへの応用 |
| --- | --- | --- | --- |
| [JPHACKS 2025][j25] | AshiArt | 絵を再現する走行経路 | 経路生成 |
| [JPHACKS 2025][j25] | Mogufinder | グループの飲食店選び | 意思決定支援 |
| [JPHACKS 2025][j25] | 見守りカード mimoca | BLEとGPSによる位置取得 | エリア進入・退出検知 |
| [JPHACKS 2024][j24] | Eventpix | 画像からの予定取り込み | イベント管理 |
| [JPHACKS 2024][j24] | kinoken | 姿勢を考慮した作業タイマー | 時系列分析 |
| [JPHACKS 2023][j23] | ATS System | 利用規約の理解支援 | 規約の変更検知 |
| [JPHACKS 2023][j23] | 革靴メンテなんです!! | 手入れ時期の提案 | 保守日程の管理 |
| [Hack U KOSEN 2025][hack] | 高専博覧会を開催しよう！ | 展示イベント | 施設予約 |

## 海外

| 出典 | チーム | 着想 | APIへの応用 |
| --- | --- | --- | --- |
| [NASA 2025][n25] | Twisters | 天候リスクと活動時間の提案 | 開催判断 |
| [NASA 2025][n25] | Astro Sweepers | 宇宙ごみのリスク管理 | リスク評価と通知 |
| [NASA 2025][n25] | Gaia+LEO | データセンター網の最適化 | リソース割り当て |
| [NASA 2025][n25] | PureFlow | 宇宙居住空間の設計 | 空間配置の最適化 |
| [NASA 2024][n24] | 42 QuakeHeroes | 地震イベントの検出 | 異常検知 |
| [NASA 2024][n24] | GaamaRamma | 農業用水の管理 | 資源管理 |
| [NASA 2024][n24] | NVS-knot | 土壌水分等に基づく農業支援 | 条件判定と推薦 |
| [NASA 2024][n24] | WMPGang | 地球近傍天体の可視化 | 位置情報検索 |

## 候補の比較

各項目5点満点。個人開発を想定した主観評価で、無料運用の点数はAWS構成の見積もり前のもの。

| 企画 | Rust適性 | 実務性 | 独自性 | 無料運用 | 完成しやすさ | 合計 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| WeatherShift・天候連動型予約 | 5 | 5 | 5 | 5 | 4 | 24 |
| Allocraft・リソース割り当て | 5 | 5 | 5 | 5 | 3 | 23 |
| PulseGuard・リアルタイム異常検知 | 5 | 5 | 4 | 5 | 3 | 22 |
| TermsWatch・規約変更検知 | 4 | 5 | 4 | 5 | 4 | 22 |
| Consensus・グループ意思決定 | 4 | 4 | 4 | 5 | 5 | 22 |
| GeoFence・エリア進入退出検知 | 5 | 5 | 4 | 4 | 3 | 21 |
| RouteCanvas・走行経路生成 | 5 | 4 | 5 | 4 | 2 | 20 |

WeatherShiftを第一候補とした理由は、悪天候で振替希望が集中したときも、定員を守りながら参加者に代替日程を案内できる点にある。Eventpixの予定管理とTwistersの天候判断をヒントに、博覧会などの屋外イベントで、空き枠の検索から仮確保、参加者の承認までを一つのAPIで扱う。

[j25]: https://jphacks.com/2025/result/innovator/
[j24]: https://jphacks.com/2024/result/innovator/
[j23]: https://jphacks.com/2023/result/innovator/
[hack]: https://hacku.yahoo.co.jp/kosen2025/
[n25]: https://www.nasa.gov/learning-resources/stem-engagement-at-nasa/nasa-announces-2025-international-space-apps-challenge-global-winners/
[n24]: https://www.nasa.gov/learning-resources/stem-engagement-at-nasa/nasa-international-space-apps-challenge-announces-2024-global-winners/
