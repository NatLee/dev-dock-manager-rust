[Back to the README](../README.md)

# How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="images/architecture-dark.webp">
    <img src="images/architecture-light.webp" alt="Browser to Traefik on port 8000. Traefik sends /api, /dashboard/api and /ws to the Rust backend (priority 10), /novnc/name/ to that desktop container's noVNC on 6901 with the prefix stripped, and everything else to the Next.js frontend on 3000. The backend uses Redis, SQLite and the Docker socket; SSH goes straight to each container's host port">
  </picture>
</p>

Everything you open goes through **Traefik** on port 8000, which picks the target by path:

| Path | Goes to |
|---|---|
| `/api/*`, `/dashboard/api/*`, `/ws/*` | the Rust API (`d-gui-manager-backend`, port 8000) |
| `/novnc/<name>/` | the noVNC page of the desktop called `<name>` (port 6901), with the prefix stripped |
| everything else | the Next.js dashboard (`d-gui-manager-frontend`, port 3000) |

Traefik learns these routes from Docker labels. The services get theirs from `docker-compose.yml`, and each
desktop gets its own when the API creates it. All of them share the external network `d-gui-network`. SSH is
the one thing that skips Traefik: each desktop publishes port 22 on a host port you choose.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="images/lifecycle-dark.webp">
    <img src="images/lifecycle-light.webp" alt="Sequence: 1 log in with POST /api/auth/token; 2 create with POST /dashboard/api/container/new, the API queues a job and returns a task_id; 3 the worker creates and starts the gui-vnc container; 4 CREATED arrives on /ws/notifications/; 5 the console WebSocket /ws/console/ runs docker exec bash or attach; 6 NoVNC through Traefik; 7 start, stop, restart, remove through /dashboard/api/containers/control">
  </picture>
</p>

What each click does:

1. **Log in.** The dashboard posts your username and password to `/api/auth/token` and keeps the access and
   refresh tokens (JWT) in the browser's localStorage. Every API call sends the access token.
2. **Create.** The API checks the name (two characters or more, starting with a letter) and that the SSH port
   is free, puts a job on the Redis queue and answers with a `task_id` right away. Only admins may tick "privileged".
3. **The worker starts the container** from `gui-vnc`: your passwords as environment variables, port 22 on
   the SSH port you picked, `/etc/localtime` mounted read-only, the Traefik labels for `/novnc/<name>/`, and
   optionally privileged mode or all NVIDIA GPUs, plus the `dev-dock.owner` label with your user id.
4. **The list refreshes** when `CREATED` arrives on the `/ws/notifications/` WebSocket. Notifications only go
   to the desktop's owner and to admins.
5. **Console** (your own desktops only; admins: any) opens a WebSocket to `/ws/console/?container=<id>`, sends the token in the first message and
   gets a `bash` started with `docker exec` (a root shell). **Attach** connects to the container's main
   process instead. Keys and window size go up as `pty_input` and `pty_resize`.
6. **NoVNC** opens `/novnc/<name>/` through Traefik and asks for the VNC password you set when creating it.
7. **Start, stop, restart, remove** go through the same queue. You see `WAITING`, then `STARTED`, `STOPPED` and so on.

## API (backend)

- **Prefix**: `/api`, and the same routes again under `/dashboard/api`
  (e.g. `/api/auth/token`, `/dashboard/api/containers`, `/dashboard/api/ports`).
- **Health**: `GET /health` → `ok`, on the API itself (port 8000 inside the Docker network). Traefik doesn't
  route `/health`, so `localhost:8000/health` from the host reaches the frontend and returns 404.
- **Accounts**: `GET /me`, `POST /me/password` (`{current_password, new_password}`); admins only:
  `GET`/`POST /users`, `PATCH /users/:id` (`{is_admin?, is_active?, email?}`),
  `POST /users/:id/password` (`{new_password}`). New passwords need at least 8 characters.
- **Web terminal**: the frontend calls `GET /dashboard/api/console/:action/:id` for metadata, then opens the
  WebSocket `/ws/console/?container=<container_id>`. The first message must carry the JWT:
  `{"token": "<access token>", "action": "shell" | "attach", "payload": {"Id": "<container_id>"}}`.
  After that, `pty_input` and `pty_resize` messages carry keys and window size.
- **Notifications**: `/ws/notifications/` takes `{"token": "<access token>"}` as the first message, then pushes `{"message": {"action": "CREATED" | "STARTED" | …, "details": "…"}}`.

**Backend layout**: `backend/src/api/` (auth, containers, images, ports), `backend/src/ws/` (console and
notifications), `backend/src/docker/` (bollard), `backend/src/queue/` (Redis queue and worker),
`backend/src/db/` (users, SQLite + Argon2). See [backend/README.md](../backend/README.md) for running it locally.
