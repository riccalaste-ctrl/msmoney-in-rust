// Bootstrap del contenitore condiviso.
//
// La funzione gira al caricamento dell'eseguibile, prima che Rust apra il
// vault: se questa firma include l'App Group, espone il percorso in
// CIFRA_WIDGET_DIR e il core Rust scrive lì lo snapshot. Il progetto non
// dichiara l'entitlement, quindi con un Apple ID gratuito la chiamata
// restituisce nil, la variabile resta assente e i widget mostrano «Apri
// Cifra». Nessuna capability richiesta, nessun errore di firma.
#import <Foundation/Foundation.h>

__attribute__((constructor))
static void cifra_widget_bootstrap(void) {
    @autoreleasepool {
        NSURL *url = [[NSFileManager defaultManager]
            containerURLForSecurityApplicationGroupIdentifier:@"group.it.cifra.mobile"];
        if (url != nil) {
            setenv("CIFRA_WIDGET_DIR", url.fileSystemRepresentation, 1);
        }
    }
}
