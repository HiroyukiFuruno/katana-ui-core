from __future__ import annotations



C_SOURCE = r"""
#include <ApplicationServices/ApplicationServices.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static void move_to(double x, double y, bool down) {
    CGPoint p = CGPointMake(x, y);
    CGPostMouseEvent(p, true, 1, down);
}

static void post_mouse(CGMouseButton button, CGEventType type, double x, double y) {
    CGPoint p = CGPointMake(x, y);
    CGEventRef event = CGEventCreateMouseEvent(NULL, type, p, button);
    CGEventPost(kCGHIDEventTap, event);
    CFRelease(event);
}

static int key_code(const char *name) {
    if (strcmp(name, "space") == 0) return 49;
    if (strcmp(name, "tab") == 0) return 48;
    if (strcmp(name, "enter") == 0) return 36;
    if (strcmp(name, "escape") == 0) return 53;
    if (strcmp(name, "backspace") == 0) return 51;
    if (strcmp(name, "a") == 0) return 0;
    if (strcmp(name, "b") == 0) return 11;
    if (strcmp(name, "c") == 0) return 8;
    if (strcmp(name, "d") == 0) return 2;
    if (strcmp(name, "e") == 0) return 14;
    if (strcmp(name, "v") == 0) return 9;
    if (strcmp(name, "w") == 0) return 13;
    if (strcmp(name, "1") == 0) return 18;
    if (strcmp(name, "2") == 0) return 19;
    return -1;
}

static void post_key_code(CGKeyCode key, bool down) {
    CGEventRef event = CGEventCreateKeyboardEvent(NULL, key, down);
    CGEventPost(kCGHIDEventTap, event);
    CFRelease(event);
}

int main(int argc, char **argv) {
    if (argc < 2) return 2;
    const char *mode = argv[1];
    if (strcmp(mode, "key") == 0) {
        if (argc < 3) return 2;
        int code = key_code(argv[2]);
        if (code < 0) return 2;
        post_key_code((CGKeyCode)code, true);
        usleep(80000);
        post_key_code((CGKeyCode)code, false);
        usleep(180000);
        return 0;
    }

    if (strcmp(mode, "cmdkey") == 0) {
        if (argc < 3) return 2;
        int code = key_code(argv[2]);
        if (code < 0) return 2;
        post_key_code((CGKeyCode)55, true);
        usleep(30000);
        post_key_code((CGKeyCode)code, true);
        usleep(80000);
        post_key_code((CGKeyCode)code, false);
        usleep(30000);
        post_key_code((CGKeyCode)55, false);
        usleep(180000);
        return 0;
    }

    if (argc < 4) return 2;
    double x = atof(argv[2]);
    double y = atof(argv[3]);

    if (strcmp(mode, "move") == 0) {
        move_to(x, y, false);
        usleep(120000);
        return 0;
    }

    if (strcmp(mode, "click") == 0) {
        int hold = argc > 4 ? atoi(argv[4]) : 180000;
        move_to(x, y, false);
        usleep(60000);
        move_to(x, y, true);
        usleep(hold);
        move_to(x, y, false);
        usleep(120000);
        return 0;
    }

    if (strcmp(mode, "rightclick") == 0) {
        move_to(x, y, false);
        usleep(60000);
        post_mouse(kCGMouseButtonRight, kCGEventRightMouseDown, x, y);
        usleep(100000);
        post_mouse(kCGMouseButtonRight, kCGEventRightMouseUp, x, y);
        usleep(120000);
        return 0;
    }

    if (strcmp(mode, "scroll") == 0) {
        int dy = argc > 4 ? atoi(argv[4]) : -8;
        move_to(x, y, false);
        usleep(60000);
        CGEventRef scroll = CGEventCreateScrollWheelEvent(NULL, kCGScrollEventUnitLine, 1, dy);
        CGEventPost(kCGHIDEventTap, scroll);
        CFRelease(scroll);
        usleep(120000);
        return 0;
    }

    if (strcmp(mode, "hscroll") == 0) {
        int dx = argc > 4 ? atoi(argv[4]) : -8;
        move_to(x, y, false);
        usleep(60000);
        CGEventRef scroll = CGEventCreateScrollWheelEvent(NULL, kCGScrollEventUnitLine, 2, 0, dx);
        CGEventPost(kCGHIDEventTap, scroll);
        CFRelease(scroll);
        usleep(120000);
        return 0;
    }

    if (strcmp(mode, "drag") == 0) {
        if (argc < 6) return 2;
        double x2 = atof(argv[4]);
        double y2 = atof(argv[5]);
        int steps = argc > 6 ? atoi(argv[6]) : 12;
        if (steps < 1) steps = 1;
        move_to(x, y, false);
        usleep(60000);
        move_to(x, y, true);
        usleep(60000);
        for (int i = 1; i <= steps; i++) {
            double t = (double)i / (double)steps;
            move_to(x + (x2 - x) * t, y + (y2 - y) * t, true);
            usleep(25000);
        }
        usleep(80000);
        move_to(x2, y2, false);
        usleep(120000);
        return 0;
    }

    return 2;
}
"""
