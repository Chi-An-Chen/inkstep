<img src="docs/Inkstep-icon.png" width="94" height="94" align="right" alt="Inkstep">

# Inkstep

[繁體中文](README.md) · [Development](CONTRIBUTING.md) · [Privacy and security](SECURITY.md)

A small black cat follows your mouse. Watch it turn to look at you, tuck its paws into a loaf, or step aside when you drag to select text. The system pointer keeps its normal shape and click position. Clicks pass through the cat and its shadow.

![Inkstep walks, runs, reaches out with each paw, rolls over and curls up for a nap](docs/Inkstep.gif)

**0.2.0 preview.** Build from source. The app menus are in Traditional Chinese. The two native desktop apps share a Rust motion engine.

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

## Meet the cat

From the cat menu, choose **試演所有動作** to watch all 25 clips in 26 seconds. A click or scroll stops the preview. Your system pointer stays under your control.

**輕巧 · Quiet** is the default. The cat follows, brakes, turns to sit and fades out after about three seconds. Small corrections and clicks in place leave it hidden. Move about 24 logical units to bring it back. Right clicks and scrolling clear the area.

**活潑 · Playful** adds the gestures below. Start near the middle of the screen and let the kitten sit down.

| Gesture | Response |
| --- | --- |
| Approach slowly, then stop for about 0.3 seconds, leaving space between the pointer and the cat | The kitten leans into a head rub, folds its ears and smiles |
| Draw a small circle in either direction in about 0.4–1.8 seconds, around 80 points across | It turns to chase its tail |
| Rest by the left or right work-area edge for about 0.7 seconds, away from corners | A curious face peeks around the edge |
| Stop after a quick dash | A crouch, wiggle and tiny pounce, or a little paw flick |
| Tap left, right or middle | A matching paw wave, or a two-paw jump for the middle button |
| Scroll briefly, then pause | A roll after the gesture ends. Longer scrolling keeps the cat out of view |
| Shake the pointer back and forth with wide strokes | A dizzy spin |
| Rest for about four seconds | One of several responses including kneading, tucking into a loaf, yawning, washing, tilting or stretching. Sometimes the cat just sits |
| Let the cat sleep after about 11 seconds, then tap or nudge very slightly | One sleepy eye opens. A larger movement wakes the cat |

Both modes are silent. Dragging or holding a button for about 180 ms hides the kitten until you move again. Short cooldowns prevent repeated tricks. Pointer clearance comes first.

Choose **小**, **標準** or **大** for size, **暫停跟隨** to pause, **繼續跟隨** to resume and **結束 Inkstep** to quit. **在 … 隱藏** excludes the foreground app. Return to it and uncheck the item to restore the cat. Windows exclusions apply to all executables with the same file name.

## Limits and privacy

The cat leaves 48 logical units to each side of the pointer and 20 above and below. Large tooltips can extend beyond this area. Pause before screen sharing if you need the cat to stay out of the capture.

Mouse processing stays on the device. The regular build uses no networking, keystroke collection, screen capture or stored pointer paths. Both platforms save size, mode and explicit exclusions locally. macOS uses the foreground app name and bundle identifier. Windows uses window information and executable names. See [privacy details](SECURITY.md). If Windows Raw Input registration fails, polling still supports movement and buttons, but scroll reactions are unavailable.

The cat stops animating after about 23 seconds at rest in Playful mode. The 3 MiB limit applies only to decoded frames. The [Mac validation notes](docs/validation.md) distinguish memory footprint from RSS. Windows performance is unmeasured.

## License and credit

Software and documentation text are available under [MIT](LICENSE). **All rights to the cat model, icons, animations and visual previews are reserved.** The artwork includes the procedural character definition. Executables embed the atlas. Review the [artwork scope](ARTWORK.md) and [third-party notices](THIRD-PARTY-NOTICES.txt) before distributing a build.

Inspired by Bitan Paul’s [Cat Cursor](https://www.catcursor.space/). Inkstep is an independent project with its own [character model](assets/kitten.rs) and [renderer](studio/src/render.rs). It is unaffiliated with Cat Cursor.
