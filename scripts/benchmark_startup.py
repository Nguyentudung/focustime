#!/usr/bin/env python3
"""Measure fresh-profile and repeat FocusTime startup on isolated Linux X11."""

import argparse
import ctypes
from pathlib import Path
import os
import re
from statistics import median
import subprocess
import tempfile
import time


def x11_functions():
    """Load the system X11/XTest libraries without a Python dependency."""
    x11 = ctypes.CDLL("libX11.so.6")
    xtest = ctypes.CDLL("libXtst.so.6")
    x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
    x11.XOpenDisplay.restype = ctypes.c_void_p
    x11.XDefaultRootWindow.argtypes = [ctypes.c_void_p]
    x11.XDefaultRootWindow.restype = ctypes.c_ulong
    x11.XGetImage.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_int,
                             ctypes.c_int, ctypes.c_uint, ctypes.c_uint,
                             ctypes.c_ulong, ctypes.c_int]
    x11.XGetImage.restype = ctypes.c_void_p
    x11.XGetPixel.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int]
    x11.XGetPixel.restype = ctypes.c_ulong
    x11.XDestroyImage.argtypes = [ctypes.c_void_p]
    x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
    x11.XFlush.argtypes = [ctypes.c_void_p]
    xtest.XTestFakeMotionEvent.argtypes = [ctypes.c_void_p, ctypes.c_int,
                                           ctypes.c_int, ctypes.c_int, ctypes.c_ulong]
    xtest.XTestFakeButtonEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint,
                                           ctypes.c_int, ctypes.c_ulong]
    return x11, xtest


def pixel(x11, display, root, x, y):
    image = x11.XGetImage(display, root, x, y, 1, 1, 2**64 - 1, 2)
    if not image:
        raise RuntimeError("XGetImage failed")
    try:
        return x11.XGetPixel(image, 0, 0)
    finally:
        x11.XDestroyImage(image)


def wait_until(check, timeout=10):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if check():
            return time.perf_counter()
        time.sleep(0.005)
    raise TimeoutError("FocusTime did not reach the expected X11 state")


def launch(binary, env, x11, xtest, display, root):
    started = time.perf_counter()
    process = subprocess.Popen([str(binary)], env=env, stdout=subprocess.DEVNULL,
                               stderr=subprocess.DEVNULL)
    try:
        def window_exists():
            if process.poll() is not None:
                raise RuntimeError(f"FocusTime exited with status {process.returncode}")
            output = subprocess.run(["xwininfo", "-root", "-tree"], env=env,
                                    capture_output=True, text=True, check=True).stdout
            return bool(re.search(r'"FocusTime".*1080x660\+0\+0', output))

        window_at = wait_until(window_exists)
        # On this fixed-size dark Xvfb setup the Overview's first card is #232323.
        # Wait for its paint before asking Rune to handle a Timer navigation click.
        wait_until(lambda: pixel(x11, display, root, 800, 70) == 0x232323)
        xtest.XTestFakeMotionEvent(display, 0, 100, 145, 0)
        xtest.XTestFakeButtonEvent(display, 1, 1, 0)
        xtest.XTestFakeButtonEvent(display, 1, 0, 0)
        x11.XFlush(display)
        responsive_at = wait_until(
            lambda: pixel(x11, display, root, 800, 70) != 0x232323)
        return ((window_at - started) * 1000, (responsive_at - started) * 1000)
    finally:
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=Path("target/release/focustime"))
    parser.add_argument("--pairs", type=int, default=10)
    parser.add_argument("--display", default=":97")
    args = parser.parse_args()
    if args.pairs < 2 or not args.binary.is_file():
        parser.error("pass an existing release binary and at least two startup pairs")
    binary = args.binary.resolve()
    x11, xtest = x11_functions()
    with tempfile.TemporaryDirectory(prefix="focustime-startup-") as temp:
        env = os.environ.copy()
        env.update(DISPLAY=args.display, XDG_SESSION_TYPE="x11")
        env.pop("WAYLAND_DISPLAY", None)
        xvfb = subprocess.Popen(["Xvfb", args.display, "-screen", "0",
                                 "1280x800x24", "-nolisten", "tcp"],
                                stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        try:
            time.sleep(0.3)
            if xvfb.poll() is not None:
                raise RuntimeError("Xvfb did not start; choose a free --display")
            display = x11.XOpenDisplay(args.display.encode())
            if not display:
                raise RuntimeError("Could not open Xvfb display")
            try:
                root = x11.XDefaultRootWindow(display)
                results = {"fresh": [], "repeat": []}
                for index in range(args.pairs):
                    profile = Path(temp, str(index))
                    env["FOCUSTIME_DATA_HOME"] = str(profile / "data")
                    env["XDG_CONFIG_HOME"] = str(profile / "config")
                    for phase in ("fresh", "repeat"):
                        timing = launch(binary, env, x11, xtest, display, root)
                        results[phase].append(timing)
                        print(f"{phase} {index + 1}: window={timing[0]:.1f} ms, "
                              f"Timer response={timing[1]:.1f} ms")
            finally:
                x11.XCloseDisplay(display)
        finally:
            xvfb.terminate()
            xvfb.wait(timeout=5)
    for phase, values in results.items():
        print(f"{phase} median ({len(values)} launches): "
              f"window={median(x[0] for x in values):.1f} ms, "
              f"Timer response={median(x[1] for x in values):.1f} ms")


if __name__ == "__main__":
    main()
