import {expect, type Page, test} from '@playwright/test';

const repository = 'Odd-Orbit-Software/Paperphase';
async function plugins(page: Page) {
  await page.goto('/');
  await page.getByRole('button', {name: 'Device', exact: true}).click();
  await page.getByRole('button', {name: 'Plugins', exact: true}).click();
}
test('reviews an external plugin and requires its publisher fingerprint', async ({page}) => {
  const fingerprint = 'a'.repeat(64);
  let installed: unknown;
  await page.route('**/api/plugins', r => r.fulfill({json: {managed: true, supported: true, plugins: []}}));
  await page.route('**/api/plugins/catalog', r => {
    const repo = r.request().postDataJSON().repository;
    return r.fulfill({
      json: {
        plugins: repo === repository ? [] : [{
          id: 'sample.clock',
          name: 'Sample clock',
          description: 'Read the clock',
          repository: repo,
          access: 'Works offline',
          tag: 'plugin-sample.clock-v1.2.0',
          installed: false,
          official: false,
          fingerprint,
          review: 'reviewed-release'
        }]
      }
    });
  });
  await page.route('**/api/plugins/install', r => {
    installed = r.request().postDataJSON();
    return r.fulfill({json: {}});
  });
  await plugins(page);
  await page.getByRole('button', {name: 'Add plugin', exact: true}).click();
  await page.getByLabel('GitHub repository').fill('other/plugins');
  await page.getByRole('button', {name: 'Check repository'}).click();
  const install = page.getByRole('button', {name: 'Install', exact: true});
  await expect(page.getByText('Works offline')).toBeVisible();
  await expect(install).toBeDisabled();
  const key = page.getByLabel('Enter the fingerprint obtained separately from the publisher');
  await key.fill('b'.repeat(64));
  await expect(key).toHaveAttribute('aria-invalid','true');
  await expect(page.getByText('Fingerprint does not match', {exact:false})).toBeVisible();
  await expect(install).toBeDisabled();
  await key.fill(fingerprint);
  await install.click();
  await page.getByRole('dialog').getByRole('button', {name: 'Install', exact: true}).click();
  await expect.poll(() => installed).toEqual({review: 'reviewed-release', fingerprint});
  await expect(page.getByRole('heading', {name: 'Software updates'})).toBeVisible();
});
test('uninstall lists affected items and cancellation leaves the plugin installed', async ({page}) => {
  let removed = '';
  await page.route('**/api/plugins', r => r.fulfill({
    json: {
      managed: true,
      supported: true,
      plugins: [{
        id: 'qr.code',
        name: 'QR code',
        repository,
        installed: true,
        version: '0.1.0',
        sources: ['Menu link'],
        components: ['Scan me'],
        designs: ['Counter sign']
      }]
    }
  }));
  await page.route('**/api/plugins/uninstall', r => {
    removed = r.request().postDataJSON().target;
    return r.fulfill({json: {}});
  });
  await plugins(page);
  const uninstall = page.getByRole('button', {name: 'Uninstall', exact: true});
  await uninstall.click();
  const dialog = page.getByRole('dialog');
  await expect(dialog).toContainText('Menu link');
  await expect(dialog).toContainText('Scan me');
  await expect(dialog).toContainText('Counter sign');
  await dialog.getByRole('button', {name: 'Cancel', exact: true}).click();
  expect(removed).toBe('');
  await uninstall.click();
  await dialog.getByRole('button', {name: 'Uninstall', exact: true}).click();
  await expect.poll(() => removed).toBe('qr.code');
});
test('an older supervisor links its upgrade instructions', async ({page}) => {
  await page.route('**/api/plugins', r => r.fulfill({json: {managed: true, supported: false, plugins: []}}));
  await plugins(page);
  await expect(page.getByText('Upgrade the update supervisor on this Pi to install or uninstall plugins.'))
      .toBeVisible();
  await expect(page.getByRole('link', {
    name: 'Supervisor setup and upgrade instructions'
  })).toHaveAttribute('href', '/help/updates');
});

test('a failed release lookup and an empty channel keep distinct catalog states', async ({page}) => {
  await page.route('**/api/plugins', r => r.fulfill({json: {managed: true, supported: true, plugins: []}}));
  const pluginsOnChannel = [
    {name: 'Clock', tag: 'v1.0.0'},
    {name: 'Weather', lookup_error: 'Package metadata unavailable'},
    {name: 'Transit'}
  ].map(p => ({id: p.name, official: true, repository, access: 'Works offline', ...p}));
  await page.route('**/api/plugins/catalog', r => r.fulfill({json: {plugins: pluginsOnChannel}}));
  await plugins(page);
  await page.getByRole('button', {name: 'Add plugin', exact: true}).click();
  const row = (name: string) => page.locator('.plugin-row').filter({has: page.getByRole('heading', {name, exact:true})});
  await expect(row('Clock').getByRole('button', {name:'Install'})).toBeEnabled();
  await expect(row('Weather')).toContainText('Package metadata unavailable');
  await expect(row('Weather').getByRole('button', {name:'Install'})).toBeDisabled();
  await expect(row('Transit')).toContainText('No release on this channel');
});
