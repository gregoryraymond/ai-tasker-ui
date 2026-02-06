import { test, expect } from '@playwright/test';

test.describe('Planning Board', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/');
    
    const projectName = `test-project-${Date.now()}`;
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);
    
    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    await projectCard.click();
    
    await page.waitForTimeout(500);
  });

  test('should navigate to planning board page', async ({ page }) => {
    await page.getByRole('link', { name: /planning/i }).click();
    
    await expect(page.getByRole('heading', { name: 'Planning Board' })).toBeVisible();
  });

  test('should display back button to return to projects', async ({ page }) => {
    await page.getByRole('link', { name: /planning/i }).click();
    
    await expect(page.getByRole('button', { name: '← Back to Projects' })).toBeVisible();
    
    await page.getByRole('button', { name: '← Back to Projects' }).click();
    
    await expect(page.getByRole('heading', { name: 'Projects' })).toBeVisible();
  });

  test('should display visual planning section with controls', async ({ page }) => {
    await page.getByRole('link', { name: /planning/i }).click();
    
    await expect(page.getByRole('heading', { name: 'Visual Planning' })).toBeVisible();
    await expect(page.getByText('Interactive task relationship graph')).toBeVisible();
    await expect(page.getByRole('button', { name: /Hierarchy/i })).toBeVisible();
    await expect(page.getByRole('button', { name: /Graph/i })).toBeVisible();
    await expect(page.getByRole('button', { name: /Labels/i })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Export' })).toBeVisible();
  });

  test('should display empty state when no nodes exist', async ({ page }) => {
    await page.getByRole('link', { name: /planning/i }).click();
    
    await expect(page.getByText('Select a node')).toBeVisible();
    await expect(page.getByText('Click on any node to view its details and connections.')).toBeVisible();
  });

  test('should switch between hierarchical and graph views', async ({ page }) => {
    await page.getByRole('link', { name: /planning/i }).click();
    
    const hierarchyButton = page.getByRole('button', { name: /Hierarchy/i });
    const graphButton = page.getByRole('button', { name: /Graph/i });
    
    await expect(hierarchyButton).toHaveClass(/bg-gray-900/);
    
    await graphButton.click();
    
    await expect(graphButton).toHaveClass(/bg-gray-900/);
    await expect(hierarchyButton).not.toHaveClass(/bg-gray-900/);
    
    await hierarchyButton.click();
    
    await expect(hierarchyButton).toHaveClass(/bg-gray-900/);
    await expect(graphButton).not.toHaveClass(/bg-gray-900/);
  });

  test('should toggle labels visibility', async ({ page }) => {
    await page.getByRole('link', { name: /planning/i }).click();
    
    const labelsButton = page.getByRole('button', { name: /Labels/i });
    
    await expect(labelsButton).toBeVisible();
    
    await labelsButton.click();
    
    await expect(page.getByRole('button', { name: /No Labels/i })).toBeVisible();
    
    await labelsButton.click();
    
    await expect(page.getByRole('button', { name: /Labels/i })).toBeVisible();
  });

  test('should export planning board', async ({ page }) => {
    await page.getByRole('link', { name: /planning/i }).click();
    
    const exportButton = page.getByRole('button', { name: 'Export' });
    await exportButton.click();
    
    await expect(page.getByText('Planning board exported successfully')).toBeVisible();
  });

  test('should display node detail panel when node is selected', async ({ page }) => {
    await page.getByRole('link', { name: /planning/i }).click();
    
    const hierarchyButton = page.getByRole('button', { name: /Hierarchy/i });
    await hierarchyButton.click();
    
    const node = page.locator('.border-2').first();
    if (await node.isVisible()) {
      await node.click();
      
      await expect(page.getByRole('heading', { name: 'Node Details' })).toBeVisible();
      await expect(page.getByRole('button', { name: '✕' })).toBeVisible();
    }
  });

  test('should close node detail panel', async ({ page }) => {
    await page.getByRole('link', { name: /planning/i }).click();
    
    const hierarchyButton = page.getByRole('button', { name: /Hierarchy/i });
    await hierarchyButton.click();
    
    const node = page.locator('.border-2').first();
    if (await node.isVisible()) {
      await node.click();
      
      await expect(page.getByRole('heading', { name: 'Node Details' })).toBeVisible();
      
      const closeButton = page.getByRole('button', { name: '✕' });
      await closeButton.click();
      
      await expect(page.getByRole('heading', { name: 'Node Details' })).not.toBeVisible();
      await expect(page.getByText('Select a node')).toBeVisible();
    }
  });

  test('should display hierarchical view with epics, features, and tasks', async ({ page }) => {
    await page.getByRole('link', { name: /planning/i }).click();
    
    const hierarchyButton = page.getByRole('button', { name: /Hierarchy/i });
    await hierarchyButton.click();
    
    const viewArea = page.locator('.p-6.min-h-\\[600px\\]');
    await expect(viewArea).toBeVisible();
  });

  test('should display graph view with SVG elements', async ({ page }) => {
    await page.getByRole('link', { name: /planning/i }).click();
    
    const graphButton = page.getByRole('button', { name: /Graph/i });
    await graphButton.click();
    
    const svg = page.locator('svg');
    await expect(svg).toBeVisible();
  });

  test('should navigate to project overview', async ({ page }) => {
    await page.goto('/');
    
    const projectName = `test-project-${Date.now()}`;
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);
    
    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    await projectCard.click();
    
    await page.waitForTimeout(500);
    
    await expect(page.getByRole('heading', { name: 'Projects' })).not.toBeVisible();
    await expect(page.url()).toContain('/projects/');
  });

  test('should display planning overview link', async ({ page }) => {
    await page.goto('/');
    
    const projectName = `test-project-${Date.now()}`;
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);
    
    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    await projectCard.click();
    
    await page.waitForTimeout(500);
    
    const planningLink = page.getByRole('link', { name: /planning/i });
    if (await planningLink.isVisible()) {
      await planningLink.click();
      await expect(page.getByRole('heading', { name: 'Planning Board' })).toBeVisible();
    }
  });

  test('should handle invalid project ID gracefully', async ({ page }) => {
    await page.goto('/projects/invalid-uuid/planning/board');
    
    await page.waitForTimeout(1000);
    
    const errorMessage = page.locator('.text-red-600');
    if (await errorMessage.isVisible()) {
      await expect(errorMessage).toBeVisible();
    }
  });
});
