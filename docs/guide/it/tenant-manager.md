# Mosaikit — Guida per il Tenant Manager

Il Tenant Manager gestisce un'organizzazione: le sue persone, i gruppi e i permessi, quali plugin sono attivi, le
condivisioni, i consumi e le impostazioni che la piattaforma lascia personalizzare all'organizzazione. Tutto quello
che una persona fa nelle app è in [user.md](user.md); il lato della piattaforma è in
[administrator.md](administrator.md).

Un Tenant Manager ha tutti i permessi in tutti i plugin attivi nell'organizzazione.

## La tua sidebar

- **Panoramica dell'organizzazione**: la tua Home, vedi *La panoramica dell'organizzazione* più sotto.
- **App**: le app dell'organizzazione, come per tutti.
- **Gestione dell'organizzazione**: **Gestisci**, **Plugin**, **Condivisioni**, **Consumi**, **Registro**.
- **Impostazioni dell'organizzazione** in fondo.

Le pagine di Gestione dell'organizzazione sono riservate: chi altro ne apre l'indirizzo legge *Riservato ai Tenant
Manager*.

## La panoramica dell'organizzazione

La prima pagina della tua sidebar. Parte dall'organizzazione e poi, sotto **Il tuo spazio**, mostra le tue cose come la
Home di un User.

- **La fascia**: *Gestisci il portale con sicurezza.* e *Guarda chi è attivo, cosa aspetta una tua decisione e quanto
  del piano è usato.*, con due pulsanti: **Coda di revisione** (Gestisci › In attesa) e **Gestisci le persone**.
- **Schede**: **Membri** (con ospiti e gruppi), **Utenti attivi (30 gg)**, **Elementi** (con lo spazio che occupano),
  **Condivisioni** (con i link pubblici); un clic su **Membri** o **Condivisioni** apre la pagina.
- **In attesa di te**: quanti elementi aperti ti aspettano, con una barra e una riga per tipo, ognuna col suo pulsante:
  **Link pubblici** (**Verifica**), **Revisioni** per le richieste di accesso (**Controlla**) e **Inviti** (**Apri**). Senza
  nulla da fare dice *Nulla in attesa.*
- **Persone attive**: le persone che hanno acceduto negli ultimi 30 giorni rispetto ai membri, la variazione rispetto al
  mese scorso e un piccolo grafico. **Attività recente**: una colonna per ognuno degli ultimi giorni, con un link al
  **Registro**.
