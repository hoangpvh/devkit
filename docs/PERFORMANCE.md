# Measured CPU and memory

DevKit runs all day, so what matters most is what it costs while nobody is looking at it.

Measured on 24 December 2026 with a packaged release build of 1.0.0 code, on a MacBook Air with an Apple M4 and 16 GB of memory, macOS 15.6.1. Each row is one 20-second sample. All of DevKit's processes are counted, including the ones WebKit starts for its windows.

| State | CPU, percent of one core | Memory |
|---|---|---|
| Window closed, nothing in the menu bar but the icon | 0.3 | 173 MB |
| Window closed, CPU and memory shown in the menu bar | 1.9 | 171 MB |
| System module open, refreshing its list of apps | 9.8 | 217 MB |

Right after launch, before any module had been opened, memory was 146 MB and CPU 0.1 percent over 30 seconds.

About 24 MB of the memory is DevKit itself. Most of the rest belongs to its five web views: the main window, the clipboard picker, the translation window, the selection icon and the keyboard lock. They are kept ready so that a shortcut opens them at once.

## What these numbers leave out

- The Accessibility permission was not granted, so watching for selected text was not running.
- The clipboard history was empty. A history full of images uses more.
- The Mac was in normal use, so other apps may have affected the CPU figures slightly.

## Measure it yourself

With DevKit running:

```bash
python3 scripts/measure.py DevKit 30
```

Memory is the physical footprint, the figure Activity Monitor shows. The script finds WebKit's processes through a private macOS call, so a future macOS version may break it.
