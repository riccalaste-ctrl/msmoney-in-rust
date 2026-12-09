# 0002 — SQLite resta, con SQLCipher
**Stato:** accettato
**Contesto:** SQLite standard non cifra. Cambiare DBMS è la mossa più costosa e meno redditizia.
**Decisione:** rusqlite con `bundled-sqlcipher-vendored-openssl`; DEK casuale a 256 bit protetta da KEK derivata con Argon2id; chiave di recupero; keychain OS opzionale.
**Alternative scartate:** cifratura a livello di file esterno (non protegge i dati in uso su disco); altri DBMS embedded.
**Conseguenze:** build più pesante (OpenSSL vendored); migrazione del DB esistente con backup e dry-run; prestazioni da misurare (M0-15).
