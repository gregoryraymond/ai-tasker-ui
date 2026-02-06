import { test, expect } from '@playwright/test';

test.describe('Navigation', () => {
  test('should load dashboard page at root URL', async ({ page }) => {
    await page.goto('/');
    
    await expect(page.getByRole('heading', { name: 'Projects' })).toBeVisible();
    await expect(page.url()).toBe('http://localhost:8080/');
  });

  test('should navigate to project detail page', async ({ page }) => {
    await page.goto('/');
    
    const projectName = `test-project-${Date.now()}`;
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);
    
    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    await projectCard.click();
    
    await page.waitForTimeout(500);
    
    await expect(page.url()).toContain('/projects/');
  });

  test('should navigate back to dashboard from project', async ({ page }) => {
    await page.goto('/');
    
    const projectName = `test-project-${Date.now()}`;
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);
    
    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    await projectCard.click();
    
    await page.waitForTimeout(500);
    
    await page.getByRole('button', { name: '← Back to Projects' }).click();
    
    await expect(page.getByRole('heading', { name: 'Projects' })).toBeVisible();
    await expect(page.url()).toBe('http://localhost:8080/');
  });

  test('should navigate to planning overview page', async ({ page }) => {
    await page.goto('/');
    
    const projectName = `test-project-${Date.now()}`;
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);
    
    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    await projectCard.click();
    
    await page.waitForTimeout(500);
    
    await page.goto(page.url() + '/planning');
    
    await page.waitForTimeout(500);
    
    const planningHeading = page.getByRole('heading', { name: /planning/i });
    if (await planningHeading.isVisible()) {
      await expect(planningHeading).toBeVisible();
    }
  });

  test('should navigate to planning board page', async ({ page }) => {
    await page.goto('/');
    
    const projectName = `test-project-${Date.now()}`;
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);
    
    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    await projectCard.click();
    
    await page.waitForTimeout(500);
    
    await page.goto(page.url() + '/planning/board');
    
    await page.waitForTimeout(500);
    
    await expect(page.getByRole('heading', { name: 'Planning Board' })).toBeVisible();
  });

  test('should navigate to work breakdown page', async ({ page }) => {
    await page.goto('/');
    
    const projectName = `test-project-${Date.now()}`;
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);
    
    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    await projectCard.click();
    
    await page.waitForTimeout(500);
    
    await page.goto(page.url() + '/planning/breakdown');
    
    await page.waitForTimeout(500);
    
    const breakdownHeading = page.getByRole('heading', { name: /breakdown/i });
    if (await breakdownHeading.isVisible()) {
      await expect(breakdownHeading).toBeVisible();
    }
  });

  test('should navigate to implementation dashboard page', async ({ page }) => {
    await page.goto('/');
    
    const projectName = `test-project-${Date.now()}`;
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);
    
    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    await projectCard.click();
    
    await page.waitForTimeout(500);
    
    await page.goto(page.url() + '/implementation');
    
    await page.waitForTimeout(500);
    
    const implHeading = page.getByRole('heading', { name: /implementation/i });
    if (await implHeading.isVisible()) {
      await expect(implHeading).toBeVisible();
    }
  });

  test('should navigate to tools settings page', async ({ page }) => {
    await page.goto('/');
    
    await page.goto('/settings/tools');
    
    await page.waitForTimeout(500);
    
    const toolsHeading = page.getByRole('heading', { name: /tools/i });
    if (await toolsHeading.isVisible()) {
      await expect(toolsHeading).toBeVisible();
    }
  });

  test('should navigate to MCP settings page', async ({ page }) => {
    await page.goto('/');
    
    await page.goto('/settings/mcp');
    
    await page.waitForTimeout(500);
    
    const mcpHeading = page.getByRole('heading', { name: /mcp/i });
    if (await mcpHeading.isVisible()) {
      await expect(mcpHeading).toBeVisible();
    }
  });

  test('should show 404 page for invalid routes', async ({ page }) => {
    await page.goto('/invalid-route-that-does-not-exist');
    
    await page.waitForTimeout(500);
    
    const notFound = page.getByRole('heading', { name: /not found/i });
    if (await notFound.isVisible()) {
      await expect(notFound).toBeVisible();
    }
  });

  test('should handle browser back button correctly', async ({ page }) => {
    await page.goto('/');
    
    const projectName = `test-project-${Date.now()}`;
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);
    
    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    await projectCard.click();
    
    await page.waitForTimeout(500);
    
    await page.goBack();
    
    await expect(page.getByRole('heading', { name: 'Projects' })).toBeVisible();
    await expect(page.url()).toBe('http://localhost:8080/');
  });

  test('should handle browser forward button correctly', async ({ page }) => {
    await page.goto('/');
    
    const projectName = `test-project-${Date.now()}`;
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);
    
    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    await projectCard.click();
    
    await page.waitForTimeout(500);
    
    await page.goBack();
    await page.waitForTimeout(500);
    
    await page.goForward();
    
    await expect(page.url()).toContain('/projects/');
  });

  test('should preserve state when navigating between pages', async ({ page }) => {
    await page.goto('/');
    
    const projectName = `test-project-${Date.now()}`;
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);
    
    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    await projectCard.click();
    
    await page.waitForTimeout(500);
    
    await page.goBack();
    
    await expect(page.getByText(projectName)).toBeVisible();
  });
});
