// Keep the one managed application's X11 window fitted to its private root.
// Xwayland owns the Wayland surface; this process never enters the app sandbox.
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <stdio.h>
#include <strings.h>
#include <time.h>

static int ignore_stale_window(Display *display, XErrorEvent *error) {
    (void)display;
    (void)error;
    // A window can disappear between XQueryTree and XGetWindowAttributes.
    return 0;
}

int managed_window_controller(const char *ready_path) {
    Display *display = XOpenDisplay(NULL);
    if (!display) return 1;
    XSetErrorHandler(ignore_stale_window);
    Window root = DefaultRootWindow(display);
    FILE *ready = fopen(ready_path, "wx");
    if (!ready) {
        XCloseDisplay(display);
        return 1;
    }
    if (fputs("ready\n", ready) == EOF || fclose(ready) == EOF) {
        XCloseDisplay(display);
        return 1;
    }

    const struct timespec interval = {.tv_sec = 0, .tv_nsec = 100000000};
    for (;;) {
        XWindowAttributes screen;
        if (!XGetWindowAttributes(display, root, &screen)) break;
        Window actual_root, parent, *children = NULL;
        unsigned int count = 0;
        if (!XQueryTree(display, root, &actual_root, &parent, &children, &count)) break;
        Window main_window = None;
        unsigned long largest_area = 0;
        for (unsigned int i = 0; i < count; ++i) {
            XClassHint hint;
            if (!XGetClassHint(display, children[i], &hint)) continue;
            int is_app = hint.res_class && strcasecmp(hint.res_class, "LearnHarness") == 0;
            if (hint.res_name) XFree(hint.res_name);
            if (hint.res_class) XFree(hint.res_class);
            if (!is_app) continue;
            Window transient_parent;
            if (XGetTransientForHint(display, children[i], &transient_parent)) continue;
            XWindowAttributes window;
            if (!XGetWindowAttributes(display, children[i], &window) ||
                window.map_state != IsViewable || window.override_redirect) continue;
            unsigned long area = (unsigned long)window.width * (unsigned long)window.height;
            if (area > largest_area) {
                largest_area = area;
                main_window = children[i];
            }
        }
        if (main_window != None) {
            XWindowAttributes window;
            if (XGetWindowAttributes(display, main_window, &window) &&
                (window.x != 0 || window.y != 0 ||
                 window.width != screen.width || window.height != screen.height)) {
                XMoveResizeWindow(display, main_window, 0, 0,
                                  (unsigned int)screen.width, (unsigned int)screen.height);
                XFlush(display);
            }
        }
        if (children) XFree(children);
        nanosleep(&interval, NULL);
    }
    XCloseDisplay(display);
    return 1;
}
