# Dora

Dora is a Portainer-like Docker manager in Rust, built on the Vigil monitor
(`../doker-monitor`). One binary serves a mobile-first dashboard and a Docker
management API — no agents, no database, no JavaScript build step.

## What it does

- **Dashboard** — live CPU, memory, GPU (via `nvidia-smi` inside a GPU container),
  network, disks, temperatures, top processes, history charts, over SSE.
- **Containers** — list with live stats, start/stop/restart/remove, create,
  inspect, logs, exec.
- **Images** — list, pull, remove, prune.
- **Volumes** — list, create, remove.
- **Networks** — list, create, remove.
- **Stacks** — deploy a `docker-compose`-style YAML (services with image,
  environment, ports, volumes, network); stacks are detected from the
  `com.docker.compose.project` label.
- **Files** — read-only host filesystem browser (sensitive paths blocked).
- **Auth** — multi-user with roles (`DORA_USERS=user:token:role,...`):
  `viewer` (read-only), `operator` (start/stop/create/remove, no prune/deploy),
  `admin` (everything, including prune and stack deploy). Cookie or
  `Authorization: Bearer`. `DORA_TOKEN` alone creates a single `admin` user.
  Empty disables auth (warning printed at startup).

## Run

```bash
docker compose up -d --build
```

Open `http://localhost:8888` — works well on phone: tab navigation, large
buttons, simple forms.

With users and roles:

```bash
DORA_USERS="admin:secret-admin:admin,ops:secret-ops:operator,guest:secret-guest:viewer" docker compose up -d --build
```

## Production (versioned image from GHCR)

Release images are built by GitHub Actions on version tags (`v*`) and published
to `ghcr.io/dumitruiuga/dora`. Use a pinned version tag — never `latest` in
production — so deploys are reproducible:

```yaml
services:
  dora:
    image: ghcr.io/dumitruiuga/dora:v0.1.0
    container_name: dora
    network_mode: host
    environment:
      - PORT=8888
      - DORA_USERS=admin:secret-admin:admin,ops:secret-ops:operator
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock
      - /proc:/proc:ro
      - /sys:/sys:ro
      - /home:/home:ro
    restart: unless-stopped
    pid: host
```

Run it:

```bash
docker compose up -d
```

To upgrade, change the tag to the next release (e.g. `v0.2.0`) and run
`docker compose up -d` again — Compose pulls the new image and recreates the
container. The `docker-compose.yml` in this repo builds locally instead; use
the YAML above (or a copy of it) for production deployments.

| Variable | Default | Description |
| --- | --- | --- |
| `PORT` | `8888` | Port the server listens on. |
| `HOST_INTERVAL_SECS` | `1` | Host metrics refresh interval. |
| `DOCKER_INTERVAL_SECS` | `15` | Docker stats refresh interval. |
| `GPU_INTERVAL_SECS` | `5` | GPU refresh interval. |
| `DORA_USERS` | *(empty)* | `user:token:role,...` — roles: `viewer`, `operator`, `admin`. |
| `DORA_TOKEN` | *(empty)* | Single admin token (fallback when `DORA_USERS` is empty). |

## Build from source

```bash
cargo build --release
PORT=8888 ./target/release/dora
```

Requires Rust 1.88+ and a Linux host with `/var/run/docker.sock` accessible.

## API

| Endpoint | Description |
| --- | --- |
| `GET /` | Dashboard |
| `GET /healthz` | Health check |
| `POST /api/login` | Set auth cookie (`{"token": "..."}`) |
| `POST /api/logout` | Clear auth cookie |
| `GET /api/snapshot` | Latest snapshot (JSON) |
| `GET /api/stream` | Live snapshot stream (SSE) |
| `GET /api/files?path=/` | Directory listing |
| `POST /api/containers` | Create container |
| `POST /api/containers/{id}/{action}` | `start`, `stop`, `restart`, `kill`, `pause`, `unpause`, `remove` |
| `GET /api/containers/{id}` | Inspect |
| `GET /api/containers/{id}/logs?tail=100` | Logs |
| `POST /api/containers/{id}/exec` | Exec `{"cmd": [...]}` |
| `GET /api/images` | List images |
| `POST /api/images/pull?image=...` | Pull image |
| `POST /api/images/{id}/{action}` | `remove`, `prune` |
| `POST /api/images/create` | Create image |
| `GET /api/volumes` / `POST /api/volumes` | List / create |
| `POST /api/volumes/{name}` | Remove |
| `GET /api/networks` / `POST /api/networks` | List / create |
| `POST /api/networks/{id}` | Remove |
| `GET /api/stacks` | List stacks |
| `POST /api/stacks/deploy` | Deploy YAML `{"name": "...", "yaml": "..."}` |

## Configuration

| Variable | Default | Description |
| --- | --- | --- |
| `PORT` | `8888` | Port the server listens on. |
| `HOST_INTERVAL_SECS` | `1` | Host metrics refresh interval. |
| `DOCKER_INTERVAL_SECS` | `15` | Docker stats refresh interval. |
| `GPU_INTERVAL_SECS` | `5` | GPU refresh interval. |
| `DORA_USERS` | *(empty)* | `user:token:role,...` — roles: `viewer`, `operator`, `admin`. |
| `DORA_TOKEN` | *(empty)* | Single admin token (fallback when `DORA_USERS` is empty). |

## License

Source-available, free for personal use.
