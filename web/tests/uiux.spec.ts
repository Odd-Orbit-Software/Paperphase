import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';

test.beforeEach(async ({ request }) => {
  const current = await (await request.get('/api/state')).json();
  const layout = JSON.parse(readFileSync('../examples/simulator/layout.json', 'utf8'));
  layout.components = layout.components.slice(0, 3);
  expect((await request.put('/api/layout', {data: {base_revision:current.revision,layout,refresh_settings:{quiet_hours:null}}})).ok()).toBeTruthy();
  await expect.poll(async () => (await (await request.get('/api/state')).json()).phase).toBe('idle');
});

test('content editing preserves flow and keyboard focus through selection, properties and polling', async ({page,request}) => {
  await page.goto('/');
  await page.getByRole('button',{name:'Edit layout',exact:true}).click();
  const heading = page.locator('#component-list [data-component="header"]');
  await expect(heading).toHaveAccessibleName('Select Paperphase');
  await heading.focus(); await page.keyboard.press('Enter');
  await expect(heading).toBeFocused();
  await expect(page.getByRole('tab',{name:'Content',exact:true})).toHaveAttribute('aria-selected','true');
  await page.getByLabel('Text',{exact:true}).first().fill('A calmer morning');
  await expect(page.getByLabel('Text',{exact:true}).first()).toBeFocused();
  await expect(page.getByLabel('Text',{exact:true}).first()).toHaveValue('A calmer morning');
  await page.getByRole('tab',{name:'Position',exact:true}).click();
  await page.getByLabel('X',{exact:true}).fill('24');
  await page.getByLabel('X',{exact:true}).press('Tab');
  await expect(page.getByLabel('Y',{exact:true})).toBeFocused();
  await page.getByRole('tab',{name:'Style',exact:true}).click();
  await page.getByLabel('Font size (px)',{exact:true}).first().fill('27');
  await page.getByLabel('Font size (px)',{exact:true}).first().press('Tab');
  const weight = page.getByLabel('Font weight',{exact:true}).first();
  await expect(weight).toBeFocused();
  await expect(weight).toHaveValue('bold');
  await weight.selectOption('regular');
  await weight.press('Tab');
  await expect(page.getByLabel('Alignment',{exact:true}).first()).toBeFocused();
  const overlay = page.locator('.component-box[data-component="header"]');
  await overlay.focus(); await page.keyboard.press('ArrowRight');
  await expect(overlay).toBeFocused();
  await page.getByRole('button',{name:'Data sources',exact:true}).click();
  const source = page.getByRole('button',{name:'Configure Bench sensor',exact:true});
  await source.focus();
  await expect.poll(async () => { await page.waitForTimeout(1200); return source.evaluate(el => el === document.activeElement); }).toBe(true);
  await page.getByRole('button',{name:'Back to display',exact:true}).click();
  await page.getByRole('button',{name:'Save to display',exact:true}).click();
  await expect(page.getByRole('button',{name:'Edit layout',exact:true})).toBeVisible();
  const state = await (await request.get('/api/state')).json();
  expect(state.layout.components.find((c:{id:string})=>c.id==='header').blocks[0].font_weight).toBe('regular');
  expect(state.layout.components.find((c:{id:string})=>c.id==='header').content_layout ?? 'flow').toBe('flow');
});

test('optional metadata failure retains the display and retry restores editing options', async ({page}) => {
  await page.route('**/api/icon-packs', route=>route.fulfill({status:503,contentType:'application/json',body:'{"error":"Unavailable"}'}));
  await page.goto('/');
  await expect(page.locator('#frame')).toHaveJSProperty('naturalWidth',800);
  await expect(page.getByRole('button',{name:'Edit layout',exact:true})).toBeEnabled();
  await expect(page.locator('#metadata-warning')).toContainText('Your display is available');
  await page.unroute('**/api/icon-packs');
  await page.getByRole('button',{name:'Retry options',exact:true}).click();
  await expect(page.locator('#metadata-warning')).toBeHidden();
});

test('startup failure has a usable retry without a broken preview', async ({page}) => {
  await page.route('**/api/state', route=>route.fulfill({status:503,contentType:'application/json',body:'{"error":"Fixture service unavailable"}'}));
  await page.goto('/');
  await expect(page.getByRole('heading',{name:'Cannot connect to Paperphase'})).toBeVisible();
  await expect(page.locator('#display-workspace')).toBeHidden();
  await page.unroute('**/api/state');
  await page.getByRole('button',{name:'Retry connection',exact:true}).click();
  await expect(page.locator('#frame')).toHaveJSProperty('naturalWidth',800);
  await expect(page.locator('#loading-state')).toBeHidden();
});

