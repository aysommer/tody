"""Serve the read-only task list and the compiled SolidJS application."""

from pathlib import Path

from fastapi import FastAPI
from fastapi.staticfiles import StaticFiles
from pydantic import BaseModel, Field

UI_DIR = Path(__file__).resolve().parents[1] / "frontend" / "dist"

app = FastAPI(
    title="Tody API",
    description="Read the ten tasks shown in the checklist. Each tab tracks its own progress.",
)


class Task(BaseModel):
    """A checklist entry in display order."""

    id: int = Field(description="Position in the list, starting at 1.")
    title: str = Field(description="Task text shown next to the checkbox.")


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


@app.get("/api/tasks", summary="List all tasks")
def get_tasks() -> list[Task]:
    """Return all ten tasks in display order.

    Each ID is the one-based position of a title in the list. Reordering
    the titles changes their IDs.
    """
    return [Task(id=i, title=title) for i, title in enumerate(TITLES, start=1)]


# Register the catch-all static route after the API routes.
app.mount("/", StaticFiles(directory=UI_DIR, html=True), name="frontend")
