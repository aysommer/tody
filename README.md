# Tody

Tody is a shared checklist. A new database starts with ten tasks. If you delete them all, the list stays empty after a restart.

Type a title and press Enter or click **Add task**. You can set a due date and choose **Not urgent**, **Low**, **Medium** or **High**. Dates refer to calendar days. Overdue dates appear in red until the task is complete.

- Check a task to mark it complete. Uncheck it to reopen it.
- Click the pencil to edit a task. Save the changes or press Escape to cancel.
- Drag the six-dot handle to move a task. With the handle focused, use the up and down arrow keys to move it one row at a time.
- Click the trash icon and confirm to permanently delete a task.

Everyone with access to the app can change the list. SQLite stores task details, completion and manual order. Reload to see changes from another tab.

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

[Swagger UI](http://localhost:3000/docs) and the [OpenAPI schema](http://localhost:3000/openapi.json) describe the endpoints. Swagger UI loads its JavaScript and stylesheet from jsDelivr. The schema itself is served locally.

`GET /api/tasks` returns HTTP 200 and a JSON array of tasks, in manual order. New tasks appear at the end.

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
{"id":11,"title":"Book a meeting","completed":false,"due_date":null,"priority":"not_urgent"}
```

`PATCH /api/tasks/{id}` updates only the fields you send. Set `due_date` to a valid `YYYY-MM-DD` date or `null` to clear it. Supported priorities are `not_urgent`, `low`, `medium` and `high`. The same fields are accepted at creation.

```sh
curl -X PATCH http://localhost:3000/api/tasks/11 \
  -H 'Content-Type: application/json' \
  -d '{"completed":true,"due_date":"2028-02-29","priority":"high"}'
```

`DELETE /api/tasks/{id}` returns HTTP 204 on success. Updating or deleting an unknown task returns HTTP 404.

`PUT /api/tasks/order` accepts a JSON object such as `{"ids":[3,1,2]}` for a list containing those three tasks. Include every current ID exactly once. A successful reorder returns HTTP 204. A missing, duplicate or unknown ID returns HTTP 409 and leaves the previous order intact.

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
| `TODY_DB` | `data/tasks.sqlite3` | SQLite file. The server migrates existing databases on first use. |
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

Rust tests cover validation, HTTP responses and persistence after reopening SQLite. Playwright starts the debug binary on port 3199 and stores its database in the test output directory. It checks drag and keyboard reordering, editing, deadlines, priority, deletion, saved progress and retries.

The server embeds [the OpenAPI schema](api/openapi.json) at compile time. Update it alongside changes to the [handlers](api/src/lib.rs) and [TypeScript client](frontend/api.ts).
