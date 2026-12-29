"""Exercise the built SolidJS app in Chromium."""

import os
import unittest

from playwright.sync_api import expect, sync_playwright

URL = "http://localhost:3000"


class ChecklistTests(unittest.TestCase):
    """Check rendering, browser-local state and request recovery."""

    def setUp(self):
        """Give each test a clean browser and close it even on failure."""
        playwright = sync_playwright().start()
        self.addCleanup(playwright.stop)
        browser = playwright.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH"))
        self.addCleanup(browser.close)
        self.page = browser.new_page()
        self.boxes = self.page.get_by_role("checkbox")

    def test_titles(self):
        """The rendered list should follow the order returned by the API."""
        tasks = self.page.request.get(f"{URL}/api/tasks").json()
        self.page.goto(URL)
        expect(self.page.get_by_role("listitem")).to_have_text(
            [task["title"] for task in tasks]
        )
        expect(self.boxes).to_have_count(10)

    def test_progress(self):
        """Checking and unchecking tasks updates both progress indicators."""
        self.page.goto(URL)
        progress = self.page.get_by_role("progressbar")
        expect(progress).to_have_attribute("max", "10")
        self.boxes.first.check()
        self.boxes.last.check()
        expect(progress).to_have_attribute("value", "2")
        self.boxes.first.uncheck()
        expect(progress).to_have_attribute("value", "1")
        expect(self.page.get_by_text("1 of 10 completed")).to_be_visible()

    def test_reload(self):
        """A new page starts with no completed tasks."""
        self.page.goto(URL)
        self.boxes.first.check()
        self.page.reload()
        expect(self.boxes).to_have_count(10)
        expect(self.page.locator("input:checked")).to_have_count(0)
        expect(self.page.get_by_role("progressbar")).to_have_attribute("value", "0")

    def test_retry(self):
        """Fail the first request and let the retry reach FastAPI."""
        self.page.route("**/api/tasks", self.fail_request, times=1)
        self.page.goto(URL)
        retry = self.page.get_by_role("button", name="Retry")
        retry.click(timeout=5000)
        expect(self.boxes).to_have_count(10)
        expect(retry).to_have_count(0)

    @staticmethod
    def fail_request(route):
        """Simulate a temporary server outage without stopping the container."""
        route.fulfill(status=503)