test('saved connection deletion requires explicit confirmation and cancel keeps the form', async ({page,request}) => {
  let deletes = 0;
  await page.route('**/api/connections/temperature.browser', async route=>{
    if (route.request().method()==='DELETE') { deletes++; await route.fulfill({status:409,contentType:'application/json',body:'{"error":"Fixture keeps this connection"}'}); }
    else await route.continue();
  });
  await page.goto('/'); await page.getByRole('button',{name:'Data sources',exact:true}).click();
  await page.getByRole('button',{name:'Configure Bench sensor',exact:true}).click();
  await page.getByRole('button',{name:'Delete connection',exact:true}).click();
  await expect(page.getByRole('dialog',{name:'Delete Bench sensor?'})).toBeVisible();
  await page.getByRole('button',{name:'Cancel',exact:true}).click();
  expect(deletes).toBe(0);
  await expect(page.getByLabel('Location label',{exact:true})).toHaveValue('Workshop');
  await page.getByRole('button',{name:'Delete connection',exact:true}).click();
  await page.locator('#confirm-accept').click();
  await expect.poll(()=>deletes).toBe(1);
  await expect(page.locator('#connections-notice')).toContainText('Fixture keeps this connection');
  expect((await (await request.get('/api/connections')).json()).connections.some((c:{id:string})=>c.id==='temperature.browser')).toBe(true);
});

test('Google connection precedes calendar creation and disconnect has a confirmation boundary', async ({page}) => {
  await page.route('**/api/google',route=>route.fulfill({json:{configured:false,client_id:null,client_secret_present:false,redirect_uri:'https://auth.paperphase.oddorbit.software/oauth/google/callback',accounts:[]}}));
  await page.goto('/'); await page.getByRole('button',{name:'Data sources',exact:true}).click();
  await page.getByRole('button',{name:'Add data source',exact:true}).click();
  await page.getByRole('button',{name:/^Google Calendar/}).click();
  await expect(page.locator('#google-panel')).toBeVisible();
  await expect(page.locator('#google-panel')).toContainText('read-only access');
  await expect(page.locator('#google-setup')).not.toHaveAttribute('open');
  await expect(page.locator('#connection-form')).toHaveCount(0);
  await expect(page.getByRole('button',{name:'Connect with Google',exact:true})).toBeEnabled();
  await page.unroute('**/api/google');
  await page.route('**/api/google',route=>route.fulfill({json:{configured:true,client_id:'fixture.apps.googleusercontent.com',client_secret_present:true,redirect_uri:'https://auth.paperphase.oddorbit.software/oauth/google/callback',accounts:[{id:'fixture',label:'Personal',requires_reauth:false,calendars:[{id:'primary',label:'Primary',primary:true}]}]}}));
  await page.getByRole('button',{name:'Back to display',exact:true}).click();
  await page.getByRole('button',{name:'Data sources',exact:true}).click();
  await page.getByRole('button',{name:'Google accounts',exact:true}).click();
  await expect(page.getByLabel('Google OAuth client secret',{exact:true})).toBeHidden();
  await page.getByRole('button',{name:'Disconnect Personal',exact:true}).click();
  await expect(page.getByRole('dialog',{name:'Disconnect Personal?'})).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button',{name:'Choose a calendar from Personal',exact:true})).toBeVisible();
});

test('branding is served locally and surrounding controls reflow at narrow effective desktop widths', async ({page,request}) => {
  for (const path of ['/brand/odd-orbit.png','/brand/orbi.png']) {
    const response = await request.get(path); expect(response.ok()).toBeTruthy(); expect(response.headers()['content-type']).toBe('image/png');
  }
  await page.goto('/');
  await expect(page.locator('.page-footer')).toContainText('Developed by Odd Orbit Software');
  await page.getByRole('button',{name:'About',exact:true}).click();
  await expect(page.locator('.orbi-portrait')).toBeVisible();
  await expect(page.locator('.orbi-portrait')).toHaveJSProperty('complete',true);
  await page.getByRole('button',{name:'Back to display',exact:true}).click();
  await page.setViewportSize({width:720,height:900});
  await page.getByRole('button',{name:'Edit layout',exact:true}).click();
  await page.locator('#component-list [data-component="header"]').click();
  await expect(page.getByLabel('Text',{exact:true}).first()).toBeVisible();
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBe(720);
  await page.getByRole('button',{name:'Device',exact:true}).click();
  await expect(page.getByRole('checkbox',{name:'Enable quiet hours'})).toBeVisible();
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBe(720);
});

