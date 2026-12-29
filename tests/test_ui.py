"""Exercise the built SolidJS app in Chromium."""

import os

from playwright.sync_api import expect, sync_playwright

from tests.server import ServerTest


class ChecklistTests(ServerTest):
    """Check rendering, browser-local state and request recovery."""

    def setUp(self):
        """Give each test a clean browser and close it even on failure."""
        super().setUp()
        playwright = sync_playwright().start()
        self.addCleanup(playwright.stop)
        browser = playwright.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH"))
        self.addCleanup(browser.close)
        self.page = browser.new_page()
        self.boxes = self.page.get_by_role("checkbox")

    def test_titles(self):
        """The rendered list should follow the order returned by the API."""
        tasks = self.page.request.get(f"{self.url}/api/tasks").json()
        self.page.goto(self.url)
        expect(self.page.get_by_role("listitem")).to_have_text(
            [task["title"] for task in tasks]
        )
        expect(self.boxes).to_have_count(10)

    def test_progress(self):
        """Checking and unchecking tasks updates both progress indicators."""
        self.page.goto(self.url)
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
        self.page.goto(self.url)
        self.boxes.first.check()
        self.page.reload()
        expect(self.boxes).to_have_count(10)
        expect(self.page.locator("input:checked")).to_have_count(0)
        expect(self.page.get_by_role("progressbar")).to_have_attribute("value", "0")

    def test_retry(self):
        """Fail the first request and let the retry reach FastAPI."""
        self.page.route("**/api/tasks", self.fail_request, times=1)
        self.page.goto(self.url)
        retry = self.page.get_by_role("button", name="Retry")
        retry.click(timeout=5000)
        expect(self.boxes).to_have_count(10)
        expect(retry).to_have_count(0)

    @staticmethod
    def fail_request(route):
        """Simulate a temporary server outage without stopping the container."""
        route.fulfill(status=503)

    def test_add_task(self):
        """Adding a task preserves progress and persists the new row after reload."""
        self.page.goto(self.url)
        self.boxes.first.check()
        field = self.page.get_by_role("textbox", name="New task")
        field.fill("  Book a meeting  ")
        field.press("Enter")
        expect(self.boxes).to_have_count(11)
        expect(self.boxes.first).to_be_checked()
        expect(self.page.get_by_text("1 of 11 completed")).to_be_visible()
        expect(field).to_have_value("")
        self.page.reload()
        expect(self.boxes.last).to_have_accessible_name("Book a meeting")
        expect(self.boxes).to_have_count(11)

    def test_failed_save(self):
        """Preserve the draft and avoid duplicate rows after a failed request."""
        self.page.goto(self.url)
        field = self.page.get_by_role("textbox")
        field.fill("Review the budget")
        self.page.route("**/api/tasks", self.fail_request, times=1)
        button = self.page.get_by_role("button", name="Add task")
        button.click()
        expect(self.page.get_by_role("status")).to_contain_text("Could not save")
        expect(field).to_have_value("Review the budget")
        expect(self.boxes).to_have_count(10)
        button.click()
        expect(self.boxes).to_have_count(11)
