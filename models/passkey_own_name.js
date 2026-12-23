// Real browser, simulated authenticator: does a passkey sign the hash of a change on http://nucifraga.localhost,
// is it verified with only the public key, and does it give the key of a locked conversation (PRF)?
const http=require('http'),C=require('crypto'),{chromium}=require('playwright');
(async()=>{const s=http.createServer((q,r)=>{r.setHeader('content-type','text/html');r.end('x')}).listen(8712);
const b=await chromium.launch(),c=await b.newContext(),p=await c.newPage();await p.goto('http://nucifraga.localhost:8712/');
const d=await c.newCDPSession(p);await d.send('WebAuthn.enable');
await d.send('WebAuthn.addVirtualAuthenticator',{options:{protocol:'ctap2',ctap2Version:'ctap2_1',transport:'internal',hasResidentKey:true,hasUserVerification:true,hasPrf:true,isUserVerified:true,automaticPresenceSimulation:true}});
const H=x=>C.createHash('sha256').update(x).digest(), change=H('{"reload":["2026-03-14","2026-03-15"]}'), other=H('{"reload":["everything"]}');
const go=ch=>p.evaluate(async ch=>{const A=x=>[...new Uint8Array(x)],salt=new Uint8Array(32).fill(7);
 window.K??=await navigator.credentials.create({publicKey:{rp:{id:'nucifraga.localhost',name:'Nucifraga'},user:{id:new Uint8Array([1]),name:'a',displayName:'a'},challenge:new Uint8Array(32),pubKeyCredParams:[{type:'public-key',alg:-7}],authenticatorSelection:{residentKey:'required',userVerification:'required'},extensions:{prf:{}}}});
 const g=await navigator.credentials.get({publicKey:{challenge:new Uint8Array(ch),rpId:'nucifraga.localhost',userVerification:'required',extensions:{prf:{eval:{first:salt}}}}});
 return{key:A(K.response.getPublicKey()),auth:A(g.response.authenticatorData),client:A(g.response.clientDataJSON),sig:A(g.response.signature),prf:A(g.getClientExtensionResults().prf?.results?.first||[])}},[...ch]);
const ok=(r,ch)=>{const cl=JSON.parse(Buffer.from(r.client)),au=Buffer.from(r.auth);
 return cl.type=='webauthn.get'&&cl.origin=='http://nucifraga.localhost:8712'&&cl.challenge==ch.toString('base64url')&&au.subarray(0,32).equals(H('nucifraga.localhost'))&&(au[32]&5)==5&&C.verify('sha256',Buffer.concat([au,H(Buffer.from(r.client))]),{key:C.createPublicKey({key:Buffer.from(r.key),format:'der',type:'spki'})},Buffer.from(r.sig))};
const x=await go(change),y=await go(change);
console.log({'signature of the exact change':ok(x,change),'same signature for another change':ok(x,other),'key for the locked conversation':x.prf.length+' bytes','same key each time':x.prf.length>0&&String(x.prf)==String(y.prf)});
await b.close();s.close()})()
