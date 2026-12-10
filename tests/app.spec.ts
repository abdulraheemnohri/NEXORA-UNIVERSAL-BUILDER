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
