# Mosaikit — Guida per chi lavora in un'organizzazione

Questa guida è per chiunque acceda a un'organizzazione per lavorare con le sue app. Quello che fanno il Tenant
Manager e l'Administrator è in [tenant-manager.md](tenant-manager.md) e [administrator.md](administrator.md).

Le etichette sono quelle dell'interfaccia italiana; quella inglese ha gli stessi posti.

## Accesso

1. Apri l'indirizzo di Mosaikit.
2. In **Organizzazione** scegli la tua organizzazione (è già scelta quando ce n'è una sola, o quando l'indirizzo finisce
   con `#/login/<tenant>`).
3. Poi, secondo l'organizzazione:
   - **Utente** e **Password**, poi **Accedi**. **Ricordami su questo dispositivo** ti tiene dentro per
     alcuni giorni (quanti lo decide l'Administrator; l'opzione può mancare).
   - oppure **Accedi con …** (il provider di identità della tua organizzazione): la password la chiede il
     provider, mai Mosaikit. Torni dentro già autenticato.
4. Troppe password sbagliate bloccano l'accesso di quell'account per alcuni minuti.

**Ospite in altre organizzazioni.** Accedi sempre alla tua organizzazione di *appartenenza*. Se sei stato invitato in altre
organizzazioni, passa dall'una all'altra con il nome dell'organizzazione in alto a sinistra: il cambio non chiede un nuovo
accesso.

**Password dimenticata.** Nella pagina di accesso scegli l'organizzazione e clicca **Password dimenticata?**:
scrivi il tuo utente o il tuo indirizzo email e **Invia il link**. Se esiste un account con quei dati, al suo
indirizzo email arriva un messaggio con un link per scegliere una nuova password; il link vale una volta
sola, per 48 ore, e una richiesta più recente annulla i link precedenti. La pagina risponde allo stesso modo
qualunque cosa scriva (non dice mai se un account esiste). Se l'installazione non può inviare email, la
pagina lo dice: chiedi invece un link al Tenant Manager della tua organizzazione di appartenenza. Chi accede con un
provider di identità non ha una password in Mosaikit: la pagina del sua organizzazione rimanda al recupero del
provider.

**Lingua e tonalità** si scelgono già nella pagina di accesso (in alto a destra). Inglese e italiano sono incorporati:
la pagina di accesso, la shell e ogni app ufficiale sono disponibili in entrambe le lingue. Le altre lingue (spagnolo,
francese, portoghese, olandese, russo, cinese, arabo) compaiono nel menu quando l'Administrator ha installato il loro
plugin di lingua.

## La shell

| Dove | Cosa |
|---|---|
| **Sidebar** (a sinistra) | **Panoramica** (la Home) e le app che puoi usare. Il pulsante in cima alla barra la apre o la chiude (solo icone, oppure icone e nomi). |
| **Organizzazione** (in alto a sinistra) | L'organizzazione in cui sei; se ne hai più di una, un menu per cambiare (**Appartenenza**, **Ospite in**). |
| **Cerca** (in alto al centro) | Pagine, app e gli elementi che puoi vedere. Anche con `Ctrl K` o `/`. |
| **Lingua**, **Tonalità** | La lingua dell'interfaccia (inglese e italiano, più le lingue installate dall'Administrator); tonalità chiara, scura o automatica e **Alto contrasto**. |
| **Assistente** (icona con le scintille) | Apre l'assistente AI in un pannello a destra (vedi *Assistente AI*). C'è solo quando l'assistente è configurato per la tua organizzazione. |
| **Aiuto** (?) | **Tour guidato di questa pagina**, **Guida di Mosaikit**, **Informazioni su Mosaikit …** (con la versione), **Scorciatoie da tastiera**. Un pallino sul pulsante indica che c'è un tour di questa pagina da vedere. |
| **Campanella** | Le tue notifiche (vedi sotto). |
| **Menu della persona** (il tuo nome) | **Account**, **Notifiche**, **Richieste di accesso**, **Cestino**, **Esci**. |

La disposizione di queste parti dipende dal **layout** scelto dall'Administrator o dal Tenant Manager (barra di
icone, sidebar, griglia di app, aree o schede); le parti e l'ordine della tastiera sono gli stessi. Il primo
punto di sosta con Tab di ogni pagina è **Vai al contenuto**. Un'app con più pagine le mostra sotto il suo nome
nella navigazione: apri la freccia accanto. Sul telefono il pulsante del menu apre un cassetto (o una griglia di
app e pagine) con tutte.

