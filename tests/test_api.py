"""Check the task API over HTTP."""

import json
from urllib.error import HTTPError
from urllib.request import Request, urlopen

from tests.server import ServerTest


class TaskApiTests(ServerTest):
    """Verify the public contract of the task endpoint."""

    def test_list(self):
        """Clients expect ten nonempty titles and consecutive one-based IDs."""
        with urlopen(self.url + "/api/tasks", timeout=5) as response:
            self.assertEqual(response.status, 200)
            self.assertEqual(response.headers.get_content_type(), "application/json")
            tasks = json.load(response)

        self.assertIsInstance(tasks, list)
        self.assertEqual(len(tasks), 10)
        for position, task in enumerate(tasks, start=1):
            with self.subTest(position=position):
                self.assertEqual(set(task), {"id", "title"})
                self.assertIs(type(task["id"]), int)
                self.assertEqual(task["id"], position)
                self.assertIsInstance(task["title"], str)
                self.assertTrue(task["title"].strip())

    def post(self, title):
        """Build a request to submit a title to the isolated test server."""
        return Request(
            self.url + "/api/tasks",
            data=json.dumps({"title": title}).encode(),
            headers={"Content-Type": "application/json"},
        )

    def test_create(self):
        """Save trimmed titles and retrieve them in creation order."""
        for key, title in enumerate(["Team's notes", "x" * 200], start=11):
            with urlopen(self.post(f"  {title} "), timeout=5) as response:
                self.assertEqual(response.status, 201)
                self.assertEqual(json.load(response), {"id": key, "title": title})
        with urlopen(self.url + "/api/tasks", timeout=5) as response:
            tasks = json.load(response)
        self.assertEqual(len(tasks), 12)
        self.assertEqual(tasks[-2]["title"], "Team's notes")

    def test_invalid_titles(self):
        """Reject blank, oversized and non-string values without inserting rows."""
        for title in ["", "  ", "x" * 201, None, 42]:
            with self.subTest(title=title), self.assertRaises(HTTPError) as error:
                with urlopen(self.post(title), timeout=5):
                    self.fail("Invalid title accepted")
            with error.exception as response:
                self.assertEqual(response.code, 422)
        with urlopen(self.url + "/api/tasks", timeout=5) as response:
            self.assertEqual(len(json.load(response)), 10)
