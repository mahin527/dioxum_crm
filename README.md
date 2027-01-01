# Dioxum CRM

## 0. Setup

Copy the example env file and fill it in:

```bash
cp .env.example .env
```

Then edit `.env` and set at least these two values:

- `JWT_SECRET` — any random string of 32 or more characters
- `ADMIN_PASSWORD` — the password for the first admin account

Everything else has a working default for local development. `.env` is gitignored, so your local values never leave your machine.

## 1. Start Postgres in Docker

```bash
docker run --name dioxum-postgres \
  -e POSTGRES_USER=crm \
  -e POSTGRES_PASSWORD=crm-password \
  -e POSTGRES_DB=crm \
  -p 5432:5432 \
  -d postgres:18-alpine
```

Check it is running:

```bash
docker ps
```

## 2. Run migrations

Option A — with `sqlx-cli` (from project root):

```bash
cargo install sqlx-cli --no-default-features --features postgres
sqlx migrate run --source server/migrations \
  --database-url "postgres://crm:crm-password@localhost:5432/crm"
```

Option B — with `psql` inside the container:

```bash
docker exec -i dioxum-postgres psql -U crm -d crm < server/migrations/0001_init.sql
docker exec -i dioxum-postgres psql -U crm -d crm < server/migrations/0002_demo_data.sql
```

## 3. See the data

Open psql inside the container:

```bash
docker exec -it dioxum-postgres psql -U crm -d crm
```

Then run:

```sql
\dt
SELECT * FROM users;
SELECT * FROM leads;
SELECT * FROM customers;
SELECT * FROM deals;
SELECT * FROM activities;
SELECT * FROM reports;
```

Type `\q` to exit.
