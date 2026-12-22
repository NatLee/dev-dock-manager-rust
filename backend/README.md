# Backend (Rust)

Backend for Dev Dock Manager. Quick start: see the [project README](../README.md). API reference: [how it works](../docs/how-it-works.md#api-backend). Creating users and `dev-tool.sh`: [installation and settings](../docs/installation.md).

**Local run** (from this directory):

```bash
cargo run
```

**Create user** (local binary):

```bash
cargo run -- create-user myuser mypassword
# or with options:
cargo run -- create-user admin admin123 --email admin@example.com --staff
```

Requires Rust 1.75+. `JWT_SECRET` must be set (env or `.env`); optional: `BIND_ADDR`, `DATABASE_URL`, `REDIS_URL`, `DOCKER_NETWORK`, `DOCKER_IMAGE_NAME`.
