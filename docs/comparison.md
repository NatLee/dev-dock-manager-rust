[Back to the README](../README.md)

# The Dev Dock family, compared

## The Dev Dock family

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="images/family-dark.webp">
    <img src="images/family-light.webp" alt="The Dev Dock family: dev-dock builds the gui-vnc desktop image; dev-dock-manager (Django) and dev-dock-manager-rust (Rust) include it as the gui/ submodule and start one gui-vnc container per environment through the Docker socket">
  </picture>
</p>

| Repo | What it is |
|---|---|
| [dev-dock](https://github.com/NatLee/dev-dock) | The `gui-vnc` image: Xfce desktop, VNC, noVNC and SSH in one container. Included here as `gui/`. |
| **dev-dock-manager-rust** (this repo) | **The recommended manager.** Dashboard + Rust API. |
| [dev-dock-manager](https://github.com/NatLee/dev-dock-manager) | The older version of the same dashboard, with a Django (Python) API. |

## Why this one

Both managers have the same dashboard, the same routes, the same permission rules and the same account
pages, and start the same containers. Pick one per machine. This one is the recommended choice: one small
binary instead of Django + Daphne + an RQ worker under supervisord. In the measurements below it uses
about a thirtieth of the memory, starts about six times faster, and answers most of the dashboard's calls
4 to 6 times faster. The two list calls mostly wait for Docker, so there the gap is smaller (1.2 to 1.6 times).

| Measured (median) | dev-dock-manager-rust | dev-dock-manager (Django) |
|---|---|---|
| Backend image size | **144 MB** | 687 MB |
| Backend memory when idle | **5.5 MiB** | 175 MiB |
| Start-up (`docker start` → API answers) | **3.0 s** | 18.6 s |
| Log in (`POST /api/auth/token`) | **44 ms** | 223 ms |
| Who am I (`GET /dashboard/api/me`) | **6.4 ms** | 40 ms |
| Container list (`GET /dashboard/api/containers`) | **485 ms** | 593 ms |
| Image list (`GET /dashboard/api/images`) | **143 ms** | 224 ms |
| Terminal metadata (`GET /dashboard/api/console/shell/<id>`) | **17 ms** | 78 ms |

How it was measured (2026-11-04):
- **Setup.** Both stacks were run one after the other on the same machine, within an hour: 32 cores,
  32 GB RAM, Docker Desktop 29.8.1 on x86_64, Traefik v3.7, Redis, and one running desktop (a stand-in
  container under the desktop image's name). The repo's own compose file was used, with only names and
  ports changed. Django ran on Daphne with its faster list calls, Rust with the same list changes. The
  machine was busy with other work (about 40 other containers and 135 images), so every number is higher
  than on an idle machine; compare the two columns with each other.
- **Image size** is what `docker image inspect` reports for the backend image. Both frontend images are the
  same Next.js build, 295 MB each.
- **Memory** is the backend container in `docker stats`, after a minute with no requests (3 readings).
- **Start-up** is 5 runs of `docker stop` then `docker start` on the backend container, timed until
  `/api/auth/token` answered through Traefik.
- **Response times** come from 30 sequential requests per endpoint through Traefik, after 3 warm-up
  requests, all with status 200.
- **What it doesn't cover:** this is not a load test. Both list calls make one list request to Docker, then
  inspect only the desktops the user may see, so they depend on how much else runs on the Docker host. Log-in
  time is mostly password hashing (Argon2 here, Django's PBKDF2 there).

Other differences:

| | dev-dock-manager-rust | dev-dock-manager |
|---|---|---|
| Background jobs | a worker task inside the API process, Redis list as the queue | a separate `rqworker` process (RQ) |
| Users | `users` table in SQLite, Argon2 password hashes | Django's users in SQLite |
| Login tokens | access 1 hour, refresh 1 day | access 60 hours, refresh 1 day |
| Extras | `/health` | Django admin and Swagger pages |
