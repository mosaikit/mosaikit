# Novità

Cosa cambia da una versione di Mosaikit alla successiva. La shell mostra la sezione della sua versione in
Aiuto › Novità (un titolo `## <versione>` per versione, voci `- `, gruppi `### `). Questo file è la
versione italiana di [CHANGELOG.md](CHANGELOG.md): tenerli allineati.

## 1.12.2

### Home

- Le card della Home mostrano l'icona dell'app come la barra laterale (il nome Lucide del manifesto); le app con un'emoji come vecchia icona non mostrano più il puzzle.

## 1.12.1

### Home

- L'immagine di una card non fa più lampeggiare la copertina dell'app: mentre carica si vede uno scheletro morbido e poi l'immagine appare in dissolvenza. Le prime card si caricano subito e un'immagine con la versione nell'indirizzo resta in cache per un anno.

## 1.12.0

### Home

- Le card della Home hanno lo stile di quelle di Siti: larghe 284 px, immagine di altezza fissa (la copertina dell'app quando l'elemento non ne ha una: colore dell'app, onde leggere e la sua icona), l'icona dell'app prima del nome, la descrizione su al massimo tre righe (troncata, con tooltip del testo intero), il piè fisso in basso, ombre e angoli più morbidi e una luce che segue il puntatore. La card selezionata resta evidenziata finché il pannello di dettaglio è aperto.
- La voce Home della barra laterale mostra quanti elementi vede la persona; i badge delle app seguono gli elementi creati o eliminati dentro le app (senza ricaricare).
- Il pannello di dettaglio mostra sempre i valori di default di un elemento (descrizione, date, lingua, proprietario come contatto) anche se la scheda non è mai stata compilata.

### Metadati

- La descrizione è una proprietà dell'elemento stesso, non più un campo della scheda dei metadati: la card, il pannello di dettaglio, la ricerca e il feed (`dct:description`) la leggono dall'elemento. Le descrizioni degli elementi creati prima vengono copiate nella Home in background (PostgreSQL).
- La finestra di modifica dei metadati è più facile da compilare: sezioni con icone e suggerimenti, parole chiave come chip, valori da scegliere per lingua e licenza, un pulsante Oggi per le date, valori di partenza e una barra con i campi compilati.

### Plugin

- Un plugin può scrivere la scheda dei metadati dei suoi elementi (`ctx.set_metadata`): profilo di base e campi `[[metadata]]`, uniti a quanto c'è già e controllati come quando una persona salva la scheda. I filtri della Home sulla scheda funzionano così anche per gli elementi che un plugin tiene in tabelle proprie.
- `@mosaikit/plugin-api` offre la copertina della Home per gli elementi senza immagine (`appCover`, `appHue`) e una descrizione su al massimo tre righe con tooltip (`clampedText`).

### Correzioni

- Shell su `/app/` con una landing page: un link che è solo un hash (gli elementi pubblici nella pagina di accesso, il pulsante Home della barra laterale) resta nella shell invece di portare alla landing.

## 1.11.0

### Pagina iniziale

- La distribuzione predefinita ha una pagina iniziale su `/` nello stile del tema predefinito, che descrive cosa fa Mosaikit, con la scelta dell’organizzazione quando la piattaforma ne ha due o più (inglese e italiano, chiaro e scuro).

### Filtri della Home

- La Home filtra sulla scheda metadati degli elementi, in pannelli per argomento (Descrizione, Licenza, Contatto, Tempo, Area): parole chiave, lingua, licenza, contatto, date di creazione e aggiornamento, area su mappa e una parola da cercare nella descrizione. Un filtro compare solo se almeno un elemento ha un valore, e ogni pannello parte chiuso (la scelta viene ricordata). Un'app può offrire come filtri i campi della propria scheda (`[[metadata]]`) con `filter = true` e un `group` (scelta, sì/no, numero, data, tag), mostrati dopo aver scelto l'app. Un campo `[[metadata]]` non può ripetere un campo del profilo base (si usa quello base) né un altro della stessa tabella. I nomi di gruppi, campi e valori si traducono nel manifest (`filter_groups`, `metadata`, `metadata_options`).

### Correzioni

- Con una landing page, `/t/<tenant>` porta alla shell su `/app/`, e un indirizzo `<host>/#/...` (un link in una email, un segnalibro) porta lì anch'esso.

## 1.10.0

### Pagine

- La Home resta quella del prodotto: il tenant non la compone più. In Impostazioni del tenant › Identità e aspetto › Pagine un Gestore aggiunge pagine proprie, composte con gli stessi blocchi e template, ciascuna con un nome. Sopra il banner della Home una riga di pillole porta a ogni pagina pubblicata, con una prima pillola che torna alla Home (la riga compare solo se c'è una pagina); la pillola della pagina in cui sei è evidenziata. Quello che un tenant aveva composto per la Home diventa la pagina «Welcome».
- La pagina di accesso nasconde la scelta dell'organizzazione quando l'indirizzo la indica o ce n'è una sola; l'organizzazione ricordata dall'ultimo accesso resta comunque nella scelta.

### Home e barra laterale

- Il badge della barra laterale è su ogni app e conta gli elementi della persona (per un visitatore: gli elementi pubblicati nell'app), non più le app di un gruppo.
- Il pannello di dettaglio di un elemento comincia con «Apri» quando la sua app dichiara come aprirlo (lo fanno Mappe, Dashboard e Siti), anche per un visitatore; «Vai all'elemento» porta alla pagina dell'app dove si trova. Il pannello ha l'header alto come gli altri due.
- L'immagine di un elemento compare nelle schede, nell'elenco e nel pannello di dettaglio; gli elementi creati prima che le immagini fossero conservate la ricevono dal server.
- I nomi delle app nelle schede, nei dettagli e negli elenchi della Home seguono la lingua della persona.
- Un link di risorsa di un'app può essere marcato `open = true`: è il modo di aprire l'elemento stesso.

### Aspetto

- Il tema scuro di Mosaikit ha superfici più chiare e bluastre, una barra laterale non nera, un campo di ricerca visibile e bordi più marcati.

## 1.9.1

### Correzioni

- La pagina di accesso nasconde la scelta dell’organizzazione quando l’indirizzo la indica (`#/login/<organizzazione>`), come già faceva con una sola organizzazione sulla piattaforma: il modulo occupa meno spazio e l’accesso porta comunque l’organizzazione.

## 1.9.0

### App

- Un'app può aggiungere link al pannello dei dettagli dei suoi elementi (`[[resources.links]]` nel manifesto, con un'etichetta traducibile e una condizione facoltativa): aprono l'elemento in una pagina dell'app, per esempio la scheda di metadati che l'app tiene da sé.
- L'editor delle pagine (Impostazioni del tenant › Identità e aspetto › Pagine) controlla ogni campo con le regole del server: un valore sbagliato è segnato sul campo con il motivo, il blocco è evidenziato, un elenco dice «Pulsante 1 › Indirizzo» e così via, e il salvataggio è disattivato finché ci sono errori.
- L'anteprima dell'editor delle pagine mostra la pagina intera, in sola lettura, come la vedono le persone: la Home con il banner e il catalogo, la pagina di accesso con il modulo, con la bozza al posto della pagina pubblicata.
- L'editor delle pagine ha tre pannelli con la stessa intestazione e larghezze ridimensionabili: i componenti (una palette da cui trascinare e i blocchi in ordine, con un menu quando è ripiegato), l'anteprima (un clic su un blocco per modificarlo, si trascina un componente dove mostra la zona di rilascio) e le impostazioni del blocco selezionato. Su una finestra stretta i pannelli si impilano.
- Blocchi nuovi per la Home e la pagina di accesso: banner, colonne, link e nota. La parte che il prodotto disegna da sé (il catalogo della Home, il modulo di accesso) è una riga che si sposta sopra o sotto i blocchi, e l'introduzione del prodotto si può nascondere. Modelli di pagina già pronti avviano una pagina con un clic.
- Il pannello laterale della pagina di accesso si può cambiare: colori, titolo, testo e fino a quattro righe con la spunta.
- Barra in alto: modelli già pronti per i suoi elementi (Sistema) e motivi già pronti per l'immagine sotto la barra (Impostazioni dell'organizzazione).
- La lista delle sezioni di una pagina di impostazioni si può ripiegare con un bottone nell'intestazione; la scelta resta memorizzata.
- Quando un prodotto porta una pagina predefinita (`[pages]`) e il tenant non ne ha una propria, l'editor e l'anteprima partono da quella pagina, con una nota; nulla è salvato finché la persona non salva.
- Quando un'app rifiuta una pubblicazione (`can_publish`) può indicare dove completare l'elemento (`link: { label, route }`): il messaggio mostra un pulsante che apre quella pagina. La frase del rifiuto è ora tradotta.

## 1.8.0

### Prodotto

- Un prodotto può portare pagine di default per la pagina di accesso e la Home: `[pages]` in `brand.toml` (`login`, `home`, file `pages/<nome>.json`, varianti di lingua `pages/<nome>.<lingua>.json`). Valgono finché un tenant non ha pubblicato una pagina propria.

## 1.7.3

### Prodotto

- Un prodotto con pagina di benvenuto: la shell servita su `/app/` parla con l'API alla radice (usava l'indirizzo della pagina e la pagina di accesso mostrava «Nessuna organizzazione disponibile»).

## 1.7.2

### Home pubblica

