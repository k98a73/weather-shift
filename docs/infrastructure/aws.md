# AWS 構成

AWS の新しい無料プラン（クレジット最大 $200・6か月）で、ほぼ月0円で動かす構成です。
稼働時間ごとの見積もりは[月額費用](cost.md)、起動と停止の手順は[運用](operations.md)を参照してください。
すべて Terraform で作り直せるようにします。

```text
Client ──HTTPS──▶ API Gateway (HTTP API)
                     │ VPC リンク（時間料金なし）
                     ▼
               Cloud Map (SRV) ──▶ ECS Fargate タスク (ARM64, 0.25vCPU/0.5GB)
                                    │ パブリックサブネット + パブリック IPv4（NAT なし）
                                    ▼
                              RDS PostgreSQL db.t4g.micro（隔離サブネット、外部経路なし）
```

| 役割 | サービス |
|---|---|
| 入口 | API Gateway HTTP API ＋ VPC リンク |
| アプリ | ECS on Fargate（ARM64）、ECR |
| DB | RDS for PostgreSQL db.t4g.micro、Single-AZ、gp3 20GB |
| 秘密情報 | SSM Parameter Store（SecureString、Standard） |
| ログ | CloudWatch Logs（保持7日） |
| 夜間停止 | EventBridge Scheduler |
| 予算 | AWS Budgets |
| CI/CD | GitHub Actions ＋ OIDC |

API Gateway には毎秒10件、バースト20件のスロットリングを設定します。SSM Parameter Store には DB の接続情報、JWT の鍵、[署名鍵の暗号化](../design/security.md)の鍵を置きます。

## ALB と NAT Gateway を使わない理由

| 使わないもの | 東京の目安 | 代わり |
|---|---|---|
| ALB | 月 約$18 ＋ LCU ＋ パブリック IPv4 ×2 | API Gateway HTTP API（100万リクエスト $1.29）＋ VPC リンク |
| NAT Gateway | 月 約$45 | タスクをパブリックサブネットに置き、パブリック IP で外向き通信 |
| Secrets Manager | 1シークレット 月 $0.40 | SSM SecureString（Standard は無料） |

## セキュリティ

- タスクへの受信は VPC リンクのセキュリティグループからだけ許可します。パブリック IP があっても外から直接は入れません。
- タスクの外向きは 443 番（気象 API・ECR・CloudWatch 用）と、RDS のセキュリティグループ宛ての 5432 番だけ開けます。
- RDS はインターネットへの経路がないサブネットに置き、タスクからの 5432 番だけ許可します。
