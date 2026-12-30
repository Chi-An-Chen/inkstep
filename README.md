<img src="docs/Inkstep-icon.png" width="94" height="94" align="right" alt="Inkstep">

# Inkstep

[繁體中文](README.zh-TW.md) · [Build and run](#build-and-run) · [Contributing](CONTRIBUTING.md) · [Privacy and security](SECURITY.md)

Inkstep is a little black cat that follows your mouse on macOS and Windows. Stop moving and it turns to look at you. Start dragging to select text and it slips out of the way. Your cursor stays the same, and clicks pass through both the cat and its shadow.

![Inkstep walks, runs, reaches out with each paw, rolls over and curls up for a nap](docs/Inkstep.gif)

**Version 0.3.0 preview** · Build from source with Rust. Inkstep uses AppKit on macOS and Win32 on Windows. Both apps share the same Rust motion engine.

The app menus are in Traditional Chinese. This guide pairs English control names with the labels you'll see on screen.

| Target | Status | Controls |
| --- | --- | --- |
| macOS 14 or later on Apple Silicon | Tested on an M5 Pro running macOS 27.3.1, including 1× and 2× displays | Menu bar cat icon, no Dock icon |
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

## Customize your cat

Open **Settings** (設定…) from the cat menu. Move your mouse across the preview to see how quickly the cat catches up. While the settings window has focus, the desktop cat stays out of the way.

![Mac settings window showing a head rub, response choices, two skylines and the gallery](docs/Inkstep-window.gif)

On Mac, click the cat on the sill and watch just above its ear. The moon switches the Taipei skyline between sunset and night. The controls follow the system appearance. Windows has a native panel with its own preview area.

| Setting | What you can do |
| --- | --- |
| **Follow response** (跟隨手感) | Choose Soft (輕柔), Natural (自然, the default), or Snappy (俐落). Snappy catches up faster and may overshoot a sudden stop. |
| **Mode** | In Quiet (輕巧), the cat fades out after about 1.5, 3, or 6 seconds. In Playful (活潑), it stays around to play and nap. |
| **Action gallery** (動作圖鑑) | Preview 15 actions individually. Six switches control head rubs, taps and jumps, rolls, tail chases, dizzy spins, and edge peeks. You can still preview an action after disabling its trigger. |
| **Hidden apps** (隱藏清單) | Remove apps from the exclusion list. On Mac you can also add several apps at once. |
| **Match display refresh rate** (配合螢幕更新率) | Target up to 120 Hz during motion, depending on hardware and OS scheduling. Switch it off to target 60 Hz. |

For a meeting, choose **Pause for 15 minutes** (暫停 15 分鐘) from the cat menu. Inkstep resumes automatically. For longer breaks, choose **Pause** (暫停跟隨) and then **Resume** (繼續跟隨) when you're ready. Quitting clears either pause.

## Meet the cat

From the cat menu, choose **Preview all actions** (試演所有動作) to watch all 25 clips in 26 seconds. A click or scroll stops the preview. Your system pointer stays under your control.

**Quiet** (輕巧) is the default. The cat follows, slows down, turns to sit, and fades out after about three seconds. Small movements and clicks in place leave it hidden. Move about 24 logical units to bring it back. Right-clicking or scrolling hides the cat.

**Playful** (活潑) adds the gestures below. Start near the middle of the screen and let the kitten sit down.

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

Use the cat menu to choose **Small** (小), **Standard** (標準), or **Large** (大). Choose **Quit Inkstep** (結束 Inkstep) to exit.

To hide the cat in a specific app, bring that app to the front and choose **Hide in …** (在 … 隱藏) from the cat menu. Uncheck the same item to bring the cat back. Windows exclusions apply to all executables with the same file name.

## Limits and privacy

The cat leaves 48 logical units to each side of the pointer and 20 above and below. Large tooltips can extend beyond this area. Pause before screen sharing if you need the cat to stay out of the capture.

Mouse processing stays on the device. The regular build uses no networking, keystroke collection, screen capture or stored pointer paths. Both platforms save preferences and explicit exclusions locally. macOS uses the foreground app name and bundle identifier. Windows uses window information and executable names. See [privacy details](SECURITY.md). If Windows Raw Input registration fails, polling still supports movement and buttons, but scroll reactions are unavailable.

The cat stops animating after about 23 seconds at rest in Playful mode. The 3 MiB limit applies only to decoded frames. The [Mac validation notes (in Traditional Chinese)](docs/validation.md) distinguish memory footprint from RSS. Windows performance is unmeasured.

## License and credit

Software and documentation text are available under [MIT](LICENSE). **All rights to the cat model, illustrated skyline, icons, animations and visual previews are reserved.** The artwork includes the procedural character definition. Executables embed the atlas. Review the [artwork scope](ARTWORK.md) and [third-party notices](THIRD-PARTY-NOTICES.txt) before distributing a build.

Inspired by Bitan Paul’s [Cat Cursor](https://www.catcursor.space/). Inkstep is an independent project with its own [character model](assets/kitten.rs) and [renderer](studio/src/render.rs). It is unaffiliated with Cat Cursor.
