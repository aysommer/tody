"""Check the running API using only the Python standard library."""

import json
import unittest
from urllib.error import HTTPError
from urllib.request import Request, urlopen

URL = "http://localhost:3000/api/tasks"


class TaskApiTests(unittest.TestCase):
    """Verify the public contract of the task endpoint."""

    def test_list(self):
        """Clients expect ten nonempty titles and consecutive one-based IDs."""
        with urlopen(URL, timeout=5) as response:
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

    def test_read_only(self):
        """The server must reject attempts to save checkbox state."""
        with self.assertRaises(HTTPError) as error:
            with urlopen(Request(URL, method="POST"), timeout=5):
                self.fail("POST unexpectedly succeeded")
        with error.exception as response:
            self.assertEqual(response.code, 405)
