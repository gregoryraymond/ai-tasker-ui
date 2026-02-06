# Playwright Tests

This directory contains end-to-end tests for the AI Tasker UI using Playwright.

## Test Suites

### `dashboard.spec.ts`
Tests for the main dashboard page including:
- Project creation, listing, renaming, and deletion
- Form validation
- Search and filtering
- Project card interactions

### `planning-board.spec.ts`
Tests for the planning board page including:
- Navigation to planning board
- Hierarchical and graph view switching
- Label visibility toggling
- Node selection and detail panel
- Export functionality

### `navigation.spec.ts`
Tests for application routing including:
- Page navigation between routes
- Browser back/forward button handling
- URL structure
- 404 page handling

## Running Tests

### Run all tests
```bash
npm test
```

### Run tests in UI mode
```bash
npm run test:ui
```

### Run tests in headed mode (visible browser)
```bash
npm run test:headed
```

### Debug tests
```bash
npm run test:debug
```

### View test report
```bash
npm run test:report
```

## Test Configuration

The tests are configured in `playwright.config.ts`:
- Base URL: `http://localhost:8080`
- Automatically starts the Dioxus dev server
- Runs tests on Chromium, Firefox, and WebKit
- Retries failed tests in CI
- Generates HTML reports

## Writing New Tests

1. Create a new `.spec.ts` file in the `tests/` directory
2. Import Playwright test functions: `import { test, expect } from '@playwright/test';`
3. Use `test.describe()` to group related tests
4. Use `test.beforeEach()` for setup
5. Use `expect()` for assertions

Example:
```typescript
import { test, expect } from '@playwright/test';

test.describe('My Feature', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/');
  });

  test('should do something', async ({ page }) => {
    await expect(page.getByText('Hello')).toBeVisible();
  });
});
```

## Best Practices

- Use `getByRole()`, `getByText()`, `getByLabel()` for locating elements
- Wait for async operations with `page.waitForTimeout()` or explicit waits
- Use unique test data (e.g., `test-project-${Date.now()}`) to avoid conflicts
- Group related tests with `test.describe()`
- Keep tests independent and isolated
- Use `beforeEach` for common setup
