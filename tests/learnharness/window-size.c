// Synthetic X11 window for the managed rootful resize regression.
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

int main(int argc, char **argv) {
    Display *display = XOpenDisplay(NULL);
    if (!display) return 2;
    Window root = DefaultRootWindow(display);
    if (argc == 4 && strcmp(argv[1], "inspect") == 0) {
        Window main_window = strtoul(argv[2], NULL, 0);
        Window dialog = strtoul(argv[3], NULL, 0);
        XWindowAttributes screen, main_size, dialog_size;
        if (!XGetWindowAttributes(display, root, &screen) ||
            !XGetWindowAttributes(display, main_window, &main_size) ||
            !XGetWindowAttributes(display, dialog, &dialog_size)) return 3;
        printf("%d %d %d %d %d %d %d %d %d %d\n",
               screen.width, screen.height,
               main_size.x, main_size.y, main_size.width, main_size.height,
               dialog_size.x, dialog_size.y, dialog_size.width, dialog_size.height);
        XCloseDisplay(display);
        return 0;
    }
    if (argc != 1) return 64;
    Window main_window = XCreateSimpleWindow(display, root, 21, 17, 600, 450, 0, 0, 0);
    Window dialog = XCreateSimpleWindow(display, root, 43, 39, 200, 120, 0, 0, 0);
    XClassHint hint = {.res_name = "learnharness", .res_class = "LearnHarness"};
    XSetClassHint(display, main_window, &hint);
    XSetClassHint(display, dialog, &hint);
    XSetTransientForHint(display, dialog, main_window);
    XMapWindow(display, main_window);
    XMapWindow(display, dialog);
    XSync(display, False);
    printf("%lu %lu\n", main_window, dialog);
    fflush(stdout);
    for (;;) pause();
}
