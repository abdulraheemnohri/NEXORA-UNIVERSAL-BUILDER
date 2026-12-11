import { expect, test } from "@playwright/test";

test("shows the NEXORA workspace and built-in modules", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "NEXORA Universal Builder" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Built-in platform modules" })).toBeVisible();
  await expect(page.getByText("Complaint & service requests")).toBeVisible();
  await expect(page.getByText("Notification engine")).toBeVisible();
  await expect(page.getByText("Plugin & extension manager")).toBeVisible();
  await expect(page.getByText("Billing & finance")).toBeVisible();
});

test("navigation selection changes without a network dependency", async ({ page }) => {
  await page.goto("/");
  const workflowButton = page.getByRole("button", { name: /Workflow studio/i });
  await workflowButton.click();
  await expect(workflowButton).toHaveClass(/active/);
});

test("applications workspace explains browser preview storage limits", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Applications" }).click();
  await expect(page.getByRole("heading", { name: "Your applications" })).toBeVisible();
  await expect(page.getByText(/Project persistence is available inside the Tauri desktop app/)).toBeVisible();
  await expect(page.getByRole("button", { name: "＋ New application" })).toBeDisabled();
});


test("form designer explains native storage boundary in browser preview", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Form designer" }).click();
  await expect(page.getByRole("heading", { name: "Form designer" })).toBeVisible();
  await expect(page.getByText(/Form storage requires the Tauri desktop app/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Save form" })).toBeDisabled();
});

test("data designer explains native storage boundary in browser preview", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Data designer" }).click();
  await expect(page.getByRole("heading", { name: "Data designer" })).toBeVisible();
  await expect(page.getByText(/Data model storage requires the Tauri desktop app/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Save data model" })).toBeDisabled();
  await expect(page.getByRole("heading", { name: "No application selected" })).toBeVisible();
});

test("data designer exposes relationship controls only after an application is selected", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Data designer" }).click();
  await expect(page.getByRole("heading", { name: "No application selected" })).toBeVisible();
  await expect(page.getByRole("button", { name: /Add relationship/ })).toHaveCount(0);
});


test("data designer keeps schema apply unavailable in browser preview", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Data designer" }).click();
  await expect(page.getByRole("heading", { name: "No application selected" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Review & apply migration" })).toHaveCount(0);
});


test("data records workspace explains native runtime and requires an application", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Data records" }).click();
  await expect(page.getByRole("heading", { name: "Data records" })).toBeVisible();
  await expect(page.getByText(/Record operations require the native Tauri runtime/)).toBeVisible();
  await expect(page.getByRole("heading", { name: "No application selected" })).toBeVisible();
});
