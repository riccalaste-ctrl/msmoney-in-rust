#import <Foundation/Foundation.h>
#include <stdlib.h>

// Il core Rust legge CIFRA_WIDGET_DIR e scrive lo snapshot nel gruppo.
// Swift sorveglia la cartella e ricarica WidgetKit a ogni scrittura.
extern void cifra_widgets_watch(const char *path);

__attribute__((constructor))
static void cifra_widget_bridge_constructor(void) {
    NSURL *url = [[NSFileManager defaultManager]
        containerURLForSecurityApplicationGroupIdentifier:@"group.it.cifra.mobile"];
    if (url == nil) {
        return;
    }
    setenv("CIFRA_WIDGET_DIR", url.fileSystemRepresentation, 1);
    cifra_widgets_watch(url.fileSystemRepresentation);
}
