import { test, expect } from '@playwright/test';

test.describe('Dashboard', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/');
  });

  test('should display the dashboard page', async ({ page }) => {
    await expect(page.getByRole('heading', { name: 'Projects' })).toBeVisible();
    await expect(page.getByText('Local dev uses an in-memory backend')).toBeVisible();
  });

  test('should display project creation form', async ({ page }) => {
    await expect(page.getByRole('heading', { name: 'Create project' })).toBeVisible();
    await expect(page.getByLabel('Name')).toBeVisible();
    await expect(page.getByLabel('Root path (relative to server PROJECTS_ROOT)')).toBeVisible();
    await expect(page.getByRole('combobox', { name: 'CLI' })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Create' })).toBeVisible();
  });

  test('should display projects list section', async ({ page }) => {
    await expect(page.getByRole('heading', { name: 'All projects' })).toBeVisible();
    await expect(page.getByPlaceholder('Search...')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Refresh' })).toBeVisible();
  });

  test('should show empty state when no projects exist', async ({ page }) => {
    const emptyState = page.getByText('No projects yet');
    await expect(emptyState).toBeVisible();
    await expect(page.getByText('Create your first project to get started with AI-powered task management.')).toBeVisible();
  });

  test('should show validation error when creating project without name', async ({ page }) => {
    const createButton = page.getByRole('button', { name: 'Create' });
    await createButton.click();

    await expect(page.getByText('Project name is required')).toBeVisible();
  });

  test('should create a new project successfully', async ({ page }) => {
    const projectName = `test-project-${Date.now()}`;
    
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('combobox', { name: 'CLI' }).selectOption('ClaudeCode');
    await page.getByRole('button', { name: 'Create' }).click();

    await expect(page.getByText('Project created successfully')).toBeVisible();
    
    await page.waitForTimeout(1000);
    
    await expect(page.getByText(projectName)).toBeVisible();
  });

  test('should allow selecting different CLI options', async ({ page }) => {
    const cliSelect = page.getByRole('combobox', { name: 'CLI' });
    
    await cliSelect.selectOption('Cursor CLI');
    await expect(cliSelect).toHaveValue('CursorCli');
    
    await cliSelect.selectOption('Codex');
    await expect(cliSelect).toHaveValue('Codex');
    
    await cliSelect.selectOption('Claude Code');
    await expect(cliSelect).toHaveValue('ClaudeCode');
  });

  test('should display project cards when projects exist', async ({ page }) => {
    const projectName = `test-project-${Date.now()}`;
    
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);

    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    await expect(projectCard).toBeVisible();
  });

  test('should allow renaming a project', async ({ page }) => {
    const projectName = `test-project-${Date.now()}`;
    const newName = `renamed-${projectName}`;
    
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);

    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    const renameInput = projectCard.locator('input[type="text"]');
    const renameButton = projectCard.getByRole('button', { name: 'Rename' });

    await renameInput.fill(newName);
    await renameButton.click();

    await expect(page.getByText('Project renamed successfully')).toBeVisible();
  });

  test('should show validation error when renaming project to empty name', async ({ page }) => {
    const projectName = `test-project-${Date.now()}`;
    
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);

    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    const renameInput = projectCard.locator('input[type="text"]');
    const renameButton = projectCard.getByRole('button', { name: 'Rename' });

    await renameInput.fill('');
    await renameButton.click();

    await expect(projectCard.getByText('Name is required')).toBeVisible();
  });

  test('should show delete confirmation dialog', async ({ page }) => {
    const projectName = `test-project-${Date.now()}`;
    
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);

    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    const deleteButton = projectCard.getByRole('button', { name: 'Delete' });

    await deleteButton.click();

    await expect(page.getByRole('dialog', { name: 'Delete Project' })).toBeVisible();
    await expect(page.getByText('Are you sure you want to delete')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Delete' })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Cancel' })).toBeVisible();
  });

  test('should cancel project deletion', async ({ page }) => {
    const projectName = `test-project-${Date.now()}`;
    
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);

    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    const deleteButton = projectCard.getByRole('button', { name: 'Delete' });

    await deleteButton.click();
    await page.getByRole('button', { name: 'Cancel' }).click();

    await expect(page.getByRole('dialog', { name: 'Delete Project' })).not.toBeVisible();
    await expect(projectCard).toBeVisible();
  });

  test('should delete a project successfully', async ({ page }) => {
    const projectName = `test-project-${Date.now()}`;
    
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);

    const projectCard = page.locator('.border').filter({ hasText: projectName }).first();
    const deleteButton = projectCard.getByRole('button', { name: 'Delete' });

    await deleteButton.click();
    await page.getByRole('button', { name: 'Delete' }).filter({ hasText: 'Delete' }).click();

    await expect(page.getByText('Project deleted successfully')).toBeVisible();
    
    await page.waitForTimeout(1000);
    await expect(page.getByText(projectName)).not.toBeVisible();
  });

  test('should filter projects by search', async ({ page }) => {
    const projectName1 = `alpha-project-${Date.now()}`;
    const projectName2 = `beta-project-${Date.now()}`;
    
    await page.getByLabel('Name').fill(projectName1);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test1');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(500);

    await page.getByLabel('Name').fill(projectName2);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test2');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);

    await page.getByPlaceholder('Search...').fill('alpha');
    
    await expect(page.getByText(projectName1)).toBeVisible();
    await expect(page.getByText(projectName2)).not.toBeVisible();

    await page.getByPlaceholder('Search...').fill('beta');
    
    await expect(page.getByText(projectName2)).toBeVisible();
    await expect(page.getByText(projectName1)).not.toBeVisible();
  });

  test('should show no matching projects state', async ({ page }) => {
    await page.getByPlaceholder('Search...').fill('nonexistent-project');
    
    await expect(page.getByText('No matching projects')).toBeVisible();
    await expect(page.getByText('Try adjusting your search terms.')).toBeVisible();
  });

  test('should refresh projects list', async ({ page }) => {
    const projectName = `test-project-${Date.now()}`;
    
    await page.getByLabel('Name').fill(projectName);
    await page.getByLabel('Root path (relative to server PROJECTS_ROOT)').fill('repos/test');
    await page.getByRole('button', { name: 'Create' }).click();

    await page.waitForTimeout(1000);
    await page.getByRole('button', { name: 'Refresh' }).click();
    
    await expect(page.getByText(projectName)).toBeVisible();
  });
});