test('Device Discard identifies hidden layout edits and Cancel retains both drafts', async ({page}) => {
  await page.goto('/');
  await page.getByRole('button',{name:'Edit layout',exact:true}).click();
  await page.locator('#component-list [data-component="header"]').click();
  await page.getByLabel('Text',{exact:true}).first().fill('Keep this title');
  await page.getByRole('button',{name:'Device',exact:true}).click();
  const quiet = page.getByRole('checkbox',{name:'Enable quiet hours'});
  await quiet.check();
  await page.getByRole('button',{name:'Discard',exact:true}).click();
  const dialog = page.getByRole('dialog',{name:'Discard workspace changes?'});
  await dialog.getByRole('button',{name:'Cancel'}).click();
  await expect(quiet).toBeChecked();
  await page.locator('#display-open').click();
  await page.locator('#component-list [data-component="header"]').click();
  await expect(page.getByLabel('Text',{exact:true}).first()).toHaveValue('Keep this title');
  await page.getByRole('button',{name:'Discard',exact:true}).click();
  await dialog.getByRole('button',{name:'Discard changes'}).click();
  await expect(page.getByRole('button',{name:'Edit layout',exact:true})).toBeVisible();
});

test('the picker owns keyboard input until the canvas regains focus', async ({page}) => {
  await page.goto('/');
  await page.getByRole('button',{name:'Edit layout',exact:true}).click();
  const title = page.locator('#component-list [data-component="header"]');
  await title.click();
  await page.locator('#add-open').click();
  await page.keyboard.press('Delete');
  await page.keyboard.press('Backspace');
  await expect(title).toBeVisible();
  await page.keyboard.press('Escape');
  await title.focus();
  await page.keyboard.press('Delete');
  await expect(title).toHaveCount(0);
  await page.getByRole('button',{name:'Undo',exact:true}).click();
  await expect(title).toBeVisible();
});

test('zoom keeps all four edges reachable', async ({page}) => {
  await page.goto('/');
  const viewport = page.locator('#viewport');
  for (let i=0;i<8;i++) await page.getByRole('button',{name:'Zoom in'}).click();
  const edges = await viewport.evaluate(el => {
    const board = document.querySelector('#board-wrap')!;
    el.scrollTo(0,0);
    const first = board.getBoundingClientRect();
    const box = el.getBoundingClientRect();
    el.scrollTo(el.scrollWidth,el.scrollHeight);
    const last = board.getBoundingClientRect();
    return [first.left-box.left,first.top-box.top,box.right-last.right,box.bottom-last.bottom];
  });
  for (const margin of edges) expect(margin).toBeGreaterThanOrEqual(-1);
});

test('a phone swipe over the displayed frame scrolls the page', async ({page}) => {
  await page.setViewportSize({width:390,height:844});
  await page.goto('/');
  await expect(page.locator('#frame')).toBeVisible();
  await page.locator('#frame').scrollIntoViewIfNeeded();
  const frame = await page.locator('#frame').boundingBox();
  const x = frame!.x + frame!.width/2, y = frame!.y + frame!.height/2;
  const before = await page.evaluate(()=>window.scrollY);
  const roomBelow = await page.evaluate(() => document.documentElement.scrollHeight - innerHeight - scrollY);
  const direction = roomBelow >= 100 ? -1 : 1;
  if (direction === 1) expect(before).toBeGreaterThan(50);
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Emulation.setTouchEmulationEnabled', {enabled:true});
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x,y}]});
  for(let offset=16;offset<=112;offset+=16) await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x,y:y+direction*offset}]});
  await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
  await expect.poll(async () => (before - await page.evaluate(()=>window.scrollY)) * direction).toBeGreaterThan(10);
});

test('a narrow editor identifies disconnection and preserves its draft on reconnect', async ({page}) => {
  await page.setViewportSize({width:720,height:900});
  await page.goto('/');
  await page.getByRole('button',{name:'Edit layout',exact:true}).click();
  await page.locator('#component-list [data-component="header"]').click();
  await page.getByLabel('Text',{exact:true}).first().fill('Keep this draft');
  await page.route('**/api/state',r=>r.abort());
  await expect(page.locator('#connection-status')).toBeVisible();
  await expect(page.getByRole('button',{name:'Save to display'})).toBeDisabled();
  await page.unroute('**/api/state');
  await expect(page.locator('#connection-status')).toBeHidden();
  await expect(page.getByLabel('Text',{exact:true}).first()).toHaveValue('Keep this draft');
});

test('retry restores the open source list', async ({page}) => {
  await page.route('**/api/connectors',r=>r.abort());
  await page.goto('/');
  await page.getByRole('button',{name:'Data sources',exact:true}).click();
  const bench = page.getByRole('button',{name:'Configure Bench sensor'});
  await expect(bench).toBeDisabled();
  await page.unroute('**/api/connectors');
  await page.getByRole('button',{name:'Retry options'}).click();
  await expect(bench).toBeEnabled();
});