- Gli hook di pubblicazione `can_publish` e `describe_publication` funzionano anche con un plugin scritto con l'SDK Rust (la sua risposta `{ "values": ... }` è letta come risposta dell'hook, quindi un rifiuto di `can_publish` non viene più ignorato).

## 1.7.1

### Home pubblica

- Una cartella con un `index.html` è mostrata come sito web: la voce del feed pubblico porta `site.index` (la pagina da aprire) e il pannello dei dettagli lo dice e spiega come pubblicarla (un link pubblico della cartella).
- Il conteggio delle richieste dei visitatori è tenuto per ogni app in esecuzione, non per processo.

## 1.7.0

### Home pubblica

- Un prodotto può portare una propria pagina iniziale su `/`, un selettore di organizzazioni (`/picker.js`) e un elenco delle sue organizzazioni (`tenant_directory`: tutte, su adesione o nessuna). La pagina di accesso chiede l'organizzazione per nome; dopo l'accesso la persona torna alla pagina richiesta e l'accesso OIDC porta alla Panoramica.
- Le pubblicazioni possono essere riviste: un Tenant Manager attiva la revisione, sceglie i revisori, e una pubblicazione, o la modifica di un elemento pubblicato, attende una decisione nella nuova pagina Revisioni (voce con badge nella barra delle icone). La decisione viene notificata e registrata.
- Un tipo di risorsa può essere nascosto ai visitatori (`public_read = false`) o tenuto fuori dalla Home (`listable = false`). «Chiunque, in elenco nella Home» è uno stato a sé, distinto dal link pubblico segreto.

### Filtri, dettagli e metadati

- I filtri di un'app non sono più limitati a scelta e sì/no: si possono filtrare tag, intervalli di numeri e date e un'area sulla mappa, raggruppati in pannelli comprimibili (`filter = true`, `group = "..."` nel manifest).
- Un plugin può aggiornare i valori dei filtri e l'immagine di un elemento fuori dal suo salvataggio (`set_attrs`, `set_thumbnail`); un salvataggio lascia in pace quei valori.
- Ogni elemento ha una scheda di metadati: descrizione, parole chiave, licenza, contatto, date, lingua e area, più i campi che un'app dichiara con `[[metadata]]` (un campo obbligatorio blocca la pubblicazione). I visitatori vedono la versione pubblica, che segue la pubblicazione. La ricerca della Home legge descrizione e parole chiave.
- L'area si disegna su una mappa OpenStreetMap (un pulsante attiva il disegno; il rettangolo si può spostare e ridimensionare), nella scheda e come filtro della Home.
- Un clic su una scheda della Home apre a destra un pannello di dettaglio, sopra la lista, con tutti i metadati e la mappa dell'area. Nell'intestazione ci sono le azioni: vai all'elemento, modifica i metadati, pubblica nella Home o rimuovi. Il menu a tre puntini delle schede non c'è più.

### Cartelle, feed e traffico

- Una cartella pubblicata è pubblica con le cartelle al suo interno o solo per il suo livello, e un file che vi arriva (caricamento, spostamento, copia) avvisa che diventa pubblico. Un visitatore vede i file di una cartella pubblica nel pannello dei dettagli, li scarica uno a uno o la cartella come ZIP.
- Le chiavi di servizio (Impostazioni dell'organizzazione › Condivisione) danno a una macchina un feed del catalogo pubblico, con le modifiche e le lapidi, e un webhook firmato facoltativo; un'app può essere avvisata con il gancio `public_changed` (`[publication] on_change = true`).
- Ogni elemento pubblico ha una pagina per i motori di ricerca (`/t/<organizzazione>/i/<id>`, con indirizzo canonico, Open Graph e JSON-LD) e ogni organizzazione una sitemap e un robots.txt; `/t/<organizzazione>` porta alla sua Home.
- Un'organizzazione può far creare un account dalla pagina di accesso: su richiesta (un Gestore approva) oppure aperta, con un elenco facoltativo di domini email e l'indirizzo confermato prima.
- Un'app può elencare cose sue per altre app (`[[resource_provider]]`): un selettore, riferimenti sugli elementi e «dove è usato».
- Un Gestore compone la pagina di accesso e la Home con dei blocchi (titolo, testo, pulsante, schede), per lingua, con bozza, anteprima e pubblicazione, e sceglie uno sfondo; niente HTML o CSS libero.
- I visitatori hanno un limite per indirizzo (`visitor_rate_per_minute`, 300 di default) e il catalogo della Home è in cache (ETag, `Cache-Control`).

### Marchio

- Un prodotto può scegliere i tasselli della mappa dell'area (`[map]` in `brand.toml`: indirizzo, riconoscimento, zoom massimo).
- Un prodotto può portare i propri caratteri (`[fonts]`, `.woff2` fino a 1 MB) e un tema di colori (`[theme]` con un set chiaro e uno scuro, con controllo del contrasto) in `branding/brand.toml`; il tema viene installato come tema di piattaforma.

## 1.6.0

### Accesso pubblico

- Un tenant può aprire la stessa Home a chi non ha effettuato l’accesso (Impostazioni del tenant › Condivisione › Accesso pubblico, disattivato di default). Il visitatore vede la stessa barra laterale, la stessa ricerca e la stessa Home di un membro, con i soli elementi pubblicati e un pulsante «Accedi»; il membro vede i propri elementi, quelli condivisi con lui e quelli pubblicati.
- La Home diventa un catalogo di tessere (Miei, Condivisi con me, Pubblici) con un pannello di filtri richiudibile: origine, app, tipo, proprietario, visibilità, data di aggiornamento e dimensione, con conteggi, etichette e ordinamento. I membri possono tornare alla dashboard.
- Si pubblica un elemento dal suo menu nella Home o dalla finestra Condividi («Pubblico sulla home»). Pubblicare una cartella pubblica ciò che contiene, anche quanto verrà aggiunto dopo; la finestra dice quanti elementi diventano pubblici. Pubblica e ritira il proprietario o chi ha il livello di gestione.
- Il Tenant Manager vede gli elementi pubblicati (ricerca, filtro per app, paginazione) e può rimuoverne uno come eccezione, indicando un motivo: il proprietario riceve una notifica, la rimozione è registrata, l’elemento non viene eliminato. Il tenant può consentire la pubblicazione ai soli Tenant Manager.
- Un plugin è aperto ai visitatori solo se il suo manifesto dice `public_read = true`; Notes lo fa. Tutti gli altri plugin e ogni pagina di gestione restano chiusi ai visitatori.
- Un plugin può aggiungere alla Home filtri propri: un campo a scelta o sì/no con `filter = true` nel manifesto. Compaiono quando è scelta una sola app (Tasks: priorità, fatto; Bookmarks: preferito; Snippets: tipo; Announcements: livello). Gli elementi li mostrano dopo un nuovo salvataggio. Un elemento con un campo miniatura mostra la sua immagine sulla scheda.
- La Home ha due voci nella barra: Home (il catalogo, aperto ai visitatori) e Panoramica (la pagina di chi ha effettuato l’accesso, dove si arriva accedendo). L’uscita porta alla Home pubblica senza lampo della pagina di accesso; la barra laterale ricorda se è aperta o chiusa.
- Le schede mostrano una copertina nel colore dell’app, il tipo, la dimensione, la data e il proprietario (non mostrato ai visitatori); i testi lunghi hanno un tooltip con il testo intero. Chi ha effettuato l’accesso può filtrare anche per origine (miei, condivisi con me, pubblici).

## 1.5.8

### Sistema › Assistente AI

- I modelli di un provider si caricano prima di salvare: scritto l'indirizzo (e la chiave), l'elenco arriva subito all'uscita dal campo, o con il pulsante accanto all'indirizzo. La chiave salvata si usa solo per l'indirizzo salvato, mai inviata a un altro.
- Il campo separato "Modello predefinito" non c'è più. In "Modelli che le persone possono scegliere" ogni riga ha un'opzione "Predefinito" e una casella "Consentito": un solo modello è il predefinito ed è sempre consentito. Se il provider non si può interrogare, il predefinito si scrive a mano nello stesso riquadro.
- L'errore dei modelli (per esempio "the provider is not reachable: error sending request for url ...") si vede accanto all'indirizzo, con il suggerimento che un server compatibile con OpenAI come Ollama ha di solito un indirizzo che finisce con /v1.
- La pagina delle impostazioni dice in quanti tenant il plugin "Assistente AI" è acceso (o che non è installato, o spento ovunque), e la pagina Plugin del Gestore del tenant avvisa quando l'assistente è configurato ma il suo plugin manca o è spento per il tenant: l'icona dell'assistente è nella barra in alto solo quando valgono entrambe le cose.

## 1.5.7

### Correzioni e piccole aggiunte

- L'arresto del programma desktop (voce «Esci» dell'icona, Ctrl+C o Ctrl+Break in modalità headless, arresto del servizio) non aspetta più all'infinito le connessioni di una pagina aperta nel browser: i server le aspettano 8 secondi, chiudono ciò che resta e proseguono con il database e i sidecar (prima una pagina con l'accesso fatto teneva l'arresto in attesa finché restava aperta).
- Una finestra dice alla persona che il programma si sta spegnendo: il passo in corso (chiusura delle connessioni, chiusura del database, arresto di ogni sidecar, con n/N) e i secondi trascorsi, finché il programma non si è fermato e si può spegnere il computer. In modalità headless gli stessi passi sono righe del registro.
- Un sidecar si ferma sempre con tutto ciò che ha avviato (uno script di avvio, una JVM, un proxy) e, se il programma termina in un altro modo (chiuso dal task manager, un arresto anomalo), Windows termina i sidecar con lui: nessuno resta orfano. Il PostgreSQL del database incorporato non è uno di questi: resta attivo e l'avvio successivo lo ritrova.

