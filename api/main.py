"""Serve the shared SQLite checklist and the compiled SolidJS application."""

import os
import sqlite3
from contextlib import asynccontextmanager, closing
from pathlib import Path
from typing import Annotated

from fastapi import FastAPI
from fastapi.staticfiles import StaticFiles
from pydantic import BaseModel, Field, StringConstraints

UI_DIR = Path(__file__).resolve().parents[1] / "frontend" / "dist"
DATABASE = Path(os.getenv("TODY_DB", "data/tasks.sqlite3"))
TITLES = [
    "Check work email",
    "Agree on a plan for the week",
    "Draft the homepage layout",
    "Review changes with the designer",
    "Update the API documentation",
    "Review the latest code changes",
    "Run the automated tests",
    "Collect feedback from the team",
    "Send the project report",
    "Plan tomorrow's work",
]


class NewTask(BaseModel):
    """A title must contain between 1 and 200 characters after trimming."""

    title: Annotated[str, StringConstraints(strip_whitespace=True, min_length=1, max_length=200)]


class Task(NewTask):
    """A saved task with a permanent ID."""

    id: int = Field(description="Unique ID assigned by the server.")


@asynccontextmanager
async def lifespan(_app: FastAPI):
    """Create the database and seed the checklist once, even across restarts."""
    DATABASE.parent.mkdir(parents=True, exist_ok=True)
    with closing(sqlite3.connect(DATABASE)) as db:
        db.execute("BEGIN IMMEDIATE")
        db.execute("CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL)")
        if not db.execute("SELECT 1 FROM tasks LIMIT 1").fetchone():
            db.executemany("INSERT INTO tasks (title) VALUES (?)", [(title,) for title in TITLES])
        db.commit()
    yield


app = FastAPI(title="Tody API", lifespan=lifespan)


@app.get("/api/tasks")
def get_tasks() -> list[Task]:
    """Return all tasks in creation order, oldest first."""
    with closing(sqlite3.connect(DATABASE)) as db:
        rows = db.execute("SELECT id, title FROM tasks ORDER BY id")
        return [Task(id=key, title=title) for key, title in rows]


@app.post("/api/tasks", status_code=201)
def create_task(task: NewTask) -> Task:
    """Save a task and return its generated ID and trimmed title."""
    with closing(sqlite3.connect(DATABASE)) as db:
        cursor = db.execute("INSERT INTO tasks (title) VALUES (?)", (task.title,))
        db.commit()
        return Task(id=cursor.lastrowid, title=task.title)


# Register the catch-all static route after the API routes.
app.mount("/", StaticFiles(directory=UI_DIR, html=True), name="frontend")
