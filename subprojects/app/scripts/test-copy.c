// The start of a test copy (OPR-21): goes on as the app itself, with its own port, library and an output that has no window.
// A program and not a shell script: macOS may ask for Rosetta before it opens an app that begins with a script.
#include <libgen.h>
#include <limits.h>
#include <mach-o/dyld.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#ifndef COMMIT
#error "COMMIT names the folder of this copy's library"
#endif

static void join(char *to, size_t size, const char *a, const char *b) {
    if (snprintf(to, size, "%s/%s", a, b) >= (int)size) exit(1);
}

int main(void) {
    char self[PATH_MAX], real[PATH_MAX];
    uint32_t n = sizeof self;
    const char *home = getenv("HOME");
    if (!home || _NSGetExecutablePath(self, &n) || !realpath(self, real)) return 1;
    const char *bin = dirname(real);

    char app[PATH_MAX], output[PATH_MAX], service[PATH_MAX], data[PATH_MAX], room[PATH_MAX];
    join(app, sizeof app, bin, "CMVERSE-Test");
    join(output, sizeof output, bin, "cmverse-output");
    join(service, sizeof service, bin, "../Resources/service.json");
    join(data, sizeof data, home, "Library/Application Support/CMVERSE Test");
    mkdir(data, 0755);
    size_t used = strlen(data);
    if (snprintf(data + used, sizeof data - used, "/%s", COMMIT) >= (int)(sizeof data - used)) return 1;
    mkdir(data, 0755);
    join(room, sizeof room, data, "room.ppm");

    // --memory: the output draws to files and can never open a window (OPR-10).
    char *args[] = {app, "--port", "7480", "--file", service, "--data", data, "--output", output,
                    "--output-arg", "--memory", "--output-arg", room, NULL};
    execv(app, args);
    perror("CMVERSE Test");
    return 1;
}