## 1.5.6

### Funzionalità

- Un prodotto porta le proprie note di versione per la sezione «Novità» della finestra Informazioni: `[about] changelog = "CHANGELOG.md"` (inglese) e `changelog_it = "CHANGELOG.it.md"` (italiano, facoltativo), file dentro la cartella di `distribution.toml` con lo stesso formato di questo file (titoli `## <versione>`, voci `- `, gruppi `### `). La finestra cerca la sezione per la versione del prodotto (`[product] version`), nella lingua della persona; senza i file non cambia nulla. `mosaikit-product build` li copia accanto a `distribution.toml` (desktop e Docker) e `validate` avvisa se il file non ha la sezione della versione attuale.

### Correzioni e piccole aggiunte

- Il titolo «Novità della versione ...» della finestra Informazioni e le note usano ora la versione del prodotto, la stessa della prima riga della finestra (prima il titolo poteva mostrare la versione del brand).

## 1.5.5

### Funzionalità

- Il programma desktop può girare senza interfaccia, per un servizio di Windows, un container o una sessione di server: `mosaikit --headless` (o `MOSAIKIT_HEADLESS=1`). Niente icona nell'area di notifica, finestra iniziale, finestre di messaggio né browser: gli errori vanno nel registro e nel codice di uscita (1 dopo un avvio fallito, 0 dopo un arresto pulito). Ctrl+C, Ctrl+Break, chiusura della console, chiusura della sessione e spegnimento (su Windows), `SIGTERM` e Ctrl+C (altrove) fermano il kernel, il database e poi i sidecar con lo stesso ordine di «Esci» nel menu dell'icona. Vedi «Eseguire come servizio di Windows» nella guida dell'amministratore.

## 1.5.4

### Correzioni e piccole aggiunte

- La shell e l'API dei plugin funzionano su una pagina servita in HTTP semplice da un indirizzo che non è `localhost` (per esempio `http://10.0.0.5:49080` in una LAN). Prima la pagina restava bianca dopo l'accesso, perché i browser definiscono `crypto.randomUUID` solo nei contesti sicuri. Ora l'UUID si crea con `crypto.getRandomValues` dove manca `randomUUID`, e la copia di un link o di un testo ripiega su un campo nascosto dove manca `navigator.clipboard`.
- Guida dell'amministratore: nuova sezione «Servire in HTTP semplice» con ciò che resta fuori portata senza HTTPS.

## 1.5.3

### Funzionalità

