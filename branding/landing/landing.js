const T={
 en:{nav_what:'What it does',nav_how:'How it works',nav_start:'Get started',kicker:'Platform of apps',h1a:'Every tool your organization needs,',h1b:'one tile at a time.',
  lead:'Mosaikit is made of apps: notes, files, tasks, maps, dashboards and more. Each organization picks the ones it needs, shares them with the right people and opens what it wants to the public.',
  pick_label:'Your organization',pick_admin:'Administrator sign-in →',theme_dark:'Switch to dark mode',theme_light:'Switch to light mode',
  s1k:'What you can do',s1h:'A platform that grows with you.',s1p:'The core is small and the same for everybody: organizations, people, roles, sharing and a home. Everything else is an app you add when you need it.',
  s2k:'How it works',st1h:'Create your organization',st1p:'Each organization has its own address, people, look and apps, apart from every other.',st2h:'Add the apps you need',st2p:'Install from the catalog, turn them on or off, and group them in the sidebar the way your people work.',st3h:'Share with the right people',st3p:'Share an item with a person, a group or the whole organization, and decide whether they read, edit or manage it.',st4h:'Open it to the public',st4p:'Publish items on the public home and add pages of your own, for visitors who have no account.',
  ctah:'Ready to put the pieces together?',ctab:'Choose your organization',privacy:'Privacy',legal:'Legal notes',
  cards:[['Organizations','Many organizations on one platform, each with its own people, apps, look and language, kept apart by the database itself.'],['Apps','Notes, files, tasks, contacts, maps, dashboards, forms, polls and more: install the ones you need, each in its own sandbox.'],['Roles and groups','Administrator, Tenant Manager and User, with groups and a profile of permissions for each app.'],['Sharing','Share an item with people, groups or the organization, with the level you choose, and follow who can do what.'],['The Home','One catalog of everything you may see, with filters, counts, thumbnails and a details panel, also for visitors.'],['Public pages','Publish items and compose pages of your own from ready blocks, with a pill for each page on the Home.'],['Indicators','Every app offers its figures; pick the ones that matter and see them at a glance.'],['AI assistant','Ask in plain words: the assistant works on your items with your permissions, and other tools can connect through MCP.']]},
 it:{nav_what:'Cosa fa',nav_how:'Come funziona',nav_start:'Inizia',kicker:'Piattaforma di app',h1a:'Ogni strumento che serve alla tua organizzazione,',h1b:'una tessera alla volta.',
  lead:'Mosaikit è fatto di app: note, file, attività, mappe, dashboard e altro. Ogni organizzazione sceglie quelle che servono, le condivide con le persone giuste e apre al pubblico ciò che vuole.',
  pick_label:'La tua organizzazione',pick_admin:'Accesso amministratori →',theme_dark:'Passa al tema scuro',theme_light:'Passa al tema chiaro',
  s1k:'Cosa puoi fare',s1h:'Una piattaforma che cresce con te.',s1p:'Il nucleo è piccolo e uguale per tutti: organizzazioni, persone, ruoli, condivisione e una home. Il resto è un’app che aggiungi quando ti serve.',
  s2k:'Come funziona',st1h:'Crea la tua organizzazione',st1p:'Ogni organizzazione ha il suo indirizzo, le sue persone, il suo aspetto e le sue app, separati da quelli delle altre.',st2h:'Aggiungi le app che servono',st2p:'Installa dal catalogo, accendi o spegni, e raggruppa le app nella barra laterale come lavorano le tue persone.',st3h:'Condividi con le persone giuste',st3p:'Condividi un elemento con una persona, un gruppo o tutta l’organizzazione, e decidi se può leggere, modificare o gestire.',st4h:'Aprilo al pubblico',st4p:'Pubblica elementi sulla home pubblica e aggiungi pagine tue, per chi non ha un account.',
  ctah:'Pronto a mettere insieme i pezzi?',ctab:'Scegli la tua organizzazione',privacy:'Privacy',legal:'Note legali',
  cards:[['Organizzazioni','Molte organizzazioni su una piattaforma, ciascuna con le sue persone, app, aspetto e lingua, tenute separate dal database stesso.'],['App','Note, file, attività, contatti, mappe, dashboard, moduli, sondaggi e altro: installa quelle che servono, ognuna nella sua sandbox.'],['Ruoli e gruppi','Amministratore, Responsabile e Utente, con gruppi e un profilo di permessi per ogni app.'],['Condivisione','Condividi un elemento con persone, gruppi o l’organizzazione, con il livello che scegli, e vedi chi può fare cosa.'],['La Home','Un catalogo di tutto ciò che puoi vedere, con filtri, conteggi, miniature e pannello dei dettagli, anche per i visitatori.'],['Pagine pubbliche','Pubblica elementi e componi pagine tue con blocchi pronti, con una pillola per ogni pagina sulla Home.'],['Indicatori','Ogni app offre i suoi numeri; scegli quelli che contano e vedili a colpo d’occhio.'],['Assistente AI','Chiedi a parole tue: l’assistente lavora sui tuoi elementi con i tuoi permessi, e altri strumenti si collegano con MCP.']]}
};
// one small line drawing per card
const ICONS=['M3 21V8l9-5 9 5v13M9 21v-6h6v6','M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z','M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8M4 21c0-4 4-6 8-6s8 2 8 6','M18 8a3 3 0 1 0 0-6 3 3 0 0 0 0 6M6 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6M18 22a3 3 0 1 0 0-6 3 3 0 0 0 0 6M8.6 13.5l6.8 4M15.4 6.5l-6.8 4','M3 11l9-8 9 8M5 10v10h14V10','M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18','M4 20V10M10 20V4M16 20v-8M22 20H2','M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8zM19 16l.8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8z'];
let lang=(localStorage.getItem('msk_landing_lang')||navigator.language||'en').slice(0,2)==='it'?'it':'en';
const tb=document.getElementById('theme');
function paintTheme(){const d=document.documentElement.dataset.theme==='dark';tb.textContent=d?'☀':'☾';tb.setAttribute('aria-label',T[lang][d?'theme_light':'theme_dark']);tb.title=tb.getAttribute('aria-label')}
function render(){
  const t=T[lang];document.documentElement.lang=lang;
  document.querySelectorAll('[data-i]').forEach(e=>{if(t[e.dataset.i]!==undefined)e.textContent=t[e.dataset.i]});
  document.getElementById('lang').textContent=lang==='en'?'IT':'EN';
  document.getElementById('cards').innerHTML=t.cards.map((c,i)=>`<article class="card rv"><span class="ic"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="${ICONS[i]}"/></svg></span><h3>${c[0]}</h3><p>${c[1]}</p></article>`).join('');
  paintTheme();reveal();
}
tb.onclick=()=>{const n=document.documentElement.dataset.theme==='dark'?'light':'dark';document.documentElement.dataset.theme=n;localStorage.setItem('msk_landing_theme',n);paintTheme()};
document.getElementById('lang').onclick=()=>{lang=lang==='en'?'it':'en';localStorage.setItem('msk_landing_lang',lang);render()};
let io;function reveal(){io&&io.disconnect();io=new IntersectionObserver(es=>es.forEach(x=>{if(x.isIntersecting){x.target.classList.add('in');io.unobserve(x.target)}}),{threshold:.12});document.querySelectorAll('.rv').forEach(e=>io.observe(e))}
// the mosaic of the hero: tiles that light up one by one
(function(){
  const box=document.getElementById('tiles');
  const n=Math.ceil(innerWidth/122)*Math.ceil(innerHeight/122)+12;
  for(let i=0;i<n;i++){const e=document.createElement('i');e.style.setProperty('--o',(.12+Math.random()*.3).toFixed(2));box.appendChild(e)}
  const still=matchMedia('(prefers-reduced-motion:reduce)').matches;
  [...box.children].forEach((e,i)=>{if(Math.random()<.6)setTimeout(()=>e.classList.add('on'),still?0:i*28)});
  if(!still)setInterval(()=>{const e=box.children[Math.floor(Math.random()*box.children.length)];e&&e.classList.toggle('on')},900);
})();
render();
