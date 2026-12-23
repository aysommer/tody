# Tody

Tody shows ten tasks on a single page. Check a box to update the count and progress bar. Reloading the page clears all checkmarks. Each tab keeps its own progress, and the browser never sends it to the server.

## Run with Docker

With Docker running and Compose v2 installed, run these commands from a terminal.

```sh
git clone https://github.com/aysommer/tody.git
cd tody
docker compose up --build -d
```

Open [localhost:3000](http://localhost:3000). If the page doesn't load, run `docker compose logs app` to check whether Uvicorn started.

The Docker build uses Node.js to compile the SolidJS app. FastAPI serves the resulting files and the API from one container. You can run the app without installing Python or Node.js on your machine.

To stop the app and remove the container, run `docker compose down` from the project directory.

## Read the task list

`GET /api/tasks` takes no parameters. It returns HTTP 200 and a JSON array of ten objects in display order. To inspect the response, run

```sh
curl -fsS http://localhost:3000/api/tasks
```

The first object looks like this.

```json
{
  "id": 1,
  "title": "Check work email"
}
```

The integer `id` is the task's position in the list, starting at 1. Reordering the list changes the IDs. The page displays the `title` string next to the checkbox.

You can also try the request in [Swagger UI](http://localhost:3000/docs) or download the [OpenAPI schema](http://localhost:3000/openapi.json).

## Change the tasks

Edit `TITLES` in [main.py](main.py). Keep ten entries if you want to preserve the API contract. The UI reads the list length from the response.

The container uses a copy of the source files. After changing the list or editing [the SolidJS component](frontend/main.jsx), run `docker compose up --build -d` again and reload the page.

## Run the tests

Leave the app running on port 3000. Run the tests from the project root on the host. The commands below use Python 3.12 and a POSIX shell.

The [API tests](tests/test_api.py) use the Python standard library. They check the response format, task count, IDs and titles. They also verify that the server rejects POST requests.

```sh
python3 -m unittest discover -s tests -p 'test_api.py' -v
```

For the full suite, install Playwright and Chromium in your development environment.

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install -r requirements-test.txt
python -m playwright install chromium
python -m unittest discover -s tests -v
```

The [browser tests](tests/test_ui.py) compare the page with the API response, toggle checkboxes and reload the page. One test intercepts the first task request and returns HTTP 503. It then clicks the retry button and checks that all ten tasks appear.

If you already have Chromium, you can skip the browser download and set `CHROMIUM_PATH` to the executable's absolute path before running the suite.
