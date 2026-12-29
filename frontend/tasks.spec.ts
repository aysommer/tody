import { editor, viewer } from "./test-access";
import { expect, test } from "@playwright/test";
import type { Task } from "./api";

test.beforeEach(async ({ page }) => {
  await page.addInitScript(key => sessionStorage.setItem("tody-key", key), editor);
});

test("show tasks in API order", async ({ page }) => {
  const tasks: Task[] = await (await page.request.get("/api/tasks", { headers: { Authorization: "Bearer " + editor } })).json();
  await page.goto("/");
  await expect(page.locator(".title")).toHaveText(tasks.map(task => task.title));
});

test("update progress in both directions and preserve it on reload", async ({ page }) => {
  await page.goto("/");
  const boxes = page.getByRole("checkbox");
  const progress = page.getByRole("progressbar");
  await boxes.first().check();
  await boxes.last().check();
  await expect(progress).toHaveAttribute("value", "2");
  await boxes.first().uncheck();
  await expect(progress).toHaveAttribute("value", "1");
  await page.reload();
  await expect(progress).toHaveAttribute("value", "1");
  await expect(boxes.last()).toBeChecked();
  await boxes.last().uncheck();
  await expect(progress).toHaveAttribute("value", "0");
});

test("retry a failed list request", async ({ page }) => {
  await page.route("**/api/tasks", route => route.fulfill({ status: 503 }), { times: 1 });
  await page.goto("/");
  await page.getByRole("button", { name: "Retry" }).click();
  await expect(page.getByRole("checkbox").first()).toBeVisible();
});

test("append a task without losing progress", async ({ page }) => {
  await page.goto("/");
  const boxes = page.getByRole("checkbox");
  await boxes.first().check();
  const total = await boxes.count() + 1;
  const field = page.getByRole("textbox", { name: "New task" });
  await field.fill("  Book a meeting  ");
  await field.press("Enter");
  await expect(boxes).toHaveCount(total);
  await expect(boxes.first()).toBeChecked();
  await expect(page.getByText(`1 of ${total} completed`)).toBeVisible();
  await expect(field).toHaveValue("");
  await page.reload();
  await expect(boxes.last()).toHaveAccessibleName("Book a meeting");
});

test("keep the draft on error and retry once", async ({ page }) => {
  await page.goto("/");
  const field = page.getByRole("textbox", { name: "New task" });
  await field.fill("Review the budget");
  const boxes = page.getByRole("checkbox");
  const count = await boxes.count();
  await page.route("**/api/tasks", route => route.fulfill({ status: 503 }), { times: 1 });
  const button = page.getByRole("button", { name: "Add task" });
  await button.click();
  await expect(page.getByRole("status")).toContainText("Could not save");
  await expect(field).toHaveValue("Review the budget");
  await expect(boxes).toHaveCount(count);
  await button.click();
  await expect(boxes).toHaveCount(count + 1);
});

test("create, edit, clear a deadline and delete a task", async ({ page }) => {
  await page.goto("/");
  const form = page.locator("main > form");
  await form.getByRole("textbox", { name: "New task" }).fill("Release");
  await form.getByLabel("Due date").fill("2028-02-29");
  await form.getByLabel("Priority").selectOption("high");
  await form.getByRole("button").click();
  const row = page.getByRole("listitem").last();
  await expect(row.locator("time")).toHaveAttribute("datetime", "2028-02-29");
  await expect(row.locator(".priority")).toHaveText("High");
  await row.getByTitle("Edit").click();
  await row.getByLabel("Task title").fill("Release notes");
  await row.getByLabel("Priority").selectOption("medium");
  await row.getByLabel("Due date").fill("");
  await row.getByRole("button", {name: "Save"}).click();
  await expect(row.getByRole("checkbox")).toHaveAccessibleName("Release notes");
  await page.reload();
  await expect(row.locator(".priority")).toHaveText("Medium");
  await expect(row.locator("time")).toHaveCount(0);
  page.once("dialog", dialog => dialog.accept());
  await row.getByTitle("Delete").click();
  await expect(page.getByText("Release notes")).toHaveCount(0);
  await page.reload();
  await expect(page.getByText("Release notes")).toHaveCount(0);
});

test("reorder with a pointer and a keyboard across reloads", async ({ page }) => {
  await page.goto("/");
  const rows = page.getByRole("listitem");
  const original = await rows.first().locator(".title").innerText();
  await rows.first().locator(".grip").dragTo(rows.nth(2));
  await expect(rows.nth(2).locator(".title")).toHaveText(original);
  await page.reload();
  await expect(rows.nth(2).locator(".title")).toHaveText(original);
  await rows.nth(2).locator(".grip").press("ArrowUp");
  await expect(rows.nth(1).locator(".title")).toHaveText(original);
  await expect(rows.nth(1).locator(".grip")).toBeFocused();
});

test("failed updates roll back the checkbox and preserve the order", async ({ page }) => {
  await page.goto("/");
  const rows = page.getByRole("listitem");
  const checkbox = rows.first().getByRole("checkbox");
  const checked = await checkbox.isChecked();
  const original = await rows.first().locator(".title").innerText();
  await page.route("**/api/tasks/*", route => route.fulfill({ status: 503 }), { times: 1 });
  await checkbox.click();
  await expect(page.getByRole("status")).toContainText("Could not save");
  await expect(checkbox).toBeChecked({ checked });
  await page.route("**/api/tasks/order", route => route.fulfill({ status: 409 }), { times: 1 });
  await rows.first().locator(".grip").press("ArrowDown");
  await expect(page.getByRole("status")).toContainText("Reload");
  await expect(rows.first().locator(".title")).toHaveText(original);
});

test("sign out, reject a bad key and sign in as a viewer", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("checkbox").first()).toBeVisible();
  await page.getByText("Sign out").click();
  await page.getByLabel("Access key").fill("0".repeat(64));
  await page.getByRole("button", { name: "Sign in" }).click();
  await expect(page.getByRole("alert")).toContainText("Invalid");
  await page.getByLabel("Access key").fill(viewer);
  await page.getByRole("button", { name: "Sign in" }).click();
  await expect(page.getByText("Read-only access")).toBeVisible();
  await expect(page.getByRole("checkbox").first()).toBeDisabled();
  await expect(page.getByTitle("Delete").first()).not.toBeVisible();
  await expect(page.getByLabel("New task")).toHaveCount(0);
});

test("serve Swagger without external resources", async ({ page }) => {
  const external: string[] = [];
  page.on("request", r => {
    if (!r.url().startsWith("http://127.0.0.1:3199/") && !r.url().startsWith("data:")) external.push(r.url());
  });
  await page.goto("/docs");
  await expect(page.getByText("Tody API", {exact:false}).first()).toBeVisible();
  expect(external).toEqual([]);
});