Alcuni di questi possono mancare: cosa mostra la barra in alto lo decide l'Administrator. Quando **Aiuto**
non è nella barra, le sue voci sono nel menu della persona.

**Quando il server non risponde** (un aggiornamento, un riavvio) la pagina dice *Il server non risponde.
Riprovo…* e torna da sola.

## Home

La **Home** è la prima pagina della sidebar (la sua voce si chiama **Panoramica**). È disegnata per te, non per
tutta l'organizzazione:

- Una fascia con un saluto (*Buongiorno*, *Buon pomeriggio* o *Buonasera*, e il tuo nome), la riga *Ecco la tua
  settimana in <organizzazione>.* e due pulsanti: **Apri <prima app>** e **Tutte le notifiche**.
- Quattro schede: **Elementi tuoi** (con lo spazio che occupano e un piccolo grafico della tua attività negli ultimi
  7 giorni), **Notifiche non lette** (un clic le apre), **Condivisi da me** e **Condivisi con me** (con **Miei link
  pubblici attivi** e le loro visite).
- **Riprendi da dove eri rimasto**: gli elementi che hai creato o modificato per ultimi. **La mia settimana**: i
  prossimi sette giorni, a partire da oggi, con il numero di elementi in scadenza ogni giorno (quelli già in ritardo
  sono contati a parte); senza scadenze dice *Niente in scadenza questa settimana*. **Per te**: le tue ultime
  notifiche, con **Tutte le notifiche**. **La mia attività recente**: le tue ultime azioni.
