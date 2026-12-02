# BACKLOG — idee fuori dal perimetro corrente

Regola: qui finisce tutto ciò che non è un task della [ROADMAP](ROADMAP.md).
Nessuna voce si implementa senza essere prima promossa a task con criteri di
completamento. Le voci non hanno date: contano ordine e dipendenze.

| ID | Voce | Perché non ora | Quando |
|---|---|---|---|
| B-01 | Mobile e tablet (iOS/Android) | il core è progettato per non dipendere da Tauri, ma la fase attuale è solo desktop Windows | dopo la v1 desktop e la stabilizzazione del core |
| B-02 | Cloud e sincronizzazione | richiede DPIA, informative, accordi fornitori e threat model; l'architettura è già sync-ready (ADR 0007) | dopo la v1, con un ADR dedicato sul trasporto |
| B-03 | Fatturazione elettronica SdI e conservazione a norma | è un progetto fiscale a sé, con validazione e responsabilità diverse | solo se il prodotto viene venduto e c'è domanda verificata |
| B-04 | Consulenza e raccomandazioni personalizzate di investimento | vietato da `AGENTS.md` §2.10: il prodotto calcola, non consiglia | non previsto |
| B-05 | Scrittura di archivi `.mny` | il writer attuale non è affidabile (riapertura con avviso) e non serve al prodotto: la lettura basta per l'import | da rivalutare solo con una specifica del formato e un parere legale |
| B-06 | Home banking automatico e scraping bancario | richiede contratti, credenziali e superfici di rischio elevato; l'import da file copre il bisogno | dopo la v1, solo con provider autorizzati |
| B-07 | API locale e plugin di terzi | amplia la superficie di sicurezza e il supporto | dopo la v1 |
| B-08 | Assistente AI e suggerimenti generativi | richiede rete, costi ricorrenti e regole di riservatezza sui dati finanziari | non prima di un ADR su privacy e modello |
| B-09 | Altre lingue e altre valute di visualizzazione | la v1 è italiana e in euro; l'i18n è già predisposto | dopo la v1 |
| B-10 | Temi aggiuntivi oltre light/dark | il design system copre già le due modalità richieste | dopo la v1 |
| B-11 | Import da altri gestionali (oltre CSV/OFX/QIF/CAMT.053) | ogni formato va verificato e testato con fixture reali | su richiesta, con fixture |
| B-12 | Report PDF/Excel avanzati e personalizzabili | la v1 produce i report di base (M5-01) | dopo la v1 |
| B-13 | Crittografia delle singole viste o dei singoli conti | SQLCipher cifra già l'intero database | non previsto |
| B-14 | Pulizia della cronologia Git del laboratorio legacy | operazione distruttiva: va decisa con il proprietario e dopo M0-01 | dopo l'audit M0-01/M0-03 |