- Una distribuzione può nascondere un'app ufficiale dalla barra laterale: `[[plugin_labels]] hidden = true`. L'app resta attiva nel tenant e funziona come prima (l'assistente AI mantiene il suo pulsante nella barra in alto); un layout del tenant che la elenca non la fa ricomparire.
- Una distribuzione può dare a un'app ufficiale una sezione nelle Impostazioni del gestore: `[[plugin_labels]] settings_page = "<posto>"`, come `share_page`.
- Assistente AI 0.2.0: la chiave del tenant (provider, modello, chiave, «Usa la chiave della piattaforma») è una sezione «Assistente AI» delle Impostazioni del gestore, accanto a quella dell'Amministratore, visibile solo se l'Amministratore lo permette; non è più nella scheda Token e impostazioni del pannello.
- Assistente AI, per i modelli locali piccoli: un argomento facoltativo inviato come `null` viene ignorato invece di dare errore («argument 'q' must be string»), e lo strumento di elenco di una risorsa accetta `fields` (un elenco, o un testo di nomi) per restituire solo quei campi di ogni elemento; senza, i campi nascosti e lunghi (la configurazione di una mappa, i messaggi di una chat) non vengono restituiti.

## 1.5.2

### Funzionalità

- Ruoli OIDC in una tabella: in Accesso › Da dove arrivano i ruoli, con **Gestiti dal provider di identità**, una tabella dei ruoli del provider associa un valore del token (un ruolo o un gruppo, come lo porta il token) a Tenant Manager o Utente, con righe da aggiungere e togliere. Il claim dei ruoli sta con la tabella. Sostituisce i due campi dei gruppi; le configurazioni salvate compaiono come righe, e l'API accetta ancora `manager_groups` e `user_groups`.
- La scheda Accesso in sezioni: da dove arrivano i ruoli (con i ruoli del provider), gruppi del provider in Mosaikit (il claim dei gruppi sta sotto l'interruttore e accetta claim annidati come `resource_access.my-client.groups`) e claim del token.
- Nuova organizzazione con provider (OIDC): il passo Ruoli chiede i ruoli del provider (almeno un valore che dà il ruolo di Tenant Manager) oppure, con i ruoli gestiti in Mosaikit, solo i nomi utente dei gestori iniziali. Nella procedura guidata il nome del passo è in evidenza.
- Il log segnala quando il claim dei ruoli non è nell'ID token del provider (la causa più comune di un Tenant Manager che entra come Utente), con l'elenco dei nomi dei claim presenti e mai i loro valori.
- Prova dell'accesso (scheda Accesso › **Prova l'accesso**): l'Amministratore accede al provider in una finestra a parte e Mosaikit mostra i claim dell'ID token, il nome utente, il ruolo e i gruppi che darebbe. Nessuno viene fatto accedere e non si salva nulla.
- Organizzazioni con provider di identità: nella scheda Persone dell'Amministratore non ci sono «Nuovo Gestore» né il reset della password, e con i ruoli dal provider il ruolo è in sola lettura (anche per il Tenant Manager; il server rifiuta con `oidc_roles`). Sospendere una persona resta possibile.

## 1.5.1

### Correzioni e piccole aggiunte

- L'accesso rispetta il parametro `return` dell'indirizzo della pagina (`?return=%23%2Ft%2Falfa%2Fp%2Fx`, solo della stessa origine): dopo l'accesso la persona arriva su quella pagina invece che sulla home dell'organizzazione.
- Ruoli OIDC: un claim a parte per i ruoli (Accesso › Claim del token › Ruoli; vuoto: il claim dei gruppi), e un nome di claim con i punti entra negli oggetti annidati (`resource_access.my-client.roles`).
- Nuova organizzazione con provider (OIDC): non si chiede più un Tenant Manager locale. Il terzo passo sceglie da dove arrivano i ruoli: i gruppi del provider (almeno il gruppo dei Tenant Manager) oppure Mosaikit, indicando i nomi utente o i gruppi che al primo accesso diventano Tenant Manager; poi i Tenant Manager assegnano i ruoli.
- API dei plugin: `ctx.resources().visibility(ids)` dà la visibilità della piattaforma (Privato, Condiviso, Organizzazione, Pubblico) per gli elementi che un plugin ha letto da sé, così le sue liste mostrano lo stesso badge esatto del catalogo. Additiva.
- Segnalibri 0.7.0 (mosaikit-plugins): il link pubblico di un segnalibro apre una pagina con titolo, immagine, nota e indirizzo, e un bottone che apre il sito in una nuova scheda.
- Documenti (mosaikit-plugins): il pulsante Condividi di un file o di una cartella apre una pagina con una tabella di spunte per ogni persona o gruppo (Lettura, Modifica, Gestione, Scarica), la scelta delle persone e il link pubblico, invece della finestra.

## 1.5.0

### Nuovi plugin e app

- Assistente IA 0.1.0 (mosaikit-plugins): una chat con l'assistente della piattaforma, in un pannello laterale della shell e come app del gruppo Lavoro. Chat salvate, file in una domanda (immagini, PDF, testo), voce, scelta del modello, risposte in streaming che la persona può fermare e token per i client IA esterni.
- L'assistente agisce come la persona: le app dichiarano `[[assistant_tools]]` (elenca, crea e aggiorna su una risorsa, senza codice del plugin) e `[assistant]`; Note, Attività, Segnalibri, Contatti, Calendario, Progetti, Annunci e altre app li includono. Una modifica è descritta a parole (app, titolo, etichetta e valore di ogni campo) e avviene solo dopo la conferma della persona; una scrittura rifiutata è nel Registro.
- Server MCP con OAuth 2.1 (metadati, registrazione, PKCE, pagina di consenso, token con rinnovo): i client IA esterni usano gli stessi strumenti con i diritti della persona. Provider: Anthropic, OpenAI e server compatibili OpenAI (anche un Ollama locale); Sistema > Assistente IA sceglie il modello dall'elenco del provider.
- Plugin: `msk.assistant` nell'API dei plugin (solo per il plugin Assistente IA) e le chiavi `[[assistant_tools]]` e `[assistant]` del manifesto (additive, API dei plugin 1 invariata).

### Funzioni

- Accesso ristretto: il Gestore del tenant può limitare una persona o un gruppo a una sola app, o a un solo elemento di un'app (Impostazioni › Identità e aspetto › Navigazione › Accesso ristretto). La persona ottiene l'app senza barra laterale né Home, e il server rifiuta tutto il resto.
- I plugin portano le proprie traduzioni (`lang/<codice>.json` e `lang/<codice>.toml` nella cartella del plugin), sopra a quanto dice un plugin di lingua.
- Manifesto del plugin `icon_image`: un'icona illustrata che un layout può disegnare al posto dell'icona a linee; ogni app ufficiale ne ha una e Layout Studio le disegna.
- Shell: finestra Informazioni, Aiuto e Novità, campi obbligatori con asterisco, forza della password nei moduli delle nuove persone, l'immagine della banda in una scheda Barra superiore, link pubblici permanenti (la durata è limitata solo se il tenant imposta un massimo), siti protetti da una chiave, lingue predefinite dei plugin installati.
- Kit di sviluppo: `mosaikit-plugin new --model` genera un plugin da `plugin.model.toml` (procedura guidata, `gen`, `add entity|field`): pagine, relazioni che il kernel fa rispettare, logica (WASM) con le regole del modello, una vista calendario e strumenti dell'assistente per ogni entità. `mosaikit-product new` ha una procedura guidata (app per gruppo della barra laterale, lingue, database, primo tenant). Il modello di plugin porta strumenti dell'assistente e `validate` segnala un plugin con risorse e senza strumenti.
- Il catalogo dei prodotti segue la barra laterale della piattaforma: gruppo Social con chat e annunci (Meet è fuori).
- Plugin aggiornati: Siti 0.12.0 (schede in evidenza, elenchi compatti), Layout Studio 1.2.0 e una nuova versione minore di ogni app (strumenti dell'assistente, icone illustrate, traduzioni proprie, nuovi screenshot); i plugin di lingua hanno i testi dell'assistente e dell'accesso ristretto.

### Licenza

- Mosaikit e i plugin ufficiali sono rilasciati con licenza MIT invece di Apache-2.0; il copyright è di Massimo Antonini. Le dipendenze mantengono le proprie licenze.

### Correzioni

- `main.ts` generato: ogni disegno lavora in una scatola propria, così un disegno in ritardo non svuota la pagina di uno più recente.
- Chat: l'etichetta Urgente di un messaggio mantiene un contrasto di 4,5:1 sul fumetto.

## 1.4.1

- Siti 0.11.1 (mosaikit-plugins): i moduli per creare e modificare un sito si aprono in una finestra modale con il corpo scorrevole e il piè di pagina fisso.
- Siti con contenuti o file e host dei plugin con carattere jolly: i siti pubblici non restano più vuoti (la CSP dei plugin permette ai plugin con contenuti o file di incorniciare l'origine pubblica).

## 1.4.0

- Shell: i layout con il pattern `sidebar` mostrano il pulsante della barra laterale nella banda, il numero di app di ogni gruppo e una ricerca che tiene l'etichetta a 430 px (`msk-band-search`, `msk-navg-count`); i widget della Panoramica portano `data-widget` / `data-widget-title` e uno spazio vuoto `data-widget-icon` per i fogli di stile dei layout, e «In attesa di te» mostra il totale con una barra per tipo.
- Panoramica del Tenant Manager come nel mockup: banner con la sua riga, cifre chiave senza linea, «In attesa di te» con barra e una riga per tipo, «Persone attive» con la variazione sul mese prima e un grafico ad area, «Attività recente» con una colonna per giorno, «Per te» con la mappa delle ultime cinque settimane e «Utilizzo» con una linea per cifra. L'API dà `active_users_prev_30d` e `creates` per giorno (tenant) e `days` (gli ultimi 35 giorni della persona).
- La sidebar chiusa mostra un'icona per ogni gruppo della distribuzione e, se i nomi sotto le icone sono attivi, i nomi. La distribuzione predefinita ha «Social» al posto di «Com» e Meet non è più in un gruppo.
- Layout Studio 1.1.0 (mosaikit-plugins): ricerca larga, barra laterale più stretta, icone 3D su gruppi, cifre chiave e widget della Panoramica, banner con grafica 3D.

- La presenza delle persone vale per tutta la piattaforma: da quando la shell di un'organizzazione è aperta, gli altri membri vedono la persona online in ogni pagina e plugin, non solo dove è aperto un canale in tempo reale. Risulta offline appena la connessione cade (browser chiuso, uscita). La persona è assente dopo 5 minuti senza input (scrivere in una pagina di plugin conta) o con una scheda nascosta da 2 minuti, e di nuovo disponibile al primo input; con più schede è disponibile se lo è almeno una.
- Plugin: `msk.presence.get()` (`{ [userId]: 'available' | 'away' }`, chi non c'è è offline), `msk.presence.status(id)`, `msk.presence.onChange(fn)`, `msk.presence.live` e `msk.presence.supported`. Nessun permesso; una shell più vecchia dà `supported = false` e il plugin mantiene la propria logica. L'API dei plugin resta 1.
- Kernel: `GET /api/t/{t}/presence/stream?tab=<id>&status=<available|away>` (server-sent events: `presence`, `join`, `state`, `leave`, `closed`) e `POST /api/t/{t}/presence/state` `{ tab, status }`; qualsiasi membro dell'organizzazione, nulla viene salvato.

## 1.3.0

- Plugin: `msk.publicLink.get(id)`, `msk.publicLink.create(id, { expires_in_days?, password? })` e `msk.publicLink.revoke(id)`: una pagina (in particolare quella che sostituisce la finestra di condivisione, `[ui] share_page`) mostra, crea e revoca il link pubblico di un elemento. Valgono le regole della finestra: gestire l'elemento, permesso `share` del plugin, politica dell'organizzazione (link disattivati, durata massima); gli stessi eventi nel Log e la stessa notifica. L'indirizzo è dato una sola volta, da `create`. Non disponibile nei link pubblici né nei run.
- Una persona può creare al massimo 30 link pubblici in 10 minuti (la finestra e le pagine contano insieme).
- Kernel: `DELETE /api/t/{t}/resources/{id}/links` revoca tutti i link attivi di un elemento.
- Shell: nella Panoramica (Attività recente, Per te, La mia attività recente) e nel Log, un titolo scritto come link Markdown mostra solo il testo, e un titolo lungo senza spazi non esce più dalla scheda.

## 1.2.0

- Plugin: impostazioni del tenant. `[[config]] scope = "tenant"` (predefinito `"platform"`, come prima) è un'impostazione che ogni tenant sceglie per sé, con gli stessi tipi, segreto compreso; `edit = "<chiave di [[user_permissions]]>"` fa cambiare l'impostazione anche a chi ha quel permesso, oltre ai Tenant Manager. La shell mostra le impostazioni di ogni app come una sezione delle impostazioni del Tenant Manager (App); un segreto non torna mai a una pagina. La logica legge il valore del tenant che esegue il comando in `ctx.config` (`ctx.setting`). I valori stanno in `core.plugin_settings` (migrazione 0030, SQLite 0028); una chiave che esce dal manifesto è ignorata ma conservata, e si usa il valore predefinito dove un valore salvato non è più valido per il tipo. Ogni modifica va nel Log con le chiavi, mai un segreto.
- Plugin: `[ui] settings_page = "<posto>"` mostra una pagina del plugin come sezione delle impostazioni del Tenant Manager, in un frame con la stessa API delle altre pagine; `settings_edit = "<chiave di [[user_permissions]]>"` indica il permesso di chi può usarla. La pagina legge e scrive le impostazioni con `msk.settings.get()` e `msk.settings.set({ values?, secrets? })`.
- Le impostazioni del tenant sono sensibili: l'Administrator le vede in «Cosa chiede» e nei requisiti del plugin all'installazione. La pagina Plugin > Configurazione elenca solo le chiavi `scope = "platform"`.

## 1.1.2

- Plugin: una pagina o la logica può segnare come lette le notifiche della persona che riguardano un elemento o un luogo, così il pallino rosso si spegne quando il lavoro è fatto altrove: `msk.notifications.markRead({ resource?, at?, plugin? })` e `ctx.notify_done(&NoticeRef::resource(id).at(luogo))`. Le notifiche del proprio plugin sono sempre ammesse; quelle di un altro plugin richiedono `[permissions] notify_done = ["id.del.plugin"]`. Serve `resource` oppure `at`; si toccano solo le notifiche della persona stessa.

## 1.1.1

- File: una condivisione di un file o di una cartella può limitare lo **scarico**. L'app Documenti dichiara `actions = ["download"]` per `file` e `folder`; il kernel lo controlla quando serve il contenuto o lo zip. Limita solo una condivisione fatta con una lista di azioni: quelle fatte prima, e quelle semplici, continuano a scaricare; chi ha la scrittura, e il proprietario, scaricano sempre.
- Plugin: una `[[resources]]` senza campi e con `actions` nomina un tipo che il kernel tiene da sé (nessuna tabella è creata), così le sue condivisioni possono portare delle azioni.

## 1.1.0

- Plugin: una condivisione può portare delle **azioni** oltre al livello. `[[resources]] actions = ["download", "run"]` le dichiara per tipo di risorsa; l'API dei permessi (`PUT /resources/{id}/grants`) accetta `actions` accanto a `level` e le elenca; `resource.shares` le restituisce; la gestione le comprende tutte. La logica chiede `ctx.can_on(id, "download")`, e `resources().list_with_action(plugin, "download", ...)` / `resources.list` con `with_action` tiene gli elementi su cui chi chiama può agire. Un permesso su una cartella raggiunge ciò che contiene, come il livello. Un plugin che non dichiara nulla non vede cambiamenti.
- Plugin: una pagina scrive le condivisioni da sé: `msk.shares(id)`, `msk.setShare(id, { principal, level, actions? })`, `msk.removeShare(id, principal)`, e la logica `ctx.resources().set_share(...)` / `remove_share(...)` (operazioni host `resource.share_set`, `resource.share_remove`), con le regole della finestra (gestire l'elemento, permesso `share`, azioni dichiarate) e le stesse notifiche.
- Plugin: `[[tables]] write_actions = ["edit_metadata"]` permette a chi ha quell'azione in una condivisione di scrivere la tabella pur avendo solo la lettura della risorsa (`core.can_action(resource_id, action)` nelle policy, nei trigger SQLite e nell'SQL dei plugin); `insert_for` diventa facoltativo.
- Plugin: `msk.pickPrincipals({ kind?, exclude?, multiple?, title? })` apre un selettore di persone e gruppi dell'organizzazione e restituisce ciò che la persona ha scelto.
- Plugin: `[ui] share_page` sostituisce la finestra di condivisione della shell con una pagina del plugin (o di un altro, `<id plugin>/<posto>`) per le sue risorse: il pulsante Condividi e `msk.share` la aprono con `?resource=<id>`. Una distribuzione la imposta per un'app ufficiale con `[[plugin_labels]] share_page` (la `label` diventa facoltativa).
- Shell: le schede di «Per te» restano dentro la pagina, senza scorrimento orizzontale; i totali dei gruppi nella barra laterale sono badge con il numero centrato; un'app con notifiche non lette ha un pallino rosso nella barra, nel menu a comparsa e nel cassetto; l'etichetta di un gruppo chiuso mantiene il suo stile quando il gruppo ha notifiche non lette.
- Sviluppo: `cargo xtask dev --dist` trova i plugin ufficiali in `MOSAIKIT_PLUGINS_DIR` o in `mosaikit-plugins` accanto al checkout.

## 1.0.17

- Plugin: le righe dell'elenco del plugin e del singolo record (`msk.crud(...).list()` e `get()`) portano `visibility` (`private`, `shared`, `organization`, `public`), accanto a `shared` e `my_level`, lo stesso stato di `resources.list`; non serve una chiamata per riga per mostrare l'etichetta esatta. Un link pubblico non la porta.
- Distribuzioni: `[[plugin_labels]]` in `distribution.toml` dà a un'app ufficiale un altro nome nella barra laterale, nel titolo della pagina e nella ricerca, in ogni lingua, con un `[plugin_labels.i18n.<lingua>] label` facoltativo per una lingua; il manifest del plugin non si tocca. `mosaikit-product validate` lo controlla.
- Il profilo sviluppatore non parte su un database con tenant diversi da `dev` (riempirebbe di dati di prova dati veri); `developer_profile_allow_remote` lo permette.

## 1.0.16

- Condividere con tutti: ogni organizzazione ha il gruppo predefinito **Tutti i membri**, gestito dalla piattaforma (chi entra viene aggiunto, chi esce viene tolto; non si modifica né si elimina). La finestra di condivisione ha il pulsante «Condividi con tutti i membri» e `msk.share(id, { principals: [{ type: 'all' }] })` lo propone alla persona.
- Plugin: `ctx.resources().shares(id)` (operazione host `resource.shares`) legge con chi è condivisa una risorsa e i suoi link pubblici (mai il token), per chi la gestisce; le voci di `resources.list` portano `visibility` (`private`, `shared`, `organization`, `public`), lo stato della piattaforma, così un catalogo non ha bisogno di un secondo indicatore. `Directory::groups` segna il gruppo (`all_members`).

## 1.0.15

- La barra laterale della distribuzione predefinita raggruppa le app ufficiali in quattro gruppi: Informazioni, Lavoro, Com, Persone (`[[nav_groups]]` di `distribution.toml`, etichette in otto lingue; nessuna modifica al kernel).
- Amministratore: la tabella delle persone mostra il nome dell'organizzazione, non lo slug; le schede dei plugin mostrano una pillola «Firmato» al posto della riga della firma (chi ha firmato è nel suggerimento, e nell'elenco e nella pagina del plugin) e sono abbastanza larghe per tutte le loro etichette; i filtri del registro non si sovrappongono più.
- Gestore: la panoramica non si apre più con l'elenco delle app (le ha la barra laterale); le righe di «La mia attività recente» restano dentro la scheda.
- Condivisione: un link pubblico può essere creato senza scadenza quando l'organizzazione non limita la durata, e la finestra dice che il link non scade (o fino a quando funziona) e che funziona a ogni visita; il trasferimento della proprietà non finisce più con un messaggio d'errore quando il vecchio proprietario perde l'accesso: la finestra si chiude.
- La pagina di un plugin mostra una rotella con il suo nome finché non è caricata.
- Plugin: `ctx.directory().users_with(permission, q, limit)` elenca le persone dell'organizzazione che hanno un permesso del plugin (`[[user_permissions]]`) e `msk.share(id, { principals, level })` apre la finestra di condivisione con persone e gruppi già pronti: un flusso di revisione può offrire «condividi con i revisori» e il proprietario conferma in un passo. Stessi diritti della rubrica (`[permissions] directory = true`, Gestore o `share`).
- Profilo sviluppatore: dopo l'accesso il banner a tutta larghezza diventa un pulsante tondo arancione con l'icona dell'insetto («Profilo sviluppatore» come nome e nel suggerimento) nella barra in alto, accanto al selettore dell'organizzazione; è su ogni pagina e non si chiude, il suggerimento e un piccolo pannello portano l'avviso completo e il pulsante degli strumenti per sviluppatori. La pagina di accesso tiene il banner intero. Fuori dal profilo sviluppatore non cambia nulla.
- Sviluppo: `cargo xtask dev` crea l'Amministratore `admin` con la password `mosaikit` (era `admin-sviluppo`); vale per un database nuovo. Il desktop rilasciato parte già con `mosaikit` per `admin` e per l'utente dell'organizzazione di lavoro (`initial_password`).
- La Home di chi non è Gestore si chiama Panoramica, come quella dei Gestori e dell'Amministratore, con la stessa icona.
- Caricamento: la rotella dell'host copre la pagina di un plugin solo finché il plugin non è partito (`hello`); poi il plugin mostra la rotella standard del kit (`msk.busy(on)`, `msk.loading(promise)`, usata da `mountCrud` per il primo caricamento) mentre chiede i suoi dati, così nessuno aspetta davanti a una pagina vuota. Un plugin che dimentica di spegnerla non resta mai bloccato: si spegne a un errore non gestito.
- Navigazione, in più: la voce attiva della barra laterale ha una barra colorata sul bordo sinistro; un gruppo della barra chiusa ha un pallino rosso quando un'app del gruppo ha notifiche non lette; in Impostazioni › Navigazione app, gruppi e sottogruppi si trascinano (le frecce restano per la tastiera); l'Amministratore può segnare un gruppo «Mantieni questo gruppo in ogni organizzazione» (un'organizzazione che imposta i suoi gruppi lo ha comunque, per primo); un Gestore può guardare i gruppi della piattaforma, in sola lettura, accanto ai suoi.
- Navigazione: l'Amministratore (Sistema › Identità e aspetto › Navigazione) e un Gestore (Impostazioni dell'organizzazione, stesso punto) impostano i gruppi della barra laterale: gruppi e sottogruppi (un livello) con icona e nome in ogni lingua, e l'ordine delle app. Senza un valore l'organizzazione usa i gruppi della piattaforma, e la piattaforma quelli della distribuzione (`[[nav_groups]]`, che ora può avere `[[nav_groups.children]]`). Nella barra aperta un gruppo è un'intestazione con la sua icona e il numero di app, i sottogruppi sono rientrati; in quella chiusa un gruppo è un'icona con un menu di tutte le sue app. Politica del prodotto: `[locked] keys = ["nav.layout"]` la blocca.

## 1.0.14

- Brand di un prodotto: `tagline`, `login_message` e `footer` di `branding/brand.toml` si possono scrivere per lingua, come tabella (`[login_message]` con `en = "..."` e `it = "..."`) al posto di una sola stringa. La pagina di accesso mostra il testo della lingua della pagina, poi il testo semplice, poi `en`; un piè di pagina impostato nelle impostazioni della piattaforma prevale ancora. `validate` accetta entrambe le forme.

## 1.0.13

- Desktop di un prodotto: il file di configurazione prende il nome dell'eseguibile (`acme.exe` legge `acme.toml`, e la release include `acme.example.toml`); `mosaikit.toml` si legge ancora se non c'è il file con il nuovo nome, così un'installazione precedente funziona. `START.txt` e i commenti del file lo nominano. Non rinominati (nomi interni da cui dipendono i dati): `data/logs/mosaikit.log`, `data/database/mosaikit.db`, il database PostgreSQL `mosaikit`, i file delle release Docker e Kubernetes (`mosaikit.toml` dentro l'immagine).

- Desktop (Windows): all'avvio e alla chiusura non lampeggiano più finestre di console: ogni processo di supporto del programma (`initdb`, `pg_ctl`, `pg_dump`, `icacls`) gira nascosto. I sidecar erano già avviati nascosti.
- Desktop: solo «Open» del menu dell'icona (e il clic sull'icona) apre il browser; scegliere un'altra voce (Quit, Data folder...) non apre più una scheda.
- Il file con le credenziali iniziali del primo avvio si chiama `initial-credentials.txt` (era `credenziali-iniziali.txt`); il menu dell'icona apre ancora il vecchio file di un'installazione precedente.
- Un solo meccanismo per i testi dentro le pagine dei plugin: un plugin di lingua porta `lang/ui/<id del plugin>.json` (frase inglese e traduzione), il server lo invia con i testi della lingua (`ui` in `GET /api/languages/{code}`), la shell passa alla pagina del plugin la sua parte nel `context` (`texts`) e il plugin API ha `msk.t(frase, vars?)` e `msk.ownTexts(tabelle)`. Additivo e facoltativo; il plugin API 1 non cambia.
- Comandi pubblici che scrivono: `[[public_commands]]` accetta `write = true` e `[[tables]]` accetta `insert_for = "visitor"`; chi visita un link pubblico può allora aggiungere righe (una risposta a un modulo, un voto) alle tabelle pensate per i visitatori, solo per l’elemento del link e senza mai modificarne o cancellarne una; 10 chiamate al minuto per link, mostrato all’Amministratore come «aggiunge dati».
- Lingue scritte da destra a sinistra: la pagina prende la direzione (`dir`) dalla lingua (arabo, ebraico, persiano, urdu). I plugin di lingua ufficiali ora sono spagnolo, portoghese, francese, olandese, arabo, cinese e russo.
- Canali in tempo reale: un plugin con `permissions.realtime` apre un canale su una risorsa con `msk.realtime.open` (presenza, messaggi a tutti o a una persona, un piccolo stato per persona, su SSE e POST); il kernel si limita a inoltrare, non salva nulla.
- `permissions.media`: il frame del plugin può passare camera, microfono e schermo a un servizio che incorpora (con `frame_src`).
- `mountCrud` ha il tipo di vista `custom`, l'opzione `sort` e un handle con `reload()`; il plugin API ha un kit UI (toast, dialog, menu, popover, tag input, selettore persone, campo data, timeline, kanban, Markdown) e `MockHost::hook_with_previous` per provare gli hook.

## 1.0.12

- Correzione: `mosaikit-product build k8s` senza `--base-k8s` (1.0.11) scriveva i manifest Kubernetes con i segnaposto `{{id}}`, `{{image}}`... non risolti e senza lo script `initdb`, quindi `kubectl kustomize` falliva. Ora i manifest sono compilati con id, nome, versione, immagine e immagine PostgreSQL del prodotto, e il risultato è verificato con `kubectl kustomize` nei test.

## 1.0.11

- `mosaikit-product build k8s` non richiede più `--base-k8s`: i manifest Kubernetes del Base sono dentro il kit, quindi coincidono sempre con la sua versione. `--base-k8s <cartella>` li sostituisce ancora. I `[[sidecars]]` non hanno effetto su Kubernetes (un avviso lo segnala).

## 1.0.10

- I `[[sidecars]]` di `distribution.toml` ora funzionano per i prodotti costruiti con il kit: `mosaikit-product build desktop` copia gli eseguibili in `sidecars/<name>/` e scrive `sidecars.toml`, così l'applicazione desktop avvia un servizio Node, un server di mappe... prima del kernel e lo ferma dopo. Chiavi: `command`, `args`, `env`, `health`, `port`, `depends_on`, `restart`, `kind = "oneshot"`, `files`. `validate` avvisa se manca l'eseguibile; `build docker` e `build k8s` stampano un avviso (usare `[docker] compose_files`).

## 1.0.9

- `mosaikit-plugin dev`, `mosaikit-product dev` e `mosaikit-product test` accettano `--database postgres://…` (o `MOSAIKIT_DEV_DATABASE_URL`): il server di sviluppo gira su un database PostgreSQL di questo computer invece che su SQLite, per i plugin con `[requires] database = "postgres"` (PostGIS). La procedura è in `docs/devkit/data.md`.

## 1.0.8

- `mosaikit-plugin validate --strict` non dice più che `files_read` è inutilizzato quando la pagina del plugin chiama `msk.files.*` (si accetta un plugin la cui sola pagina legge l'area File di un altro plugin).
- `mosaikit-product test --run "<comando>"` esegue un comando del prodotto (i suoi test HTTP o nel browser) contro il prodotto avviato, con `MOSAIKIT_APP` e gli utenti di prova nell'ambiente: per provare un prodotto non serve nessun crate del kernel.
- `[docker] compose_files` e `copy` in `distribution.toml`: la release Docker prende i file compose del prodotto (servizi accanto) e li unisce al `compose.yml` generato tramite `.env`; `validate` controlla i percorsi.

## 1.0.7

- Un plugin con `files_read` può leggere il contenuto di un file dell'area File di un altro plugin: `msk.files.blob(id, source)` (la rotta `GET …/files/{id}/content?source=`), come già poteva elencarla, chiederne la dimensione e ottenere un ticket.

## 1.0.6

- Il log del kit Docker non mostra più un `ERROR` per la cartella vuota dei plugin in sviluppo: dice che non c'è niente da caricare.
- Il plugin creato da `mosaikit-plugin new` ha una pagina a elenco con il modulo dell'elemento in una finestra (si apre con «Nuovo» e quando selezioni una riga), lo stato come etichetta colorata e lo stato vuoto illustrato. `mountCrud` ha le opzioni `form: 'modal'` e `cell` per i plugin che vogliono lo stesso.
- La release Docker di un prodotto ha un `README.md` con cos'è la cartella, le credenziali predefinite di una nuova installazione, come recuperare il secondo fattore e la password, e dove leggere altro.
- La pagina di accesso di Keycloak in quella release ha l'aspetto della pagina di accesso del prodotto: una fascia con il nome, la frase e il logo del brand, il modulo a destra, i colori del brand.
- Il pulsante del tenant di esempio dice «Accedi con SSO» (diceva «Accedi con Sign in with Keycloak»).
- Un accesso tramite identity provider avviato a un indirizzo dell'app diverso da quello di `MOSAIKIT_URL` (per esempio `127.0.0.1` invece di `localhost`) ora lo dice, invece di «avviato in un altro browser».
- `mosaikit-product validate`, `dev` e `test` prendono da soli la Base del Dev Kit quando il prodotto tiene plugin ufficiali.

## 1.0.5

- `mosaikit-product build desktop` e `build docker` non richiedono più `--base`: senza, la Base è la versione del Dev Kit che usi, che esce insieme. `--base` resta per un'altra versione, una cartella o uno `.zip`.
- `cargo xtask docs` produce i manuali PDF (utente, installazione, sviluppatore, architettura), in inglese, e una presentazione PowerPoint di Mosaikit, con i vantaggi, l'ingombro misurato e una stima di tempi e costi risparmiati rispetto a partire da zero. Ogni release li allega.

## 1.0.4

- La pagina di accesso di Keycloak nella release Docker di un prodotto mostra il logo una volta sola, un titolo leggibile e la scheda a tutta larghezza.

## 1.0.3

### La piattaforma

- Un prodotto può creare al primo avvio un tenant d'esempio che accede tramite un identity provider: `[bootstrap.idp_demo]` in `distribution.toml` (tenant, issuer, client id, gruppi dei Tenant Manager e degli Utenti; il segreto del client è letto da una variabile d'ambiente, mai dal file). Non succede nulla nel profilo sviluppatore o se il tenant esiste.

### Il kit di sviluppo

- La release Docker di un prodotto può avviare anche Keycloak (`[docker] keycloak = true`, il valore predefinito di `mosaikit-product new`): un realm col nome del prodotto, una pagina di accesso con logo e colori del brand, tre persone di prova e il tenant d'esempio `idp-demo`, per provare subito l'integrazione con un identity provider tramite OpenID Connect. È una dimostrazione e richiede una base dalla 1.0.3: `validate` lo dice.

## 1.0.2

### Il kit di sviluppo

- `mosaikit-product` prende da solo la Base: `--base 1.0.2` (o `MOSAIKIT_BASE=1.0.2`) scarica una volta il kit desktop di quella release, lo verifica con il `SHA256SUMS` firmato e lo tiene in una cache (`MOSAIKIT_CACHE` la sposta). Per un prodotto basta il Dev Kit, come per un plugin. Con `--base <versione>` l'immagine Docker della base è `ghcr.io/mosaikit/mosaikit:v<versione>` da sola.
- La release firma insieme al Dev Kit anche il kit desktop della Base, ed è ciò che rende possibile quella verifica (le release precedenti non lo elencano: si usa il loro zip a mano).
- `mosaikit-plugin new` prende l'SDK e il pacchetto della UI dal kit in cui si trova lo strumento: niente `--kit`. Una build fallita di un plugin che chiede l'SDK al registro dice cosa cambiare.
- `mosaikit-product build` dice chiaramente quando un plugin di `include` non è né nei roots né nella base.
- I documenti sono rivisti per la via più breve a un plugin e a un prodotto: cosa scaricare (solo il Dev Kit), il brand di un prodotto (logo, favicon, icona, colori, testi) e l'immagine base pubblica.

## 1.0.1

### La piattaforma

- Il primo aggiornamento della piattaforma dopo la 1.0.0, fatto perché un prodotto possa essere provato su una base e poi spostato sulla successiva con i suoi dati. Non cambia nessun comportamento del kernel, della plugin API o della shell: un prodotto costruito per `>=1.0, <2` gira così com'è.

## 1.0.0

### Le distribuzioni

- Una distribuzione può raggruppare le app della barra laterale (`[[nav_groups]]` in `distribution.toml`: id, etichetta, icona, i plugin in ordine, etichette in altre lingue). La barra aperta mostra un'intestazione comprimibile per gruppo; quella chiusa mostra l'icona del gruppo e un menu con le sue app e le loro pagine. Le app che nessun gruppo elenca restano in fondo. Gli altri layout mantengono l'elenco piatto.
- Una distribuzione può includere dei sidecar (`[[sidecars]]` in `distribution.toml`): processi aggiuntivi accanto all'app. L'app desktop li avvia prima del kernel (con un messaggio di avanzamento, un tempo massimo e un errore chiaro se uno non parte), li riavvia secondo la loro politica, ne registra l'output e li ferma dopo il kernel; le release Docker e Kubernetes aggiungono un servizio per ciascuno. I loro indirizzi sono consentiti automaticamente per le richieste dei plugin.
- Un sidecar può essere un'attività una tantum (`kind = "oneshot"`, per esempio l'inizializzazione di un database): viene eseguita fino al termine prima che partano i sidecar che ne dipendono, e un errore o un tempo scaduto interrompono l'avvio mostrando la fine del suo log. Un sidecar può anche ricevere file della distribuzione (`files`, per esempio una configurazione) dove li aspetta, su desktop, in Docker e in Kubernetes.

