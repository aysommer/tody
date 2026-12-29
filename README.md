# Tody

Tody shows ten tasks on a single page. Check a box to update the count and progress bar. Reloading the page clears all checkmarks. Each tab keeps its own progress, and the browser never sends it to the server.

## Run with Docker

Start Docker and make sure Docker Compose v2 is installed. If you already have a checkout, run just the last command from the project root.

```sh
git clone https://github.com/aysommer/tody.git
cd tody
docker compose up --build -d
```

Open [localhost:3000](http://localhost:3000). If the page doesn't load, run `docker compose logs app` to check whether Uvicorn started.

The Docker build uses Node.js to compile the SolidJS app. FastAPI serves the resulting files and the API from one container. You can run the app without installing Python or Node.js on your machine.

To stop the app and remove the container, run `docker compose down` from the project directory.

## Read the task list

`GET /api/tasks` takes no parameters. It returns HTTP 200 and a JSON array of ten objects in display order. Use curl to see the full response.

```sh
curl -fsS http://localhost:3000/api/tasks
```

The integer `id` is the task's position in the list, starting at 1. Reordering the list changes the IDs. The page displays the `title` string next to the checkbox.

You can also try the request in [Swagger UI](http://localhost:3000/docs) or download the [OpenAPI schema](http://localhost:3000/openapi.json).

## Change the tasks

Edit `TITLES` in [api/main.py](api/main.py). Keep ten entries if you want to preserve the API contract. The UI reads the list length from the response.

The container uses a copy of the source files. After changing the list or editing [the SolidJS component](frontend/main.jsx), run `docker compose up --build -d` again and reload the page.

## Work on the app without Docker

Use Python 3.12 and Node.js 24. The commands below assume a POSIX shell and start in the project root.

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install -r api/requirements.txt
npm ci --prefix frontend
npm run build --prefix frontend
python -m uvicorn api.main:app --reload --port 3000
```

If Docker is already using port 3000, stop the container with `docker compose down` first.

[FastAPI](api/main.py) mounts `frontend/dist` at startup, so the first frontend build must finish before you start Uvicorn. Uvicorn reloads Python changes automatically. After editing JSX or CSS, run `npm run build --prefix frontend` in another terminal and refresh the page.

## Check the code

Run these commands from the project root with your virtual environment active. If you only ran the Docker setup, create and activate the virtual environment as shown above.

```sh
python -m pip install -r api/requirements.txt -r requirements-test.txt
python -m pylint api tests/*.py
npm ci --prefix frontend
npm run lint --prefix frontend
```

Pylint checks the API and Python tests, including module, class and function docstrings. FastAPI also uses the endpoint docstring in Swagger UI. Keep it focused on what a caller can expect.

[ESLint](frontend/eslint.config.js) checks the SolidJS components and JavaScript configuration files. Document functions in English with JSDoc. Describe each parameter with `@param` and the returned value with `@returns` when the function returns one. The lint command treats warnings as failures.

## Run the tests

Leave the app running on port 3000. Run the tests from the project root on the host.

The [API tests](tests/test_api.py) use the Python standard library. They check the response format, task count, IDs and titles. They also verify that the server rejects POST requests.

```sh
python3 -m unittest discover -s tests -p 'test_api.py' -v
```

For the full suite, activate your virtual environment and install the test dependencies and Chromium.

```sh
python -m pip install -r requirements-test.txt
python -m playwright install chromium
python -m unittest discover -s tests -v
```

The [browser tests](tests/test_ui.py) compare the page with the API response, toggle checkboxes and reload the page. One test intercepts the first task request and returns HTTP 503. It then clicks the retry button and checks that all ten tasks appear.

If you already have Chromium, you can skip the browser download and set `CHROMIUM_PATH` to the executable's absolute path before running the suite.