- **Le tue app**: una scorciatoia per ogni app dell'organizzazione, con il numero dei tuoi elementi al suo interno.
- **Condivisi da me** elenca cosa hai condiviso, con chi e quanti link pubblici. **Revoca tutto** toglie
  ogni condivisione e link pubblico di un elemento (l'elemento resta tuo).

## App ed elementi

Ogni app si apre nella shell (Note, Attività, Contatti, File, Mappe, Siti statici… secondo l'organizzazione).
**Siti statici** mostra i siti come **schede** (predefinito, con una miniatura) o come **elenco** (pulsanti a
destra della barra). Un sito è un **archivio zip**; la miniatura la puoi caricare tu, altrimenti mostra un
segnaposto. Un link a un sito esterno si crea nei **Segnalibri**: un segnalibro si apre in una nuova scheda o
dentro Mosaikit, in un riquadro dell'area dei contenuti, come scegli per ciascuno; un sito che vieta di essere
incorporato (X-Frame-Options o `frame-ancestors` di una CSP) viene riconosciuto a ogni apertura e si apre in
una nuova scheda. Quando salvi un segnalibro, il titolo e l'immagine del sito (`og:image`, o la prima immagine)
completano ciò che hai lasciato vuoto. I siti creati da un indirizzo web con una versione precedente restano nei
**Siti statici**, si aprono in una nuova scheda e un banner offre di scaricarli nel formato di importazione dei
Segnalibri. Cosa
puoi fare in un'app dipende dal tuo **profilo di permesso**: alcune persone possono solo leggere, altre
anche creare, eliminare o condividere. Quando qualcosa non è permesso, l'app lo dice.

Alcuni elementi hanno campi, pulsanti o schede in più aggiunti da un'**estensione** (per esempio *Revisione
delle note* aggiunge *Revisionata*, *Segna come revisionata* e una scheda **Revisione** alle note).

Quando una quota dell'organizzazione è esaurita, le app rifiutano nuovi elementi o file e lo dicono; non viene
cancellato niente.

## Condividere un elemento

Apri l'elemento nella sua app e scegli **Condividi**.

1. **Persone e gruppi dell'organizzazione**: cerca una persona o un gruppo, scegli il **Livello** e **Condividi**.
   - **Visualizzazione**: vede il contenuto.
   - **Modifica**: modifica il contenuto.
   - **Gestione**: condivide, sposta, elimina.
2. **Con chi è condiviso** elenca chi ha accesso; cambia il livello o **Revoca**.
3. **Link pubblico (sola lettura)**: un link che chiunque può aprire senza accedere. Il link è un **Link permanente** di default (non scade mai); disattiva l’opzione per scegliere la **Scadenza
   (giorni)** (il campo dice *al massimo N* quando il Tenant Manager ha fissato una durata massima) e, facoltativa, la **Password**, poi **Crea link**. *Il link si vede solo adesso*: copialo
   subito. L'elenco **Link pubblici** mostra quando è stato creato, quando scade e le visite; **Revoca** lo
   chiude. Se l'organizzazione ha spento i link pubblici, la finestra lo dice.
4. **Proprietà**: cedi l'elemento a un'altra persona (**Trasferisci**).

Le persone fuori dall'organizzazione devono prima essere invitate dal Tenant Manager.

La persona con cui condividi riceve una notifica con il link all'elemento.

## Revisione delle pubblicazioni

Se i Tenant Manager hanno acceso **Rivedi le pubblicazioni prima che vadano nella Home** (Impostazioni dell'organizzazione › Condivisione), attivare **Chiunque, elencato nella Home** non pubblica subito l'elemento: **lo chiede a un revisore**. L'elemento resta privato e la finestra di condivisione mostra **Richiesto**; **Ritira la richiesta** la annulla.

- Un revisore trova le richieste in **Revisioni** (la voce indica quante sono in attesa). Ognuna dice cos'è, chi l'ha chiesta e cosa diventa pubblico. **Approva** mette l'elemento nella Home; **Rifiuta** richiede un motivo, che l'autore legge nella finestra di condivisione e può correggere prima di chiedere di nuovo.
- I Tenant Manager rivedono sempre. Possono aggiungere persone e gruppi come revisori e scegliere se l'autore può decidere la propria richiesta (di default deve farlo un altro revisore).
- Un elemento approvato e poi modificato resta pubblico, e una nuova richiesta segnata **Modificato dopo l'approvazione** attende un revisore.
- **Decise** elenca tutto ciò che è stato deciso, con chi, quando e perché. I Tenant Manager vedono anche **Tutto il pubblicato**, dove un elemento si può togliere in via eccezionale. Chi non è revisore vede solo **Le mie richieste**.

## Scheda dei metadati

Ogni elemento ha una **scheda dei metadati**: descrizione, parole chiave, licenza, contatto, date, lingua e l'area che copre, più i campi aggiunti dalla sua app. Apri **Metadati** nel menu dell'elemento nella Home per compilarla. I visitatori della Home leggono la **versione pubblica**, copiata quando l'elemento viene pubblicato o una sua modifica viene approvata: ciò che stai ancora scrivendo non è mostrato. Se l'app segna un campo come obbligatorio, l'elemento non si pubblica finché non è compilato.

## Chiedere l'accesso a un elemento

Se apri l'indirizzo di un elemento che non puoi vedere, la pagina dice **Non puoi vedere questo elemento**.

1. Scegli **Visualizzazione** o **Modifica** in **Accesso**, scrivi un **Messaggio (facoltativo)**.
2. **Invia la richiesta**.

Decide il proprietario, o un Tenant Manager; ricevi una notifica con la risposta. Quando è approvata, lo
stesso indirizzo apre l'elemento.

Se possiedi elementi, le richieste degli altri arrivano nella campanella; menu della persona › **Richieste
di accesso** apre **Richieste di vedere o modificare i tuoi elementi**: **Approva** o **Rifiuta**.

## Notifiche

La campanella mostra un numero quando arriva qualcosa di nuovo (inviti, condivisioni, richieste di accesso,
avvisi, messaggi delle app), senza ricaricare la pagina.

- Nel pannello: **Accetta** / **Rifiuta** un invito, **Segna tutte come lette**, l'ingranaggio (preferenze)
  e **Vedi tutte**.
- **Vedi tutte** apre la pagina **Notifiche**: **Tutte** / **Non lette**, **Tipo**, **Periodo**, ricerca;
  seleziona le righe per **Segna come letta**, **Segna come da leggere** o **Elimina**.

Quali notifiche arrivano anche **per email** si sceglie in **Account › Notifiche**.

## Cestino

Quello che elimini va nel **Cestino** (menu della persona), non sparisce subito.

- Ci resta per un certo numero di giorni (30, se l'Administrator non l'ha cambiato), poi viene eliminato
  definitivamente.
- Finché è nel cestino nessuno lo vede e i suoi link pubblici non funzionano.
- **Ripristina** lo riporta indietro con le sue condivisioni, i link pubblici e i file.
- **Elimina definitivamente** e **Svuota il cestino** non si possono annullare.
- Vedi quello che possiedi o che hai eliminato; il Tenant Manager vede tutto il cestino dell'organizzazione.

Gli elementi nel cestino contano nelle quote dell'organizzazione finché non vengono eliminati definitivamente.

## Account

Menu della persona › **Account**. Sezioni:

| Sezione | Cosa trovi |
|---|---|
| **Profilo** | La tua **Immagine** (SVG, PNG o WebP, al massimo 512 KB: la vedono le persone delle tue organizzazioni) e il tuo **Nome visualizzato**, che cambi tu; utente e organizzazione di appartenenza. L'email la cambia il Tenant Manager della tua organizzazione di appartenenza (un Administrator cambia la propria da qui: **Email › Cambia email**, con la password attuale e, se attivo, un codice dell'app di autenticazione). In un'organizzazione che accede con un provider di identità il nome arriva dal provider. |
| **Accesso e sicurezza** | **Cambia password** (attuale, nuova, ripeti; sotto il campo si vede la regola dell'organizzazione). Cambiarla chiude le altre sessioni. In un'organizzazione che accede con un provider di identità qui non c'è la password: la gestisce il provider. |
| **Notifiche** | **Cosa ricevo**: per ogni tipo, nell'app e per **Email** (**Mai**, **Subito**, **Un riepilogo al giorno**); il tuo **Indirizzo email**. |
| **Aspetto e lingua** | **Tonalità** (**Chiaro**, **Scuro**, **Automatico (come il sistema)**), **Alto contrasto**, **Lingua** (inglese, italiano e le lingue installate dall'Administrator), **Sidebar** (**Aperta all'avvio**) e **App nella sidebar** (quelle tolte restano nella Home e nella ricerca). Il tema lo sceglie chi gestisce l'organizzazione. |
| **Le mie organizzazioni** | La tua organizzazione di appartenenza e le organizzazioni in cui sei ospite, con il tuo ruolo; **Apri** una. |
| **Consumi** | **Elementi tuoi** e lo spazio che usi; **Quanto resta nell'organizzazione** quando l'organizzazione ha delle quote. |
| **Chiavi** | Le tue chiavi personali dei servizi esterni usati dai plugin installati (ognuna dice quali plugin la usano): valgono solo per te, e dopo il salvataggio si vedono solo le ultime quattro cifre. |

Le tue preferenze ti seguono su ogni dispositivo.

## Compilare i moduli

In ogni modulo della shell un campo da compilare ha un asterisco (\*) dopo il nome, e il modulo dice *I campi
contrassegnati con \* sono obbligatori.* Mentre scrivi non compare nessun errore: il testo rosso sotto un campo
(*Campo obbligatorio*, un indirizzo email sbagliato, una password troppo corta, *Le due password non coincidono*)
compare quando esci dal campo o, al più tardi, dopo il primo tentativo di invio, e il cursore va al primo campo da
correggere. Dove una persona sceglie la password per un'altra (un nuovo account, una nuova password) una barra sotto il
campo mostra la **Robustezza della password** (**Debole**, **Discreta**, **Buona**, **Forte**) mentre scrivi; è un
suggerimento, conta la regola dell'organizzazione (lunghezza minima).

## Ricerca

Premi `Ctrl K` o `/` (oppure fai clic sulla casella di ricerca) e scrivi.

- I risultati sono raggruppati: **Tutto**, **Pagine**, **App** e una pillola per ogni app con il numero di
  risultati.
- Gli elementi si trovano dal titolo e dal testo dei campi, anche dall'inizio di una parola.
- Trovi solo quello che puoi vedere: gli elementi non condivisi con te, quelli nel cestino e le app spente
  non compaiono.
- Frecce per spostarti, `Invio` per aprire, `Esc` per chiudere. Con il campo vuoto: **Ricerche recenti**.

## Assistente AI

Una chat in cui chiedi a parole tue dei tuoi dati e di Mosaikit, e fai preparare delle cose. È l'app **Assistente AI**
(gruppo **Lavoro** della sidebar) e l'icona con le scintille nella barra in alto, che la apre in un pannello a destra di
qualsiasi pagina. L'icona c'è solo quando l'app è attiva nella tua organizzazione e l'Administrator ha scelto un modello
linguistico; finché non è così l'app dice *L’assistente non è configurato*.

- **Aprire e chiudere**: l'icona con le scintille (**Apri l'assistente**), oppure **Chiudi l'assistente** / `Esc`. Una chat
  in corso resta mentre il pannello è chiuso; il pannello si chiude quando apri un'altra organizzazione.
- **Chiedere**: scrivi nella casella in basso o scegli uno dei suggerimenti di una chat vuota (*Come sta andando il mio
  tenant?*, *Quali app sono attive nel mio tenant?*…). `Invio` invia, `Maiusc` `Invio` va a capo, la casella cresce fino
  a circa otto righe. La risposta compare parola per parola; **Interrompi** la ferma.
- **Passi**: quando l'assistente cerca qualcosa mostra una riga *Ho usato: <app> › <cosa>*; **Dettagli** mostra cosa ha
  chiesto e cosa ha ottenuto.
- **Le modifiche vengono solo proposte.** Per creare o cambiare un elemento l'assistente mostra una **Modifica proposta**:
  l'app, cosa fa e i valori a parole. Non succede niente finché non premi **Controlla ed esegui**: la piattaforma mostra
  allora gli stessi valori nella sua finestra, **Conferma** esegue e annullare non esegue nulla; **Scarta** lascia cadere
  la proposta.
- **Vede solo quello che vedi tu.** Ogni domanda gira con i tuoi diritti: gli elementi non condivisi con te non si
  trovano mai e non puoi fargli fare ciò che non puoi fare. I numeri dell'intera organizzazione (KPI) sono per i Tenant
  Manager; a chiunque altro l'assistente dice che non può.
- **Chat**: **Nuova chat** ne avvia una; **Chat** elenca quelle salvate, dalla più recente, da aprire, **Rinomina** o
  **Elimina** (dopo una conferma). Una chat viene salvata dopo la prima risposta ed è privata, solo tua.
- **File**: **Allega file** (+), trascina un file sulla casella o incolla un'immagine. Immagini, PDF e file di testo, al
  massimo quattro per messaggio (5 MB per un'immagine, 10 MB per un PDF, 200 KB per un file di testo); per descrivere
  un'immagine il modello deve poterla vedere.
- **Dettatura**: il microfono (**Parla**) trasforma la voce in testo e lo invia quando smetti di parlare. Funziona in Chrome
  e Edge, su https o su localhost; il browser invia l'audio al proprio servizio vocale e il pulsante è nascosto se il
  browser non ne ha uno. Se il microfono è rifiutato, un messaggio dice come consentirlo per il sito.
- **Modello**: quando è consentito più di un modello, un selettore sta accanto al pulsante di invio; la scelta resta nel
  browser. Tutti possono usare il predefinito e i modelli consentiti dall'Administrator (i Tenant Manager, tutti quelli del
  provider).
- **Limite**: ogni persona ha un numero di richieste all'ora; quando lo raggiunge l'assistente lo dice e riprende a
  funzionare più tardi.
- **Client AI esterni**: **Token e impostazioni** (nell'assistente) ti permette di creare un token personale per usare gli
  stessi strumenti da un client esterno come Claude Desktop, solo con i tuoi diritti. Il token è di sola lettura salvo che
  spunti **Può modificare i dati**, si vede una sola volta (copialo subito) e si revoca lì con **Revoca**. I dettagli sono
  nella guida del Tenant Manager.

## Scorciatoie da tastiera

Fuori dai campi in cui si scrive (`?` mostra l'elenco):

| Tasti | Cosa fa |
|---|---|
| `Ctrl` `K` o `/` | Cerca ovunque |
| `?` | Scorciatoie da tastiera |
| `G` poi `H` | Vai alla Home |
| `G` poi `N` | Vai alle notifiche |
| `G` poi `A` | Vai al tuo account |
| `G` poi `T` | Vai al cestino |

## Aiuto e Informazioni

Il menu **Aiuto** (?) ha quattro voci:

- **Tour guidato di questa pagina**: un tour della pagina in cui sei (non tutte le pagine ne hanno uno; allora la voce è
  spenta).
- **Guida di Mosaikit**: queste guide dentro l'app, a partire da quella del tuo ruolo. Se l'Administrator ha impostato un
  indirizzo per la guida, si apre quell'indirizzo in una nuova scheda.
- **Informazioni su Mosaikit …** (con la versione, per esempio *Informazioni su Mosaikit 1.4.1*): una finestra con il nome del
  prodotto e, sotto, *Versione …*; quando Mosaikit è la base di un altro prodotto dice *Versione 2.0, basato su Mosaikit
  1.4.1* e mostra la licenza e il testo di quel prodotto. Sotto c'è **Novità della versione …**: le note di questa
  versione, in un'area scorrevole.
- **Scorciatoie da tastiera**: l'elenco nella sezione precedente.

## Accessibilità

- L'interfaccia segue le WCAG 2.1 AA: funziona con la tastiera e con i lettori di schermo, e ogni tema è
  verificato per il contrasto.
- **Alto contrasto** (Account › Aspetto e lingua, oppure il menu della tonalità nella barra in alto) scurisce
  testi e bordi, ispessisce l'indicatore del fuoco e sottolinea i link, con ogni tema; anche le app lo
  seguono.
- Il **Tour guidato di questa pagina** (Aiuto) spiega le pagine principali passo per passo; funzionano
  **Avanti**, **Indietro**, **Salta il tour**, le frecce e `Esc`.