### La shell

- La barra laterale ha uno stile più sobrio: niente linee di separazione né linee attorno alla voce selezionata (ha uno sfondo morbido e il colore di accento); in un gruppo le app sono rientrate sotto il titolo e le loro pagine un livello più in basso; le icone della barra chiusa sono equidistanti; i menu della barra chiusa mostrano l'icona di ogni voce; Panoramica e Impostazioni mantengono il nome breve anche con la barra aperta; nella barra chiusa i menu si aprono anche fermando il mouse su un'icona (quelle icone non mostrano il suggerimento sopra il menu; un menu aperto così non prende mai il focus della tastiera, e cliccando una voce il suo menu non si apre sopra la pagina).
- Le pagine pubbliche (link pubblici) possono ora essere incorporate per impostazione predefinita dai siti statici della stessa installazione, senza alcuna impostazione; i siti elencati in Impostazioni › Incorporamento si aggiungono, e nessun altro può incorporarle.

- Le liste e le schede rimaste con una riga spoglia quando sono vuote (le due liste di Gestione › In attesa, Home senza app, consumi, backup, log e widget della panoramica, membri di un gruppo) ora mostrano un'illustrazione con titolo e azione, in versione piccola dentro un widget o una sezione.
- La scheda Panoramica di un plugin sta nello schermo: le immagini a sinistra, le informazioni a destra (scorrono da sole solo se sono più lunghe dello schermo). Ogni plugin ufficiale ha ora due immagini realistiche.
- Una nuova interfaccia per ogni ruolo, in italiano e in inglese, con modo chiaro, scuro e automatico.
- La barra in alto la decide l'Administrator: logo e nome, ricerca, lingua, aiuto e modo.
- Temi: Mosaikit, Italia e Tessera, più i temi creati con l'editor dei temi, verificati per il contrasto
  (WCAG 2.1 AA). Alto contrasto per chi legge con fatica.
