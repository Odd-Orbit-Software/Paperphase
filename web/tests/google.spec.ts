import {test,expect} from '@playwright/test';
const redirect='https://auth.paperphase.oddorbit.software/oauth/google/callback';
const fixture={web:{client_id:'import-fixture.apps.googleusercontent.com',client_secret:'fixture-import-secret',redirect_uris:[redirect]}};
const empty={configured:false,client_id:null,client_secret_present:false,redirect_uri:redirect,accounts:[]};
async function accounts(page:import('@playwright/test').Page) {
  await page.goto('/');await page.getByRole('button',{name:'Data sources',exact:true}).click();await page.getByRole('button',{name:'Google accounts',exact:true}).click();
}

test('shared connection needs no client or account name and recovers from a service outage',async({page})=>{
  await page.route('**/api/google',route=>route.fulfill({json:empty}));
  let submitted:unknown;
  await page.route('**/api/google/begin',async route=>{submitted=route.request().postDataJSON();await route.fulfill({status:503,json:{error:'Google connection service is unavailable; try again later'}});});
  await accounts(page);
  await expect(page.getByLabel('Account name (optional)',{exact:true})).not.toHaveAttribute('required');
  await expect(page.getByLabel('Google OAuth client secret',{exact:true})).toBeHidden();
  await page.getByRole('button',{name:'Connect with Google',exact:true}).click();
  await expect(page.locator('#connections-notice')).toContainText('unavailable');
  expect(submitted).toEqual({label:'',mode:'shared'});
  await expect(page.getByRole('button',{name:'Connect with Google',exact:true})).toBeEnabled();
  await expect(page.getByRole('link',{name:'How your Google data is used'})).toHaveAttribute('href','https://auth.paperphase.oddorbit.software/privacy');
});

test('client JSON preview is private and requires an explicit save',async({page,request})=>{
  const before=await(await request.get('/api/google')).json();
  await accounts(page);await page.locator('#google-setup summary').click();
  await page.getByLabel('Import Google client JSON',{exact:true}).setInputFiles({name:'web-client.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(fixture))});
  await expect(page.locator('.google-config')).toContainText('Nothing has been saved yet');
  await expect(page.getByLabel('Google OAuth client ID',{exact:true})).toHaveValue(fixture.web.client_id);
  await expect(page.getByLabel('Google OAuth client secret',{exact:true})).toHaveValue('');
  await expect(page.getByLabel('Google OAuth client secret',{exact:true})).toBeDisabled();
  expect((await(await request.get('/api/google')).json()).client_id).toEqual(before.client_id);
  expect(await page.locator('body').innerText()).not.toContain(fixture.web.client_secret);
  await page.getByRole('button',{name:'Save Google setup',exact:true}).click();
  await expect(page.locator('#connections-notice')).toContainText('Google setup saved');
  const status=await(await request.get('/api/google')).json();expect(status.client_id).toBe(fixture.web.client_id);expect(JSON.stringify(status)).not.toContain(fixture.web.client_secret);
  await expect(page.getByRole('button',{name:'Connect using my client',exact:true})).toBeVisible();
  expect(await page.evaluate(()=>JSON.stringify({local:{...localStorage},session:{...sessionStorage}}))).not.toContain(fixture.web.client_secret);
  const rejected=await request.post('/api/google/config/import',{data:{client_json:{installed:fixture.web},save:true}});expect(rejected.status()).toBe(422);
  expect(await rejected.text()).not.toContain(fixture.web.client_secret);
  expect((await(await request.get('/api/google')).json()).client_id).toBe(fixture.web.client_id);
});

test('reconnect targets the selected account and callback chooses the newly connected account',async({page})=>{
  const first={id:'google.first',label:'Personal',requires_reauth:false,calendars:[{id:'personal@example.org',label:'Personal',primary:true}]};
  const second={id:'google.second',label:'Work',requires_reauth:true,calendars:[{id:'work@example.org',label:'Work',primary:true}]};
  await page.route('**/api/google',route=>route.fulfill({json:{...empty,accounts:[first,second],last_connected_account_id:second.id}}));
  let submitted:unknown;
  await page.route('**/api/google/begin',async route=>{submitted=route.request().postDataJSON();await route.fulfill({status:503,json:{error:'Fixture keeps the browser here'}});});
  await accounts(page);await expect(page.getByRole('button',{name:'Choose a calendar from Work',exact:true})).toBeDisabled();
  await page.getByRole('button',{name:'Reconnect Work',exact:true}).click();await expect(page.locator('#connections-notice')).toContainText('Fixture');
  expect(submitted).toEqual({label:'Work',mode:'shared',account_id:second.id});
  await page.evaluate(()=>sessionStorage.setItem('paperphase.pending-source','calendar.google'));
  await page.goto('/?google=connected');
  await expect(page.locator('#connection-form')).toBeVisible();
  await expect(page.locator('#connection-properties select').filter({has:page.locator('option[value="google.second"]')})).toHaveValue(second.id);
  await expect(page.locator('#connections-notice')).toContainText('Choose a calendar');
});
