# Inkstep

[繁體中文](README.md) · [Development](CONTRIBUTING.md) · [Privacy and security](SECURITY.md)

A small black cat follows your mouse. Click to get a paw tap, drag to select text and the cat steps out of the way. The system pointer keeps its normal shape and click position. Clicks pass through the cat and its shadow.

![Inkstep walks, runs, reaches out with each paw, rolls over and curls up for a nap](docs/Inkstep.gif)

**0.1.0 preview.** Build from source. The app menus are in Traditional Chinese. The two native desktop apps share a Rust motion engine.

| Target | Status | Controls |
| --- | --- | --- |
| macOS 14 or later on Apple Silicon | Tested on an M5 Pro running macOS 27.3, including 1× and 2× displays | Menu bar cat icon, no Dock icon |
| Windows 11 on Intel or AMD x64 | Cross-compiled and inspected. Native runtime testing is pending | System tray cat icon, possibly in the overflow area |

## Build and run

Install Git and Rust stable 1.88 or later with Cargo. Icons and animation frames are included.

```sh
git clone https://github.com/Chi-An-Chen/inkstep.git
cd inkstep
```

### macOS

Install Xcode Command Line Tools. The local build is ad-hoc signed. It has no Developer ID signature or Apple notarization.

```sh
./scripts/build-mac.sh
open dist/Inkstep.app
```

### Windows

Use the Rust MSVC toolchain, Visual Studio C++ Build Tools and the Windows SDK. Run these commands in PowerShell from the repository root.

```powershell
.\scripts\build-windows.ps1
.\dist\Inkstep-Windows-x64\Inkstep-Windows-x64.exe
```

## Mouse gestures

Choose **試演所有動作** for a 14-second preview. A click or scroll cancels it. The preview only moves the cat.

| Action | Response |
| --- | --- |
| Move or reverse direction | The cat turns, walks or runs, then brakes and sits |
| Tap the left or right button | The matching paw waves on release |
| Tap the middle button | Both paws jump up |
| Drag or hold for about 180 ms | The cat hides and waits for about 14 logical units of motion after release |
| **輕巧** · Quiet, default | Scrolling hides the cat. It fades out after about three seconds at rest |
| **活潑** · Playful | A short scroll triggers a roll. Longer scrolling hides the cat. Shake the pointer for a dizzy spin |
| Stay still in Playful mode | The cat washes its face, tilts its head, stretches and falls asleep after about 11 seconds |

Both modes are silent. Choose **小**, **標準** or **大** for size, **暫停跟隨** to pause, **繼續跟隨** to resume and **結束 Inkstep** to quit. On macOS, **在 … 隱藏** hides the cat in the foreground app. Return to that app and uncheck the item to restore it.

## Limits and privacy

The cat leaves a 48-point margin on either side of the pointer and 20 points above and below, in logical units. It can still cover content beyond this margin. Pause before sharing a screen if you need the cat to stay out of the capture.

The app processes mouse events locally, with no network traffic, keystroke capture, screen recording or stored pointer paths in the regular build. macOS uses the foreground app name and bundle identifier for exclusions. Windows uses window geometry, style, class, menu state and cursor visibility. Mac settings persist locally. Windows settings last for one session. If Windows Raw Input registration fails, polling still supports movement and button actions but cannot supply scroll events.

The two-MiB limit applies to the decoded frame cache only. The [validation notes in Traditional Chinese](docs/validation.md) document memory use and short CPU samples. Windows performance is unmeasured.

## License and credit

Software and documentation text are available under [MIT](LICENSE). **All rights to the cat model, icons, animations and visual previews are reserved.** The artwork includes the procedural character definition. Executables embed the atlas. Review the [artwork scope](ARTWORK.md) and [third-party notices](THIRD-PARTY-NOTICES.txt) before distributing a build.

Inspired by Bitan Paul’s [Cat Cursor](https://www.catcursor.space/). Inkstep is an independent project with its own [character model](assets/kitten.rs) and [renderer](studio/src/render.rs). It is unaffiliated with Cat Cursor.
