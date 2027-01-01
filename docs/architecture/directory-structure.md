# ディレクトリ構成

```text
weather-shift/
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── config.rs
│   ├── domain/
│   │   ├── event/
│   │   ├── reservation/
│   │   ├── weather/
│   │   └── user/
│   ├── application/
│   │   ├── create_reservation.rs
│   │   ├── cancel_reservation.rs
│   │   └── reschedule_event.rs
│   ├── infrastructure/
│   │   ├── database/
│   │   ├── weather_client/
│   │   └── notification/
│   ├── presentation/
│   │   ├── handlers/
│   │   ├── middleware/
│   │   └── routes/
│   └── jobs/
├── migrations/
├── tests/
├── benchmarks/
├── docs/
├── infra/            # Terraform（AWS）
├── .github/
│   └── workflows/
├── Dockerfile
├── compose.yaml
├── Cargo.toml
└── README.md
```