test('pristine source forms allow switching and restore focus on discard', async ({page}) => {
  await page.goto('/');
  await page.getByRole('button',{name:'Data sources',exact:true}).click();
  const bench = page.getByRole('button',{name:'Configure Bench sensor'});
  await bench.click();
  const field = page.getByLabel('Connection name',{exact:true});
  await expect(field).toBeFocused();
  const weather = page.getByRole('button',{name:'Configure Dublin forecast'});
  await weather.click();
  await expect(field).toHaveValue('Dublin forecast');
  await field.fill('Unsaved forecast');
  await expect(bench).toBeDisabled();
  await page.getByRole('button',{name:'Discard form'}).click();
  await expect(weather).toBeFocused();
});

test('checking Device keeps On display selected until a setting changes', async ({page}) => {
  await page.goto('/');
  await page.getByRole('button',{name:'Device',exact:true}).click();
  await page.getByRole('button',{name:'Updates',exact:true}).click();
  await page.getByRole('button',{name:'Display',exact:true}).click();
  await expect(page.getByRole('button',{name:'On display'})).toHaveAttribute('aria-pressed','true');
  await expect(page.getByRole('button',{name:'Edit layout'})).toBeVisible();
  await page.getByRole('button',{name:'Device',exact:true}).click();
  await page.getByRole('button',{name:'Display settings',exact:true}).click();
  await page.locator('#device-settings-body details summary').first().click();
  await page.getByRole('checkbox',{name:'Enable quiet hours'}).check();
  await expect(page.getByRole('button',{name:'Save to display'})).toBeEnabled();
});

test('readable displayed values stay with the acknowledged frame during a draft', async ({page,request}) => {
  await page.goto('/');
  await page.getByText('Read displayed text',{exact:true}).click();
  const text = page.locator('#frame-text');
  await expect(text).toContainText('Dinner with friends');
  await page.getByRole('button',{name:'Edit layout',exact:true}).click();
  await page.locator('#component-list [data-component="header"]').click();
  await page.getByLabel('Text',{exact:true}).first().fill('New draft title');
  await page.getByRole('button',{name:'On display'}).click();
  await expect(text).toBeVisible();
  await expect(text).not.toContainText('New draft title');
  expect((await (await request.get('/api/display-text')).json()).text).toContain('Dinner with friends');
});

test('full recovery guide fits a phone and offers real headings and copyable commands', async ({page}) => {
  await page.setViewportSize({width:390,height:844});
  const response = await page.goto('/help/updates-guide');
  expect(response?.headers()['content-type']).toContain('text/html');
  await expect(page.getByRole('heading',{name:'SSH status and recovery'})).toBeVisible();
  expect(await page.locator('pre code').count()).toBeGreaterThan(0);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBe(390);
});

test('Google status can be retried from the accounts view', async ({page}) => {
  await page.route('**/api/google',r=>r.abort());
  await page.goto('/');
  await page.getByRole('button',{name:'Data sources',exact:true}).click();
  await page.getByRole('button',{name:'Google accounts',exact:true}).click();
  const retry=page.getByRole('button',{name:'Retry Google accounts'});
  await expect(retry).toBeVisible();
  await page.unroute('**/api/google');
  await retry.click();
  await expect(retry).toHaveCount(0);
  await expect(page.getByRole('heading',{name:'Google accounts',exact:true})).toBeFocused();
});

test('design and plugin pickers return keyboard focus to their openers', async ({page}) => {
  await page.route('**/api/plugins', route => route.fulfill({json: {managed: true, supported: true, plugins: []}}));
  await page.route('**/api/plugins/catalog', route => route.fulfill({json: {plugins: []}}));
  await page.goto('/');
  const designs = page.getByRole('button', {name:'Component designs', exact:true});
  await designs.focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('heading', {name:'Component designs', exact:true})).toBeFocused();
  await page.getByRole('button', {name:'Back to display', exact:true}).press('Enter');
  await expect(designs).toBeFocused();
  await page.getByRole('button', {name:'Device', exact:true}).click();
  await page.getByRole('button', {name:'Plugins', exact:true}).click();
  const add = page.getByRole('button', {name:'Add plugin', exact:true});
  await add.press('Enter');
  await expect(page.getByLabel('GitHub repository')).toBeFocused();
  await page.getByRole('button', {name:'Installed plugins', exact:true}).press('Enter');
  await expect(add).toBeFocused();
});