- Ricerca ovunque: pagine, app e gli elementi delle app che puoi vedere (Ctrl K).
- Aiuto: un tour guidato delle pagine principali, la guida, le novità e le scorciatoie da tastiera.
- Panoramiche a widget per ogni ruolo: le app in una striscia compatta, numeri rapidi, notifiche, attività recente, scadenze e, per l’Amministratore, le organizzazioni per spazio, le richieste e gli errori recenti.
- Le panoramiche riempiono la pagina senza buchi (una griglia fitta a quattro, due o una colonna). L’Amministratore vede una scheda per ogni app, con piccoli grafici di elementi e spazio, e un grafico dello spazio per app.
- Intestazioni, filtri e schede restano ferme. Le pagine che sono una lista o una tabella non scorrono per intero: la lista riempie la pagina e scorre al suo interno, con la riga di intestazione sempre visibile, e carica altri elementi scorrendo. Le pagine delle app hanno la stessa intestazione delle pagine di Mosaikit, e una pagina con sottosezioni (Sistema, Monitoraggio, Impostazioni, Utilizzo, Account, Gestione) mostra nell’intestazione sia la pagina sia la sottosezione scelta. L’elenco delle sezioni di una pagina resta fermo e scorre da solo. Un layout salvato è usato subito, senza ricaricare la pagina. La barra laterale scorre, chiusa o aperta, e mostra la barra di scorrimento solo sotto il mouse.
- Le liste e le tabelle lunghe si caricano una pagina alla volta, con il conteggio e «Carica altri» (o scorrendo), anche il Registro.
- Nelle liste lunghe che si caricano una pagina alla volta (Tenant, Persone, Elementi, Inviti, Cestino, il Registro e le liste delle app) i titoli delle colonne ordinano tutta la lista, non solo le righe già caricate: la prima riga è la prima o l'ultima di tutto. Una colonna che il server non può ordinare (un conteggio, un valore calcolato) è solo testo.
- Ogni tabella funziona allo stesso modo, nella shell e nelle app: la riga delle intestazioni resta ferma e scorrono solo le righe, i titoli delle colonne ordinano, un campo di filtro nell'intestazione cerca in ogni campo e altre righe si caricano quando si arriva in fondo. I plugin installati si vedono anche come schede (predefinito) o come tabella. La stessa tabella è usata dentro schede e finestre (i dati sotto i grafici, l'importazione da CSV e i suoi esiti, gli elementi di un backup, le estensioni di un plugin); le matrici dei permessi, i tipi di notifica e la capacità delle quote restano griglie ma con lo stesso aspetto, con riga delle intestazioni e prima colonna sempre in vista.
- In Contatti, Attività e Note il pannello con i dettagli compare solo quando apri un elemento o ne crei uno nuovo; altrimenti l’elenco usa tutta la larghezza.
- Le note sono post-it colorati: otto colori (leggibili in modo chiaro e scuro), scelti nell’editor o da un piccolo menu sulla nota, leggermente inclinati e dritti sotto il puntatore. Trascina l’angolo piegato, oppure premi Alt e i tasti freccia, per ridimensionare un post-it; la dimensione viene ricordata. La vista Elenco resta disponibile.
- Le note hanno tag tuoi, ciascuno con il proprio colore: creali, rinominali, cambia il colore ed eliminali dal pulsante Tag (eliminare un tag lo toglie dalle tue note), e filtra le note per tag.
- Le pagine e gli elenchi vuoti mostrano un’illustrazione con un titolo, una riga di spiegazione e i pulsanti di cosa fare, uguali nella shell (Tenant, Plugin, Gruppi, Richieste di accesso, Condivisioni, Cestino, Notifiche) e nelle app; un filtro senza risultati mostra un piccolo messaggio con il link per azzerarlo.
- Documenti: l'elenco e il pannello dei dettagli sono un unico blocco piatto; la barra dei file selezionati mostra solo le icone (il nome compare come tooltip); il pannello non scorre più in orizzontale; i PDF si vedono nel pannello e nel visualizzatore grazie all'app stessa, quindi funzionano in ogni browser. Le barre di scorrimento sono sottili come quelle di Mosaikit in tutte le app.
- Documenti: una cartella con molti file si apre subito: l'elenco e la griglia mostrano 100 elementi alla volta e gli altri arrivano scorrendo (in fondo il piè di lista dice «N di N elementi»). Ctrl+A, la selezione con Maiusc e i tasti freccia valgono per tutta la cartella.

