# 運用

## デモ時だけ起動する

普段は ECS のタスク数を0にし、RDS を止めておきます。

```bash
./scripts/demo-up.sh     # RDS 起動 → ECS を1タスクに → /health の URL を表示
./scripts/demo-down.sh   # ECS を0に、RDS を停止
```

- 毎晩 01:00（JST）に EventBridge Scheduler が ECS を0にし、RDS を停止します。
- RDS は停止しても7日で自動起動しますが、毎晩の停止で止め直します。

## 予算アラート

AWS Budgets で月 $30 を予算額に設定し、実費の 50%・80% と予測の 100% でメール通知します。
通知だけではリソースは停止しません。クレジットを除いた実費で見るため、無料プラン中は通知が来ません。クレジット残高は請求コンソールで確認します。

## デプロイ

GitHub Actions から OIDC で AWS に入り、ECR へのイメージ push と ECS のタスク定義更新を行います。イメージのタグは Git のコミット SHA です。

## 注意点

- Terraform の state に DB パスワードが入るため、暗号化した S3 バックエンドに置きます。
- RDS は Single-AZ・バックアップ1日なので、本番向けではなくデモ用です。
