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

Docker compiles the SolidJS frontend with TypeScript and Vite. FastAPI serves the built files and API from one container. SQLite stores tasks in `/app/data/tasks.sqlite3` on the named volume `tasks`. Running `docker compose down` keeps the volume. Adding `-v` deletes the volume and its tasks.

## API

[Swagger UI](http://localhost:3000/docs) and the [OpenAPI schema](http://localhost:3000/openapi.json) describe both endpoints.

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

Use Python 3.12 and Node.js 24. Run these commands in a POSIX shell from the project root. Stop the Docker app first if it occupies port 3000.

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install -r api/requirements.txt -r requirements-test.txt
npm ci --prefix frontend
npm run build --prefix frontend
python -m uvicorn api.main:app --reload --port 3000
```

[FastAPI](api/main.py) mounts `frontend/dist` at startup. Build it before starting Uvicorn and rebuild after editing [the UI](frontend/main.tsx) or [the API client](frontend/api.ts). The build runs the TypeScript compiler in strict mode before Vite bundles the app.

Local runs use `data/tasks.sqlite3`. Set `TODY_DB` to choose another file. The server inserts the starter tasks only when the table is empty.

## Checks and tests

After the local build, run these commands with the virtual environment active. The tests start their own server on a free port and use a temporary database for each test.

```sh
npm run typecheck --prefix frontend
npm run lint --prefix frontend
python -m pylint api tests/*.py
python -m playwright install chromium
python -m unittest discover -s tests -v
```

If Chromium is already installed, set `CHROMIUM_PATH` to its absolute path and skip the browser download. To run just the API tests, use `python -m unittest tests.test_api -v`.