### Persone e tenant

- Impostazioni su tre livelli: la piattaforma, il tenant e ogni persona. Ogni impostazione dice se è
  ereditata, personalizzata o gestita dalla piattaforma.
- Persone e permessi: profili di permesso, gruppi, inviti di persone di altri tenant e richieste di
  vedere o modificare un elemento, decise dal proprietario o da un Tenant Manager.
- Una password dimenticata si sostituisce con un link che vale una volta sola. Nella pagina di accesso, **Password dimenticata?** manda quel link all'indirizzo email dell'account.
- Ogni account locale ha un indirizzo email (obbligatorio quando lo si crea o lo si importa).
- Il tuo nome e la tua immagine: li cambi in Account › Profilo (il nome arriva dal provider di identità
  nei tenant che ne usano uno).
- Accesso tramite il provider di identità di un tenant (OIDC), accanto agli account locali; i gruppi del
  provider possono diventare gruppi del tenant.
- Quote dei tenant con i consumi, l'andamento e gli avvisi.

### Il tuo lavoro

- Notifiche nella campanella, per email e in un riepilogo giornaliero.
- Condivisioni e link pubblici di ogni elemento, il cestino per 30 giorni e il registro di quello che è
  successo.
- Plugin attivi o spenti per tenant, con estensioni che aggiungono campi, azioni e schede alle app.
- Chiavi dei servizi esterni: i plugin dicono quali servizi usano, e solo quelli compaiono.
- I siti statici possono mostrare un indirizzo web dentro Mosaikit (un sito che vieta l'incorporamento si apre in una nuova scheda), come schede o come elenco con miniature.
- I contatti sono schede con le iniziali di ogni persona e un pannello di lettura, le attività un elenco o una bacheca (in ritardo, aperte, fatte) con etichette di stato e una casella, le note schede che si aprono in un pannello di lettura prima di modificarle; su telefono il pannello copre l'elenco.

### Per chi scrive plugin

- Le pagine dei link pubblici possono fare di più. Un plugin può marcare un'impostazione `public = true` in `[[config]]` e la pagina la legge con `msk.publicConfig()` (mai un segreto: il manifest viene rifiutato), e può dichiarare `[[public_commands]]`, comandi che chiunque abbia un link pubblico può eseguire con `msk.publicCall(name, args)`. Girano in sola lettura, senza utente, sul solo elemento condiviso, senza segreti nelle impostazioni, con la chiave dell'organizzazione o della piattaforma e mai una personale, entro un limite di chiamate (30 al minuto per link, 300 per organizzazione) e un budget di calcolo più piccolo. L'Administrator li vede quando il plugin viene installato, e un Gestore deve attivare la nuova regola «Comandi pubblici» (disattivata di default) in Gestione › Impostazioni. L'autore del plugin non deve comunque restituire un segreto né prendere l'elemento dagli argomenti: vedi la pagina Sicurezza del kit di sviluppo. Sono aggiunte all'API 1 (nessuna nuova versione); un plugin che le usa richiede `[requires] mosaikit = ">=1.0"`.
- Un run può raggiungere altri plugin. Un plugin li elenca in `[permissions] run_targets` (lo vede l’Amministratore); lo stesso ticket nomina quei plugin con i loro comandi (solo quelli che ciascuno dichiara in `run_commands`), una pianificazione li nomina in `[[schedules]] targets` e il comando che avvia un run può chiedere il ticket con `runs.mint`. Ogni controllo è rifatto a ogni chiamata: il bersaglio deve essere ancora dichiarato, attivo nel tenant e usato dalla persona, i cui diritti sono gli unici in gioco. Usi, frequenza e durata sono condivisi da tutto il ticket e un ticket non ne emette altri.
- Una distribuzione può chiamare un plugin per conto di un run in background. La persona che avvia il run emette un **ticket di esecuzione** (`POST /api/t/{t}/run-tickets`) per un plugin, un elenco dei suoi comandi, un tempo breve (15 minuti di default, 60 al massimo), un numero di chiamate e, se serve, un elenco di risorse; il servizio lo riscatta a ogni chiamata (`POST /api/run/{ticket}/call/{plugin}/{command}`) senza sessione. Un plugin elenca i comandi che un run può chiamare in `[permissions] run_commands` (mostrati all'Amministratore quando il plugin viene installato); il comando gira come la persona con i suoi permessi al momento della chiamata, vede `ctx.on_behalf()`, e con un elenco di risorse è il database stesso a non mostrargli altro. Il token non viene mai salvato, un ticket può essere revocato dalla persona, da un Tenant Manager o dal servizio, e ogni emissione e chiamata è nel Registro. L'autore del plugin non deve comunque restituire più di quanto serve al run: vedi la pagina Sicurezza del kit di sviluppo. È un'aggiunta all'API 1 (nessuna nuova versione); un plugin che la usa richiede `[requires] mosaikit = ">=1.0"`.
- Un plugin può cercare tra le persone e i gruppi del tenant. `[permissions] directory = true` gli dà `ctx.directory().users(q, limit)` e `.groups(q, limit)` nella logica e `msk.directory.search({ kind, q, limit })` nella pagina, per un selettore suo (un assegnatario, un revisore). Può usarlo solo un Tenant Manager o chi può condividere nel plugin; la risposta è `{ id, username, name }` dei membri attivi del tenant corrente (mai un'email) o `{ id, name }` dei suoi gruppi, al massimo 50 righe; è rifiutato nei link pubblici e nei run, limitato, e il Registro riceve un evento al minuto senza testo cercato né righe. L'Amministratore lo vede quando il plugin viene installato. Il plugin non deve salvare né inoltrare l'elenco oltre quanto serve all'editor a schermo: vedi la pagina Sicurezza del kit di sviluppo. È un'aggiunta all'API 1 (nessuna nuova versione); un plugin che la usa richiede `[requires] mosaikit = ">=1.0"`.
- Un plugin può cambiare la barra superiore per una risorsa a pagina intera. `msk.band.set({ search, mode, presence, comments })` chiede alla shell di togliere la ricerca, mostrare un interruttore Vista | Modifica (o «Sola lettura» se la persona non può modificare), le persone connesse (tre avatar e «+N») e un pulsante dei commenti; la shell controlla tutto ciò che la pagina invia, non lascia mai a un plugin nascondere tenant, campanella, aiuto o menu della persona, e restituisce la barra alla chiusura della pagina. Non serve alcun permesso. Un'aggiunta all'API 1 (nessuna nuova versione); un plugin che la usa richiede `[requires] mosaikit = ">=1.0"`.
- L'API dei plugin ha una versione: **API 1**. Il manifest dichiara per cosa è stato creato un plugin: `[requires] mosaikit = ">=1.2, <2"` (le versioni di Mosaikit con cui funziona) e `[requires] api = 1`. Un plugin fuori dall'intervallo, o creato per un'altra API, non si installa: un solo messaggio chiaro indica l'intervallo e la versione di Mosaikit, e Plugin › Aggiornamenti mostra lo stesso motivo accanto alla versione che non si può installare. Le vecchie chiavi `abi` e `min_kernel` funzionano ancora per una versione maggiore (un plugin caricato dalla sua cartella in sviluppo registra un avviso); `[contribution]` è facoltativo. Rilascia questo Mosaikit prima del primo plugin che usa `[requires]`: quelli più vecchi rifiutano la tabella.
- La UI di un plugin e la shell concordano la versione dell'API all'apertura della pagina (`msk.api`, `API_VERSION`): un plugin creato per un'API più recente di quella della shell viene rifiutato con il codice `incompatible_api` e la persona è invitata ad aggiornare Mosaikit.
- Un errore della logica può portare un codice suo (`Error::coded("invoice_locked", "...")` nell'SDK); arriva alla UI del plugin come `BridgeError.code`, e i codici sono tipizzati (`ErrorCode`).
- `mosaikit-plugin-sdk` e `@mosaikit/plugin-api` hanno una versione propria (1.0.0), un registro delle modifiche e un README. Il pacchetto UI elenca le esportazioni una per una e tiene private le parti interne; l'SDK nasconde la sua infrastruttura (`Ctx` è `#[non_exhaustive]`). L'evento `theme` è deprecato a favore di `context`. Regola di deprecazione: un elemento deprecato resta per una versione maggiore, è segnato e registrato in sviluppo, e viene tolto nella successiva. Le funzioni che nessun plugin ufficiale usa ancora sono segnate come sperimentali nel documento di architettura.
- Nuovo permesso del manifest `[permissions] script_eval = true` (predefinito false): solo la UI di quel plugin riceve `'unsafe-eval'` e `'wasm-unsafe-eval'` in `script-src` e `worker-src`, per i motori che compilano codice a runtime. La shell, i contenuti, i link pubblici e ogni plugin che non lo dichiara mantengono la policy rigida; l'Administrator lo vede in «Cosa richiede» del plugin come permesso sensibile.
- Un plugin può chiamare un servizio esterno con la chiave impostata da un Administrator: `http.fetch` accetta una `key` (un servizio di `[[service_keys]]`) e l'host la aggiunge come bearer token; l'indirizzo può essere quello impostato in Chiavi dei servizi esterni (`address = true`). Le richieste dei plugin passano dalla stessa protezione dell'anteprima delle pagine (solo indirizzi pubblici). L'SDK ha `ctx.http().fetch_with_key(...)`.
- Note traduce una nota con un servizio di traduzione (Traduci la nota, sotto la nota), come esempio.
- I pulsanti distruttivi dei plugin (Elimina) restano ben leggibili in modalità scura, come nella shell. Note 0.5.0 mostra nell'intestazione la pagina aperta (Note › Le mie note).
- La brochure del manifest (descrizione, immagini, autore, licenza, link) appare come pagina completa nel dettaglio del plugin; i plugin ufficiali ora hanno immagini e testi.

- `mountCrud` può disegnare da sé gli elementi (`views`: elenco, schede o bacheca, con un selettore) accanto a un pannello di dettaglio e a un pannello di lettura (`reader`); `avatar`, `chip` ed `el` sono funzioni condivise.
- La logica di un plugin conosce i gruppi della persona che la chiama (`ctx.groups`).
- La logica può notificare la persona che la chiama, o le persone che vedono uno dei suoi elementi,
  con la nuova operazione `notify` dell'host (`[permissions] notify = true`, `ctx.notify` nell'SDK).

### La piattaforma

- Chi installa può aprire ai plugin che lo dichiarano un servizio della rete privata: `allow_private_fetch_hosts = ["host:porta"]` in `mosaikit.toml` (solo voci esatte). Tutto il resto resta protetto.
- Una distribuzione può precompilare le impostazioni dei plugin (segreti compresi) e le chiavi di piattaforma dei servizi esterni con `[[plugin_settings]]` e `[[service_key_values]]`, da `env:NOME` o `file:PERCORSO`. Si applicano una sola volta, solo se non ancora impostate, e non sovrascrivono mai la scelta di un Amministratore.

- Gli Administrator hanno un'email obbligatoria e unica. La cambiano da Account (password attuale e secondo fattore); nome ed email di un altro Administrator si cambiano da Sistema › Administrator.
- Sistema › Email dice che cosa manca e come configurarla, con un'impostazione pronta per un server di prova locale (Mailpit nell'ambiente di sviluppo).

- Tenant con un periodo di prova, archiviati o eliminati, esportati e importati di nuovo.
- Backup ogni giorno, con il ripristino di un tenant intero o di un singolo elemento.
- Modalità manutenzione, anche programmata, con un avviso per tutti.
- Monitoraggio di servizi, prestazioni, errori e capacità, con avvisi.
- Una nuova lingua è un plugin: una volta installato compare nei menu delle lingue. Il plugin dello spagnolo ora traduce tutta l'interfaccia e i testi di ogni plugin ufficiale.
