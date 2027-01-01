const {chromium}=require('playwright');
const assert=require('node:assert/strict');
const {spawn,spawnSync}=require('node:child_process');
const {once}=require('node:events');
const python=[process.env.PYTHON,'python3','python'].find(cmd=>cmd && spawnSync(cmd,['--version']).status===0);
assert.ok(python,'Python 3 is required to serve the site');
(async()=>{
 // Let the OS reserve a free port. Announce it only once the socket is listening.
 const server=spawn(python,['-u','-c',[
   'from http.server import ThreadingHTTPServer, SimpleHTTPRequestHandler',
   'server = ThreadingHTTPServer(("127.0.0.1", 0), SimpleHTTPRequestHandler)',
   'print(server.server_port)',
   'server.serve_forever()',
 ].join('\n')],{cwd:'dist/public',stdio:['ignore','pipe','ignore']});
 let browser;
 try{
 const [port]=await Promise.race([
   once(server.stdout,'data',{signal:AbortSignal.timeout(10000)}),
   once(server,'exit').then(([code])=>{throw Error('Site server exited: '+code)}),
 ]);
 assert.match(String(port).trim(),/^\d+$/);
 const base='http://127.0.0.1:'+String(port).trim()+'/';
 browser=await chromium.launch({channel:'chrome'});
 // An interrupted atlas request must leave the illustrated poster in place.
 const recovery=await browser.newPage({reducedMotion:'no-preference'});
 let attempts=0;
 await recovery.route('**/rig.webp',route=>++attempts===1?route.abort():route.continue());
 const failed=recovery.waitForEvent('requestfailed',req=>req.url().endsWith('/rig.webp'));
 await recovery.goto(base);
 await failed;
 await recovery.waitForFunction(()=>document.querySelector('.hero-art').naturalWidth>0);
 assert.match(await recovery.getAttribute('.hero-art','src'),/roof\.webp$/);
 await recovery.evaluate(()=>window.dispatchEvent(new Event('online')));
 await recovery.waitForSelector('.hero img[src$="roofbg.webp"]');
 assert.equal(attempts,2);
 // Simulate a layout that collapses while the sprite sheet decodes.
 await recovery.addInitScript(()=>{
   const width=Object.getOwnPropertyDescriptor(Element.prototype,'clientWidth').get;
   Object.defineProperty(HTMLCanvasElement.prototype,'clientWidth',{get(){
     if(this.classList.contains('sky') && !window.measured){
       window.measured=true;
       this.style.width='0px';
       return 0;
     }
     return width.call(this);
   }});
 });
 await recovery.reload();
 await recovery.waitForFunction(()=>window.measured);
 assert.match(await recovery.getAttribute('.hero-art','src'),/roof\.webp$/);
 await recovery.locator('.hero canvas').evaluate(el=>el.style.removeProperty('width'));
 await recovery.waitForSelector('.hero img[src$="roofbg.webp"]');
 await recovery.close();
 const page=await browser.newPage({viewport:{width:960,height:720}});
 const errors=[];
 page.on('pageerror',err=>errors.push(err.message));
 page.on('requestfailed',req=>errors.push(req.url()));
 await page.goto(base);
 await page.waitForSelector('section a');
 // Check the moving characters themselves, away from stars and embers.
 await page.waitForSelector('.hero img[src$="roofbg.webp"]');
 const actorFrames = async () => page.locator('.hero canvas').evaluate(el=>{
   const g=el.getContext('2d');
   return [[1010,395],[1250,430],[1470,680]].map(([x,y])=>{
     const region=g.getImageData(Math.round(x*el.width/1672),Math.round(y*el.height/941),36,36);
     return region.data.reduce((sum,v)=>sum+v,0);
   });
 });
 const first=await actorFrames();
 await page.waitForTimeout(420);
 const next=await actorFrames();
 first.forEach((value,i)=>assert.notEqual(value,next[i]));
 await page.click('#motion');
 const paused=await actorFrames();
 await page.waitForTimeout(150);
 assert.deepEqual(paused,await actorFrames());
 await page.click('#motion');
 await page.locator('.outro').scrollIntoViewIfNeeded();
 await page.waitForSelector('.outro img[src$="roof2bg.webp"]');
 await page.click('#motion-outro');
 await page.waitForSelector('body.still');
 assert.equal(await page.textContent('#motion'),await page.textContent('#motion-outro'));
 await page.click('#motion-outro');
 assert.equal(await page.locator('section a').count(),29);
 await page.click('.gallery a:nth-child(2)');
 await page.waitForFunction(()=>document.querySelector('#scene').naturalWidth===1280 && document.querySelector('#scene').complete);
 assert.match(await page.locator('#full').getAttribute('href'),/entrance.png$/);
 assert.equal(await page.locator('.gallery [aria-current]').count(),1);
 await page.evaluate(()=>Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async value=>{window.lastCopy=value}}}));
 await page.locator('#copy-install').click();
 await page.waitForSelector('.hero[data-cheering]');
 await page.waitForSelector('.hero[data-cheering]',{state:'detached'});
 await page.evaluate(()=>Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async()=>{throw Error('denied')}}}));
 await page.click('#copy-install');
 await page.waitForSelector('#copy-install[data-failed]');
 assert.equal(await page.locator('[data-cheering]').count(),0);
 await page.evaluate(()=>Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async value=>{window.lastCopy=value}}}));
 assert.match(await page.evaluate(()=>window.lastCopy), /npx skills add sebakine\/2d-gamedev-architect-skill/);
 await page.locator('.snippet button').first().click();
 assert.match(await page.evaluate(()=>window.lastCopy), /Use GDA \/debug/);
 assert.equal(await page.locator('[data-cheering]').count(),0);
 for (const [index,engine] of ['Godot 4','Unity','Phaser'].entries()){
   const open=page.locator('.design').nth(index);
   await open.focus();
   await page.keyboard.press('Enter');
   assert.equal(await page.inputValue('#engine-choice'),engine);
   assert.equal(await page.inputValue('#device-choice'),'desktop');
   await page.selectOption('#engine-choice','auto');
   await page.selectOption('#goal-choice','plan');
   await page.click('#copy-game');
   await page.waitForSelector('#copy-game[data-copied]');
   const copied=await page.evaluate(()=>window.lastCopy);
   assert.match(copied,/Use GDA \/plan.*Recommend an engine.*four hours/);
   assert.equal(copied,await page.textContent('#game-prompt'));
   assert.equal(await page.locator('[data-cheering]').count(),0);
   await page.keyboard.press('Escape');
   assert.ok(await open.evaluate(el=>document.activeElement===el));
 }
 await page.locator('nav a[href="#guides"]').click();
 await page.waitForSelector('nav a[href="#guides"][aria-current="location"]');
 await page.waitForSelector('.lumen-guide.flying');
 assert.equal(await page.locator('.lumen-guide').evaluate(el=>getComputedStyle(el).pointerEvents),'none');
 // Example requests work from the keyboard and Lumen lights the card under the pointer.
 assert.equal(await page.locator('.answer:visible').count(),1);
 await page.locator('.asks button').first().focus();
 await page.keyboard.press('ArrowRight');
 assert.equal(await page.locator('.answer:visible .route').textContent(),'/debug');
 assert.equal(await page.locator('.asks [aria-selected=true]').count(),1);
 await page.locator('.studies a').first().hover();
 await page.waitForSelector('.studies a.lit');
 await page.emulateMedia({reducedMotion:'reduce'});
 await page.waitForSelector('body.still');
 assert.equal(await page.locator('.lumen-guide').isVisible(),false);
 await page.click('#copy-install');
 await page.waitForSelector('#copy-install[data-copied]');
 assert.equal(await page.locator('[data-cheering]').count(),0);
 await page.click('#motion');
 assert.equal(await page.locator('body.still').count(),0);
 await page.click('#motion');
 await page.locator('.formats button').last().click();
 await page.waitForFunction(()=>[...document.querySelectorAll('.plate img')].every(i=>i.naturalWidth===1080 && i.naturalHeight===1920));
 await page.locator('.formats button').first().click();
 await page.waitForFunction(()=>[...document.querySelectorAll('.plate img')].every(i=>i.naturalWidth===1920 && i.naturalHeight===1080));
 await page.click('#lang');
 await page.waitForURL('**/es.html');
 assert.match(await page.locator('.hero-art').getAttribute('src'),/roof\.webp$/);
 await page.fill('input','nivel');
 assert.equal(await page.locator('section a:visible').count(),1);
 await page.fill('input','diagnostico');
 assert.equal(await page.locator('section a:visible').count(),1);
 await page.fill('input','absent-route');
 assert.ok(await page.locator('#empty').isVisible());
 await page.fill('input','');
 assert.equal(await page.locator('section a:visible').count(),29);
 await page.evaluate(()=>Object.defineProperty(navigator,'clipboard',{value:undefined}));
 await page.locator('.snippet button').first().click();
 assert.match(await page.evaluate(()=>window.getSelection().toString()),/Usa GDA/);
 await page.waitForFunction(()=>document.querySelector('.snippet button').textContent==='Copiado' || document.querySelector('.snippet button').textContent==='Copia manual');
 assert.equal(await page.locator('a[href*="examples/"]').count(),0);
 // scrollbar-gutter: stable can reserve space even when clientWidth includes it.
 for(const width of [320,375,521,768,850,940,1280,375]){
   await page.setViewportSize({width,height:740});
   const [viewport,available,content]=await page.evaluate(()=>
     [window.innerWidth,document.documentElement.offsetWidth,document.documentElement.scrollWidth]);
   assert.ok(await page.locator('.outro h2').evaluate(h=>parseFloat(getComputedStyle(h).fontSize)>=26));
   if(width>520 && width<=940) assert.ok(await page.locator('.hero .vista').evaluate(el=>
     el.getBoundingClientRect().right>=el.parentElement.getBoundingClientRect().right-0.5));
   assert.equal(viewport,width);
   assert.equal(content,available,`Horizontal overflow at ${width}px`);
 }
 await page.evaluate(async()=>Promise.all([...document.images].map(img=>{img.loading='eager';return img.decode()})));
 assert.equal(await page.locator('img').evaluateAll(images=>images.every(img=>img.naturalWidth>0)),true);
 // Spanish mobile layout, a personal twist and the manual-copy fallback.
 await page.locator('.formats button').last().click();
 await page.waitForSelector('.mobile-art');
 await page.locator('.design').last().click();
 assert.equal(await page.inputValue('#device-choice'),'mobile');
 await page.selectOption('#engine-choice','Bevy (Rust)');
 await page.selectOption('#goal-choice','build');
 await page.fill('#twist','<b>Sonar</b> sin sonido');
 assert.equal(await page.locator('#game-prompt b').count(),0);
 const prompt=await page.textContent('#game-prompt');
 assert.match(prompt,/Usa GDA \/prototype.*Bevy.*9:16.*oxígeno.*<b>Sonar<\/b>/);
 await page.click('#copy-game');
 assert.equal(await page.evaluate(()=>window.getSelection().toString()),prompt);
 assert.equal(await page.locator('#builder').evaluate(el=>el.scrollWidth<=el.clientWidth),true);
 await page.click('.return');
 await page.locator('.design').first().click();
 assert.equal(await page.inputValue('#twist'),'');
 await page.keyboard.press('Escape');
 await page.locator('.design').last().click();
 assert.equal(await page.textContent('#game-prompt'),prompt);
 await page.keyboard.press('Escape');

 const plain=await browser.newPage({javaScriptEnabled:false});
 for(const [path,lang] of [['','en'],['es.html','es']]){
   await plain.goto(base+path);
   assert.equal(await plain.locator('html').getAttribute('lang'),lang);
   assert.equal(await plain.locator('#cards a:visible').count(),29);
   assert.equal(await plain.locator('#search').isVisible(),false);
   assert.equal(await plain.locator('.gallery a').count(),3);
   assert.equal(await plain.locator('.answer:visible').count(),5);
   assert.equal(await plain.locator('.idea summary:visible').count(),3);
   await plain.locator('.idea summary').first().click();
   assert.match(await plain.locator('.idea p:visible').textContent(),/GDA \/pitch/);
   const meta=JSON.parse(await plain.locator('script[type="application/ld+json"]').textContent());
   assert.equal(meta.inLanguage,lang);
   assert.equal(meta.url,await plain.locator('link[rel="canonical"]').getAttribute('href'));
   assert.equal(meta.image,await plain.locator('meta[property="og:image"]').getAttribute('content'));
   assert.equal(meta.downloadUrl,await plain.locator('.hero .primary').getAttribute('href'));
   assert.equal(await plain.locator('link[hreflang]').count(),3);
   const paths=await plain.locator('#guides .guide-link, #guides .studies a').evaluateAll(links=>links.map(a=>a.href));
   assert.equal(paths.length,15);
   for(const url of paths){
     const response=await plain.goto(url);
     assert.equal(response.status(),200);
     assert.equal(await plain.locator('html').getAttribute('lang'),lang);
     assert.equal(await plain.locator('article ol li').count(),3);
     assert.ok(await plain.locator('blockquote').isVisible());
     assert.equal(await plain.locator('button#copy').isVisible(),false);
     assert.equal(await plain.locator('#lang').getAttribute('hreflang'),lang==='es'?'en':'es');
     await plain.setViewportSize({width:320,height:740});
     assert.equal(await plain.evaluate(()=>document.documentElement.scrollWidth),await plain.evaluate(()=>document.documentElement.offsetWidth),url);
   }
 }
 await page.goto(base+'gemini-cli/');
 await page.click('#lang');
 await page.waitForURL('**/es/gemini-cli/');
 await page.evaluate(()=>Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async text=>{window.promptCopy=text}}}));
 await page.click('#copy');
 assert.match(await page.evaluate(()=>window.promptCopy),/Usa GDA \/pitch/);
 await page.click('.guide-next');
 await page.waitForURL('**/es/godot/');
 assert.deepEqual(errors,[]);
 }finally{if(browser)await browser.close();server.kill()}
})().catch(err=>{console.error(err);process.exitCode=1});