- **Per te**: le tue ultime notifiche e la mappa della tua attività delle ultime 5 settimane. Il pannello **Consumi**
  (una linea per ogni quota) e **Utilizzo per app** (gli elementi dell'organizzazione in ogni app, dalla più grande).
- **Il tuo spazio**: ciò che vede un User nella Home — **Elementi tuoi**, **Notifiche non lette**, **Condivisi da me**,
  **Condivisi con me**, **Riprendi da dove eri rimasto**, **La mia settimana**, **La mia attività recente**.

## Gestisci

Sezioni: **Persone**, **Gruppi**, **Profili di permesso**, **In attesa**.

### Persone

La tabella mostra ogni persona con **Ruolo e profilo**, gruppi, **Stato** e **Ultimo accesso**; gli ospiti
sono segnati come *ospite*.

- **Per invitare una persona di un'altra organizzazione**: **Invita persone**, l'azione principale di Persone (vedi
  sotto).
- **Per creare una persona** (organizzazione con account locali): **Nuovo utente** → **Utente**, **Nome
  visualizzato**, **Email** (obbligatoria: la persona recupera la password a quell'indirizzo), **Password
  iniziale** (una barra ne mostra la **Robustezza della password** mentre scrivi), **Ruolo** → **Crea utente**. Ogni account locale ha un indirizzo email; anche nell'**Importa da
  CSV** la colonna `email` è obbligatoria. Gli account creati prima di questa regola possono non averlo:
  mostrano «Email mancante» e la prossima modifica della persona lo richiede. Con un provider di identità (OIDC)
  **Nuovo utente** non c'è: le persone le crea il provider al loro primo accesso.
- Le persone cambiano da sé nome e immagine in Account › Profilo; tu vedi qui la modifica. L'email la cambi
  tu, nella scheda **Profilo**.
- **Per agire su più persone**: selezionale; compare la barra **Azioni sulla selezione** con **Rendi Tenant
  Manager**, **Rendi User**, **Cambia profilo**, **Aggiungi a un gruppo**, **Sospendi**.
- **La pagina di una persona** (clic sul nome) ha le schede:
  - **Profilo**: **Ruolo**, **Profilo di permesso**, gruppi, nell'organizzazione dal, ultimo accesso.
  - **Accesso**: **Invia il link per la password** (un link che vale una volta, da copiare e dare alla
    persona; arriva anche per email se l'account ha un indirizzo), le **Sessioni** aperte con **Chiudi** e
    **Chiudi tutte le sessioni**. Per un ospite password e sessioni le gestisce la sua organizzazione di
    appartenenza.
  - **Permessi**: cosa può fare la persona in ogni plugin e da dove arriva (profilo, gruppo, permesso
    personale); **Perché non vede un elemento?** controlla un elemento dal suo identificativo, passo per
    passo.
  - **Attività**: i suoi ultimi eventi, con **Vedi tutto nel registro**.
- Il menu **⋯** di una persona: **Invia il link per la password**, **Reimposta la password**, **Sospendi nel
  organizzazione** / **Riattiva nell'organizzazione**, **Rimuovi dall'organizzazione**.
- **Per rimuovere una persona**: **Rimuovi dall'organizzazione** chiede **Chi riceve i suoi N elementi**; i suoi
  elementi passano a quella persona con le loro condivisioni. Per un ospite l'account resta nella sua organizzazione
  di appartenenza; per una persona che appartiene a questa organizzazione l'account viene disattivato.
- Una persona sospesa non entra nell'organizzazione; i suoi dati restano.

### Invitare una persona di un'altra organizzazione

**Gestisci › Persone › Invita persone** (anche in **In attesa**): **Invita una persona di un altro
organizzazione**, scegli la sua organizzazione di **Appartenenza**, il suo **Utente** lì, **Ruolo**, **Profilo di
permesso** → **Invia l'invito**. Entra come ospite: continua ad accedere dalla sua organizzazione e accetta dalla
campanella. Gli inviti in sospeso sono in **Inviti**, con **Revoca**.

### Gruppi

I gruppi servono a condividere con più persone insieme e a dare permessi a molte persone.

- **Nuovo gruppo** → **Nome** → **Crea gruppo**.
- La pagina di un gruppo: **Membri** (**Aggiungi un membro**, togli), **Elementi condivisi**, **Plugin**
  (cosa aggiunge il gruppo al profilo dei suoi membri), **Attività**; **Elimina il gruppo** revoca le
  condivisioni con il gruppo.
- I gruppi segnati **Dal provider di identità** arrivano dal provider dell'organizzazione: solo il provider ne cambia
  i membri, e qui non si possono eliminare.

### Profili di permesso

Un profilo di permessi è un insieme di permessi nei plugin con un nome, per esempio *Lettore* o *Redattore*.
Dai un profilo a ogni persona: è ciò che può fare in ogni plugin e il suo punto di partenza. Gruppi e
permessi personali aggiungono, non tolgono mai. I Tenant Manager hanno ogni permesso, qualunque sia il
profilo. Ogni organizzazione ha il profilo *Standard*. Ogni scheda dice in quanti plugin il profilo dà accesso e li
elenca (aperta subito se sono pochi), con nomi e permessi dei plugin nella tua lingua.

- **Nuovo profilo** → **Nome** e **Descrizione** → **Crea il profilo** (parte con i permessi predefiniti di
  ogni plugin).
- Il menu di un profilo: **Rinomina** (nome e descrizione), **Modifica i permessi** (una riga compatta per
  plugin, con un filtro quando sono tanti), **Duplica**, **Usa per i nuovi inviti** (lo rende il
  **Profilo predefinito**), **Elimina** (i suoi membri prendono il profilo predefinito).
- I permessi standard di ogni plugin sono **Usare l'app**, **Creare elementi**, **Eliminare elementi**,
  **Condividere elementi**; un plugin può dichiararne altri.

### In attesa

- **Richieste di accesso**: persone che hanno chiesto di vedere o modificare un elemento. **Approva**,
  **Rifiuta**, oppure **Inoltra al proprietario** (decide il proprietario). La persona riceve una notifica
  con la risposta.
- **Inviti**: mandati e non ancora accettati.

## Plugin

**Gestione dell'organizzazione › Plugin** elenca i plugin che l'Administrator ha reso disponibili all'organizzazione, con il
loro tipo (**App**, **Servizio**, **Estensione**) e la versione.

- **Acceso** attiva o spegne un plugin per tutti nell'organizzazione. Le app compaiono nella sidebar, i servizi
  lavorano dietro le quinte, le estensioni aggiungono campi, azioni o schede a un altro plugin.
- Spegnere un plugin spegne anche le sue estensioni (una conferma le elenca); un'estensione dice **Attiva
  prima …** finché il suo plugin è spento. Mentre un plugin è spento i suoi link pubblici non funzionano.
- **Accesso e permessi** apre la tabella del plugin: cosa significa ogni permesso, una riga per **Profilo**
  con le caselle, e **Gruppi e persone** (**Aggiungi un gruppo o una persona**) per i permessi oltre il
  profilo. **Salva** compare solo dopo una modifica.
- Quando l'Administrator rende un plugin disponibile o non disponibile, ricevi una notifica.

## Condivisioni

**Gestione dell'organizzazione › Condivisioni** elenca gli elementi condivisi nell'organizzazione.

- Pillole **Condivisi**, **Pubblici e link**, **Tutti gli elementi**; filtri per proprietario, app e
  titolo.
- Seleziona gli elementi → **Revoca condivisioni e link**: spariscono tutte le condivisioni e i link
  pubblici, i proprietari tengono i loro elementi.
- **⋯ › Riassegna gli elementi di una persona**: tutti gli elementi di una persona passano a un'altra, con
  le loro condivisioni.
- Se **Impostazioni dell'organizzazione › Condivisione** nasconde i titoli ai Tenant Manager, vedi solo numeri e
  dimensioni.

## Consumi

**Gestione dell'organizzazione › Consumi**, sezioni:

| Sezione | Cosa |
|---|---|
| **Quote** | Spazio, persone ed elementi, ognuno con una barra, in sola lettura (**Gestita dall'Administrator**): *Al limite: …* dice cosa si ferma; con un consumo in crescita, quando si arriva al limite al ritmo degli ultimi 30 giorni. |
| **Andamento** | Un grafico per quota con la linea del limite; **Mostra come tabella**. |
| **Chi consuma di più** | **Per persona**, **Per gruppo** (chi è in due gruppi conta in entrambi), **Per app**. |
| **Attività** | L'attività degli ultimi giorni; lo spazio include *di cui nel cestino*. |
| **Avvisi** | **Quando avvisare**: **All'80%**, **Al 100%**, **Previsione**; **Chi li riceve**: **I Tenant Manager dell'organizzazione**, più le persone e i gruppi che aggiungi. |

Al limite non si cancella niente: si fermano le aggiunte (nuovi file, persone o elementi). Gli elementi nel
cestino contano finché non vengono eliminati definitivamente. Sopra l'80% compare un avviso in fondo alla
sidebar di tutti nell'organizzazione. Le quote le cambia solo l'Administrator.

## Registro

**Gestione dell'organizzazione › Registro**: cosa è successo nell'organizzazione — chi, cosa, su cosa, quando, esito.

- **Tutto** / **Solo gli errori** (accessi rifiutati, operazioni rifiutate), filtri **Chi**, **Cosa**, **Su
  cosa**, **Periodo**, ricerca.
- Fai clic su un evento: un pannello laterale con i dettagli (indirizzo, browser…), **Solo <persona>** e
  **Solo questo elemento**.
- **Esporta i selezionati** o **Esporta tutto in CSV**; **Eventi precedenti** carica i successivi.
- Gli stessi eventi compaiono nella scheda **Attività** di una persona e di un gruppo.

Vedi solo gli eventi della tua organizzazione.

## Assistente AI

L'app **Assistente AI** (gruppo **Lavoro**) è un plugin come gli altri: accendila in **Plugin** e, se vuoi, restringi chi
la usa in **Accesso e permessi**. L'icona con le scintille nella barra in alto compare alle persone dell'organizzazione solo
quando il plugin è acceso e l'Administrator ha scelto un modello linguistico (Sistema › Assistente AI). Come lo usano le
persone è in [user.md](user.md); per te c'è di più:

- **Lo strumento dei KPI è tuo.** L'assistente può leggere i numeri chiave dell'organizzazione (persone, elementi, spazio,
  attività e i KPI di ogni app) solo per un Tenant Manager; non viene offerto a un User, e per te risponde a «come sta
  andando la mia organizzazione?» con dati reali.
- **Token e impostazioni** (nell'assistente) serve ai client AI esterni come Claude Desktop, che usano gli stessi strumenti
  tramite il server MCP dell'organizzazione. Mostra l'**Indirizzo del server MCP**. Una persona crea un token con **Nome
  del token**, **Può modificare i dati** e **Valido per (giorni)** (90 di default, al massimo 365) → **Crea token**. Il token
  si vede una sola volta, con le impostazioni da incollare in `claude_desktop_config.json` (**Copia**); funziona solo in
  questa organizzazione e con i diritti di chi lo ha creato, quindi un tuo token ha i diritti di un Tenant Manager:
  tienilo di sola lettura se non devi scrivere. Uno strumento di scrittura chiamato con un token di sola lettura viene
  rifiutato. L'elenco mostra ogni token (*sola lettura* o *può scrivere*, quando è stato creato, ultimo uso e quando
  scade); **Revoca** ferma subito il client.
- **Collegarsi con il solo indirizzo.** Claude Desktop e altri client si possono aggiungere anche come connettore
  personalizzato con il solo indirizzo del server MCP (Impostazioni › Connettori › Aggiungi connettore personalizzato): il
  browser apre una pagina della piattaforma (in inglese) che chiede *Let <client> use your assistant?*, con la casella
  *May also change data* (spenta: può solo leggere) e i pulsanti **Allow** e **Deny**; dopo **Allow** l'accesso compare tra i
  token come «… (OAuth)» e **Revoca** lo termina.
- **La chiave dell'organizzazione.** Solo quando l'Administrator ha acceso **I tenant possono portare una chiave propria**, la
  stessa pagina ha **Chiave di questo tenant**: **Provider** (Anthropic o OpenAI), **Modello** e **Chiave** → **Salva la
  chiave**. Il costo e i dati dell'assistente della tua organizzazione vanno allora sul tuo account presso il provider, e la
  pagina dice *Si usa la chiave di questo tenant*; la chiave è conservata cifrata e non si vede più. **Usa la chiave della
  piattaforma** la toglie (*Si usa la chiave della piattaforma*). Un altro provider o l'indirizzo di un server sono solo
  dell'Administrator.
- **Cosa può fare l'assistente** è ciò che può fare ogni persona: non ha mai più diritti di chi lo interroga. Una modifica
  viene solo proposta ed è eseguita dopo **Controlla ed esegui** e una conferma.

## Cestino dell'organizzazione

Il tuo **Cestino** (menu della persona) mostra tutto il cestino dell'organizzazione, con la colonna **Proprietario**:
puoi ripristinare o eliminare definitivamente gli elementi di tutti. **Svuota il cestino** toglie solo
quello che possiedi o hai eliminato.

## Impostazioni dell'organizzazione

Valgono per tutti nell'organizzazione. Ogni impostazione mostra da dove arriva il suo valore:

- **Ereditato**: il valore della piattaforma. **Personalizza** per dare all'organizzazione un valore suo.
- **Personalizzato**: il valore dell'organizzazione. **Ripristina** torna a quello della piattaforma.
- **Minimo della piattaforma: N** / **Massimo della piattaforma: N**: l'organizzazione può solo essere più severa.
- Un lucchetto e **Gestita dall'Administrator**: sola lettura (anche quando l'Administrator non lascia
  personalizzare quell'impostazione alle organizzazioni).

**Salva** compare solo dopo una modifica.

| Sezione | Cosa decidi |
|---|---|
| **Condivisione** | **Link pubblici** accesi o spenti; **Link permanenti** (acceso: un link non scade mai, ed è il predefinito; spento: **Durata massima dei link, in giorni**, da 1 a 3650, e nessuno può fare un link che dura di più); **Comandi pubblici** (lascia che la pagina di un link pubblico esegua i comandi in sola lettura che un plugin dichiara per lei: possono usare i servizi esterni dell'organizzazione, quindi lasciali spenti se non ti servono); se i Tenant Manager vedono i titoli degli elementi. |
| **Password e sessioni** | Lunghezza minima della password, tentativi prima del blocco, durata del blocco e della sessione, «Ricordami» — solo più severi della piattaforma. |
| **Chiavi dei servizi esterni** | Le chiavi che paga l'organizzazione, per i servizi che usano i plugin installati (ognuna dice quali plugin la usano); una chiave condivisa la usano tutti nell'organizzazione, una non condivisa solo i Tenant Manager. Dopo il salvataggio si vedono solo le ultime quattro cifre. La chiave di un servizio che nessun plugin usa più è segnata come non usata: rimuovila. |
| **Incorporamento** | I siti che possono mostrare le pagine pubbliche dell'organizzazione, tra quelli ammessi dalla piattaforma. |
| **Notifiche** | Le impostazioni predefinite delle email di notifica per le persone dell'organizzazione. |
| **Identità e aspetto** | **Identità e testi** (nome, testo di benvenuto, piè di pagina, privacy e note legali, guida, **Pagina di arrivo**, loghi per sfondi chiari e scuri), **Tema e modo** (il tema dell'organizzazione tra quelli offerti, **Nuovo tema** con l'editor dei temi se permesso, tonalità predefinita), **Lingue e formati** (le lingue offerte, tra quelle della piattaforma, e quella predefinita: inglese e italiano sono incorporati, le altre ci sono solo se l'Administrator ha installato il loro plugin di lingua). |
| **Gestito dalla piattaforma** | Sola lettura: il metodo di accesso (account locali o il provider di identità dell'organizzazione), le quote e le altre regole che decide l'Administrator. |

Il nome e il logo dell'organizzazione compaiono nella barra in alto delle sue persone e nella sua pagina di accesso
(`#/login/<tenant>`).

### Layout e stile

**Layout** e **Stile** (in Identità e aspetto) seguono le stesse regole delle altre impostazioni: ereditati
dalla piattaforma, oppure personalizzati dall'organizzazione. Ti vengono offerti i layout che l'Administrator ammette;
la scelta vale per tutte le persone dell'organizzazione. **Stile** imposta angoli, densità, carattere, schede, pulsanti
principali e un'immagine della barra (PNG, scurita quanto serve perché i testi si leggano; una troppo chiara
viene rifiutata), con anteprima prima di **Salva**. **Ripristina** torna alla piattaforma.

### L'editor dei temi

**Nuovo tema** (se la piattaforma lascia scegliere il tema alle organizzazioni): un **Nome**, il **Colore principale**,
la **Barra in alto** (nel colore principale, scura o chiara) e i **Grigi** (neutri, caldi, freddi). Le
anteprime mostrano chiaro e scuro; **Si legge?** elenca le verifiche di contrasto. **Correggi per me**
sistema quello che non si legge; **Salva il tema** resta spento finché tutto si legge. Un tema creato per il
organizzazione si può modificare ed eliminare; quando viene eliminato, l'organizzazione torna al tema della piattaforma.

## Accesso dell'organizzazione

Come accedono le persone dell'organizzazione lo decide l'Administrator: account locali (utente e password gestiti da
Mosaikit) o il provider di identità dell'organizzazione (OIDC), mai entrambi. Lo vedi in **Impostazioni dell'organizzazione ›
Gestito dalla piattaforma**. Con il provider di identità:

- le persone vengono create al loro primo accesso, non ci sono **Nuovo utente** né il link per la password;
- i ruoli arrivano da Mosaikit (li dai tu) oppure dai gruppi del provider;
- i gruppi del provider possono comparire in **Gruppi**, segnati **Dal provider di identità**.
