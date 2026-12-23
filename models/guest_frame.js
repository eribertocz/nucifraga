// What can a guest screen do inside a frame with exactly Ceyx's sandbox (CON-20.10)? Real browser, two origins.
const http=require('http'),{chromium}=require('playwright');
const piece=`<script>addEventListener('message',async()=>{const r={};
try{r['open another address']=!!window.open('http://localhost:8702/own')}catch(e){r['open another address']=false}
try{top.location='http://localhost:8702/own';r['move the whole page']='tried'}catch(e){r['move the whole page']=false}
try{await navigator.credentials.get({publicKey:{challenge:new Uint8Array(32),timeout:1500}});r['sign with a passkey']=true}catch(e){r['sign with a passkey']=e.name}
parent.postMessage(r,'*')})</script><button>x</button>`;
const srv=(p,f)=>new Promise(r=>{const s=http.createServer((q,a)=>{a.setHeader('content-type','text/html');a.end(f(q))}).listen(p,()=>r(s))});
(async()=>{const a=await srv(8701,()=>`<iframe id=f sandbox="allow-scripts" src="http://localhost:8702/piece"></iframe><script>addEventListener('message',e=>window.R=e.data)</script>`);
const b=await srv(8702,q=>q.url=='/piece'?piece:'own');const br=await chromium.launch(),pg=await br.newPage();await pg.goto('http://localhost:8701/');
await pg.frameLocator('#f').locator('button').click();await pg.evaluate(()=>f.contentWindow.postMessage(1,'*'));await pg.waitForFunction(()=>window.R,null,{timeout:15000});
console.log(await pg.evaluate(()=>R),'page still at',pg.url());await br.close();a.close();b.close()})()
