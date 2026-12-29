# Tody

Tody is a shared checklist. A new database starts with ten tasks. If you delete them all, the list stays empty after a restart.

Type a title and press Enter or click **Add task**. You can set a due date and choose **Not urgent**, **Low**, **Medium** or **High**. Dates refer to calendar days. Overdue dates appear in red until the task is complete.

- Check a task to mark it complete. Uncheck it to reopen it.
- Click the pencil to edit a task. Save the changes or press Escape to cancel.
- Drag the six-dot handle to move a task. With the handle focused, use the up and down arrow keys to move it one row at a time.
- Click the trash icon and confirm to permanently delete a task.

Editors can change the shared list. Viewers can only read it. SQLite stores task details, completion and manual order. Reload to see changes from another tab.

## Run with Docker

Use Docker Compose v2, a POSIX shell and OpenSSL. Run `./setup.sh` once from the project root. It prints a random editor key. Save the key in a password manager before closing the terminal. The server stores only its SHA-256 digest in `access.conf`.

```sh
git clone https://github.com/aysommer/tody.git
cd tody
./setup.sh
docker compose up --build -d
```

Open [localhost:3000](http://localhost:3000) and paste your key. The UI keeps it in session storage until you sign out or close the tab. If the page doesn't load, check `docker compose logs app`.

Docker builds the SolidJS frontend with TypeScript and Vite and compiles the Rust server in a separate stage. The final image runs Axum as a non-root user and serves both the UI and the API on port 3000. SQLite stores tasks in `/app/data/tasks.sqlite3` on the named volume `tasks`. Running `docker compose down` keeps the volume. Adding `-v` deletes the volume and its tasks.

## Access and deployment

Issue a separate key for each person. Account names may contain letters, digits, underscores and hyphens. Names must be unique.

```sh
./setup.sh alice editor
./setup.sh bob viewer
docker compose up -d --force-recreate
```

To revoke access, remove that account's line from `access.conf` and recreate the container. To rotate a key, issue a replacement after removing the old line. The server reads this file at startup and refuses to start without a valid account. Keep at least one editor. Signing out clears the local key only.

Compose binds to localhost. Use an HTTPS reverse proxy for remote access and keep the internal port private. Never pass keys in URLs. Writes log the account, HTTP method and response status. No task text or key is included in these log entries.

The container has a read-only root filesystem, a writable SQLite volume, a 16 MiB temporary filesystem, no Linux capabilities and no privilege escalation. Defaults allow one CPU, 256 MiB of RAM and 64 processes. Enforcement requires a Docker host with cgroup support. A driver of `none` in `docker info` means these resource limits cannot be enforced. CI checks the effective limits on a cgroup v2 runner. Adjust the limits after measuring your workload.

The Dockerfile pins base images by digest and specifies exact versions for directly installed Alpine packages. Review dependency updates weekly. If Alpine retires a package revision, update its pin and rebuild. The container security workflow scans the runtime image with Trivy for high and critical findings that have fixes.

## API

Send `Authorization: Bearer <key>` on every task request. Missing or invalid keys return 401. Writes with a viewer key return 403. The server allows 120 task requests per account and 600 authenticated requests overall per minute. Invalid keys share a separate budget of 30 requests per minute. A 429 response includes `Retry-After`. These limits are per server process and reset on restart.

To enable [Swagger UI](http://localhost:3000/docs) and the [schema](http://localhost:3000/openapi.json), run `TODY_DOCS=true docker compose up -d`. Both routes are off by default. When enabled the schema is public, Swagger loads its assets locally and the **Authorize** dialog accepts a key. Task endpoints still require access.

| Method and path | Behavior |
| --- | --- |
| `GET /api/tasks?limit=100&offset=0` | Read tasks in manual order. The default and maximum page size are 500. |
| `POST /api/tasks` | Append a task. Return 201 with the task and its initial version of 1. |
| `PATCH /api/tasks/{id}?version=1` | Send only the changed fields. A successful response contains the incremented version. |
| `DELETE /api/tasks/{id}?version=2` | Delete the specified revision. Return 204 on success. |
| `PUT /api/tasks/order` | Send both the original and desired orders. Return 204 on success. |

Use the version from the latest read. Missing versions return 428, unknown tasks return 404 and stale writes return 409. Reload and review the current values before retrying. To reorder three tasks, for example, send `{"previous":[1,2,3],"ids":[3,1,2]}`. The server compares the original sequence and updates only moved rows in a single transaction.

Titles must contain 1 to 200 characters after trimming. A task may also include `completed`, a nullable `due_date` in YYYY-MM-DD format and a `priority` of `not_urgent`, `low`, `medium` or `high`. Invalid fields and attempts to exceed 500 tasks return 422. Requests are limited to 64 KiB.

Existing databases keep their records. For a legacy list over 500 tasks, use API pagination to review the extra records. The UI displays the first 500. Reduce the list to the quota before reordering.

## Local development

Install Node.js 22.12 or later, rustup and a C compiler for the bundled SQLite library. The toolchain file in `api/` selects Rust 1.94 with Clippy and rustfmt. Run these commands from the repository root in a POSIX shell.

```sh
[ -f access.conf ] || ./setup.sh
npm ci --ignore-scripts --prefix frontend
npm run build --prefix frontend
(cd api && cargo build --locked)
./api/target/debug/tody
```

The server looks for the compiled UI at startup. After changing a component, rerun `npm run build --prefix frontend` and refresh the page. After changing Rust code, rebuild and restart the server.

| Environment variable | Local default | Purpose |
| --- | --- | --- |
| `TODY_ACCESS` | `access.conf` | Account digest file. |
| `TODY_DOCS` | `false` | Set to `true` to enable API documentation. |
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
