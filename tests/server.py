"""Run each integration test against a private database and HTTP port."""

import socket
import shutil
import tempfile
import threading
import time
import unittest
from pathlib import Path
from unittest.mock import patch

import uvicorn

from api import main


class ServerTest(unittest.TestCase):
    """Serve the real application on a free loopback port for one test."""

    def setUp(self):
        """Keep the test server independent of any running Docker instance."""
        directory = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, directory)
        self.enterContext(patch.object(main, "DATABASE", Path(directory) / "test.sqlite3"))
        listener = socket.socket()
        self.addCleanup(listener.close)
        listener.bind(("127.0.0.1", 0))
        self.url = f"http://127.0.0.1:{listener.getsockname()[1]}"
        server = uvicorn.Server(uvicorn.Config(main.app, log_level="error", ws="none"))
        thread = threading.Thread(target=server.run, kwargs={"sockets": [listener]}, daemon=True)
        thread.start()
        self.addCleanup(thread.join, 5)
        self.addCleanup(setattr, server, "should_exit", True)
        deadline = time.monotonic() + 5
        while not server.started:
            if not thread.is_alive() or time.monotonic() >= deadline:
                self.fail("Test server failed to start")
            time.sleep(0.01)
