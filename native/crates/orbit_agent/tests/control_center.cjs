const {chromium} = require('playwright');
const assert = require('node:assert/strict');
const path = require('node:path');
const fs = require('node:fs');

async function verify() {
  const {url,code} = JSON.parse(fs.readFileSync(0,'utf8'));
  assert.match(url,/^http:\/\/127\.0\.0\.1:\d+\/$/);
  const browser = await chromium.launch({headless:true,executablePath:process.env.ORBIT_TEST_CHROMIUM});
  try {
    const page = await browser.newPage({viewport:{width:1320,height:900},serviceWorkers:'block'});
    page.setDefaultTimeout(7000);
    const errors = [];
    const key = 'synthetic-test-' + require('node:crypto').randomUUID();
    const exposures = [];
    const expected = new URL(url).origin;
    await page.route('**/*', route => {
      if (new URL(route.request().url()).origin !== expected) {
        errors.push('unexpected origin');
        return route.abort();
      }
      return route.continue();
    });
    page.on('pageerror',()=>errors.push('page exception'));
    page.on('console',msg=>{if(msg.text().includes(key)) exposures.push('console');});
    page.on('response',res=>res.text().then(body=>{if(body.includes(key)) exposures.push('response');}).catch(()=>{}));
    const button = name => page.getByRole('button',{name,exact:true});
    const text = value => page.getByText(value,{exact:false}).first().waitFor();
    const screenshot = async name => {
      const dir=process.env.ORBIT_BROWSER_EVIDENCE;
      assert(!((await page.content()).includes(key)));
      assert.equal(await page.locator('input[type=password]').evaluateAll(items=>items.some(el=>!!el.value)),false);
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=window.innerWidth),true);
      if (dir) {
        const file=path.join(dir,name+'.png');
        assert(!fs.existsSync(file));
        await page.screenshot({path:file,fullPage:true});
      }
    };
    await page.goto(url);
    const login=page.getByLabel('One-time code');
    await screenshot('unlock');
    await login.fill(code==='000000'?'111111':'000000');
    await login.press('Enter');
    await text('Invalid or expired');
    await login.fill(code);
    await login.press('Enter');
    await page.getByRole('heading',{name:'Providers'}).waitFor();
    const post = async (action,data,origin=expected) => (await page.request.post(url+'api/'+action,{data,headers:{Origin:origin}})).status();
    assert.equal(await post('session',{code}),401);
    assert.equal(await post('provider/save',{}),401);
    assert.equal(await post('provider/save',{},'https://example.invalid'),403);
    assert.equal(await post('session',{code:'x'.repeat(16384)}),413);
    assert.equal((await page.request.get(url+'api/state')).status(),401);
    const card = page.getByRole('article').filter({has:page.getByRole('heading',{name:'Groq',exact:true})});
    const click = name=>card.getByRole('button',{name,exact:true}).click();
    const confirm = name=>page.getByRole('dialog').getByRole('button',{name,exact:true}).click();
    const field = page.getByLabel('API key',{exact:true});
    await click('Configure');
    assert.equal(await field.getAttribute('type'),'password');
    await field.fill('invalid key');
    await confirm('Save key');
    await text('Invalid API key');
    await click('Configure');
    await field.fill(key);
    await confirm('Save key');
    await text('key saved locally');
    await click('Update');
    assert.equal(await field.inputValue(),'');
    await field.fill(key+'-second');
    await confirm('Update key');
    await text('key saved locally');
    await click('Test and discover');
    await confirm('Test and discover');
    await text('fixture/groq-model');
    await screenshot('discovery');
    await button('Use in session').click();
    await text('preference groq:offline-fixture');
    await screenshot('providers');
    await page.getByRole('searchbox').fill('zzz');
    await text('No models match');
    await page.getByRole('searchbox').fill('');
    await page.getByLabel('Verified free only').check();
    await text('No models match');
    await page.getByLabel('Verified free only').uncheck();
    await page.setViewportSize({width:360,height:760});
    await screenshot('compact');
    await click('Remove');
    await page.keyboard.press('Escape');
    await click('Remove');
    await confirm('Remove key');
    await text('key removed');
    await button('Clear preference').click();
    await text('preference automatic');
    await button('Lock').click();
    await text('Locked.');
    assert.equal((await page.context().cookies()).some(c=>c.name==='orbit_session'),false);
    assert.equal(exposures.length,0);
    assert.deepEqual(errors,[]);
    console.log('Playwright control center passed, synthetic vault and model catalog, 1320px and 360px');
  } finally {
    await browser.close();
  }
}
verify().catch(error=>{
  console.error(error.name, error.stack?.split('\n').filter(line=>line.includes('control_center.cjs')).slice(-2));
  process.exitCode=1;
});
