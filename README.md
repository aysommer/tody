# Tody

Tody starts with ten tasks. Type a title and press Enter or click **Add task**. The new task appears at the end of the list. If saving fails, the form keeps your draft.

Everyone who can reach the app can read and add tasks. Reload the page to see changes from another tab. Checkmarks and the progress counter belong to the current tab and reset on reload.

## Run with Docker

Start Docker with Compose v2 and run the following commands. If you already have a checkout, run the last command from the project root.

```sh
git clone https://github.com/aysommer/tody.git
cd tody
docker compose up --build -d
```

Open [localhost:3000](http://localhost:3000). If the page doesn't load, check `docker compose logs app`.

Docker builds the SolidJS frontend with TypeScript and Vite and compiles the Rust server in a separate stage. The final image runs Axum as a non-root user and serves both the UI and the API on port 3000. SQLite stores tasks in `/app/data/tasks.sqlite3` on the named volume `tasks`. Running `docker compose down` keeps the volume. Adding `-v` deletes the volume and its tasks.

## API

[Swagger UI](http://localhost:3000/docs) and the [OpenAPI schema](http://localhost:3000/openapi.json) describe both endpoints. Swagger UI loads its JavaScript and stylesheet from jsDelivr. The schema itself is served locally.

`GET /api/tasks` returns HTTP 200 and a JSON array of tasks, oldest first. Each task has a permanent integer `id` and a string `title`.

```sh
curl -fsS http://localhost:3000/api/tasks
```

`POST /api/tasks` trims the title and accepts 1 to 200 characters. Missing, blank, non-string or oversized titles return HTTP 422. Repeating a valid request creates a separate task.

```sh
curl -i http://localhost:3000/api/tasks \
  -H 'Content-Type: application/json' \
  -d '{"title":"Book a meeting"}'
```

The first addition to a fresh database returns HTTP 201 and the following JSON.

```json
{"title":"Book a meeting","id":11}
```

## Local development

Install Node.js 22.12 or later, rustup and a C compiler for the bundled SQLite library. The toolchain file in `api/` selects Rust 1.94 with Clippy and rustfmt. Run these commands from the repository root in a POSIX shell.

```sh
npm ci --prefix frontend
npm run build --prefix frontend
(cd api && cargo build --locked)
./api/target/debug/tody
```

The server looks for the compiled UI at startup. After changing a component, rerun `npm run build --prefix frontend` and refresh the page. After changing Rust code, rebuild and restart the server.

| Environment variable | Local default | Purpose |
| --- | --- | --- |
| `TODY_ADDR` | `127.0.0.1:3000` | Listen address. Use another port if Docker already occupies port 3000. |
| `TODY_DB` | `data/tasks.sqlite3` | SQLite file. The server creates missing directories and seeds an empty table once. |
| `TODY_UI` | `frontend/dist` | Directory containing the compiled UI and its index.html. |

Relative paths start at the server's working directory. To reuse an existing Compose database, run Compose from the same project directory and keep the original volume. Back up the database before changing deployments.

## Checks and tests

After the local build, run the following commands from the repository root.

```sh
(cd api && cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked)
npm run lint --prefix frontend
npm run typecheck --prefix frontend
(cd frontend && npx playwright install chromium && npm test)
```

If Chromium is already installed, you can run `CHROMIUM_PATH=/usr/bin/chromium npm test --prefix frontend` with the path to your executable.

Rust tests cover validation, HTTP responses and persistence after reopening SQLite. Playwright starts the debug binary on port 3199 and stores its database in the test output directory. It checks task order, progress, reloads and retries after failed requests.

The server embeds [the OpenAPI schema](api/openapi.json) at compile time. Update it alongside changes to the [handlers](api/src/lib.rs) and [TypeScript client](frontend/api.ts).
