import { expect, test } from "@playwright/test";
import type { Task } from "./api";

test("show tasks in API order", async ({ page }) => {
  const tasks: Task[] = await (await page.request.get("/api/tasks")).json();
  await page.goto("/");
  await expect(page.getByRole("listitem")).toHaveText(tasks.map(task => task.title));
});

test("update progress in both directions and clear it on reload", async ({ page }) => {
  await page.goto("/");
  const boxes = page.getByRole("checkbox");
  const progress = page.getByRole("progressbar");
  await boxes.first().check();
  await boxes.last().check();
  await expect(progress).toHaveAttribute("value", "2");
  await boxes.first().uncheck();
  await expect(progress).toHaveAttribute("value", "1");
  await page.reload();
  await expect(progress).toHaveAttribute("value", "0");
  await expect(page.locator("input:checked")).toHaveCount(0);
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
  const field = page.getByRole("textbox");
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
  const field = page.getByRole("textbox");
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
