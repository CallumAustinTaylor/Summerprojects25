// minifetch.c

#include <stdio.h>      // for printf
#include <stdlib.h>     // for getenv
#include <unistd.h>     // for gethostname

int main() {
    // Get username from environment
    char *username = getenv("USER");

    // Get hostname from system
    char hostname[256];
    gethostname(hostname, sizeof(hostname));

    // Print it out
    printf("👤 User: %s\n", username ? username : "Unknown");
    printf("💻 Host: %s\n", hostname);

    return 0;
}
