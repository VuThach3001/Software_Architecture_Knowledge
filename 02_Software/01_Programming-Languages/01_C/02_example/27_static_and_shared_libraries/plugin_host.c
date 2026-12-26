/*
 * Purpose : loads libfilter.so.1 at run time with dlopen; the library is optional.
 * Build   : make shared && gcc -std=c11 -Wall -Wextra plugin_host.c -o plugin_host -ldl
 * Run     : ./plugin_host ./libfilter.so.1
 * Not compiled yet: needs Linux.
 * Expected output:
 *   mean of 10 and 20 is 15
 */
#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>

typedef int32_t (*MeanFn)(int32_t a, int32_t b);

int main(int argc, char *argv[])
{
    void *lib = dlopen((argc > 1) ? argv[1] : "libfilter.so.1", RTLD_NOW | RTLD_LOCAL);
    if (lib == NULL) {
        fprintf(stderr, "no plugin: %s\n", dlerror());
        return 1;
    }

    (void)dlerror();                       /* clear an old error */
    MeanFn mean = (MeanFn)dlsym(lib, "filter_mean");
    const char *err = dlerror();
    if (err != NULL) {
        fprintf(stderr, "symbol missing: %s\n", err);
        dlclose(lib);
        return 1;
    }

    printf("mean of 10 and 20 is %ld\n", (long)mean(10, 20));
    dlclose(lib);                          /* mean must not be used after this */
    return 0;
}
