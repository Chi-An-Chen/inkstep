# Security and privacy

## Reporting a security problem

Use **Security → Report a vulnerability** on this repository if the button is available. Otherwise, open an issue asking for a private contact channel. Leave out the details until a private channel is established. [GitHub's guide to private reporting](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately) explains the options.

For ordinary bugs, include the platform, app revision, display scaling, interaction mode and minimal steps. Remove account names, file paths, document text, credentials and unrelated windows from anything you share. A small example using invented text is usually enough.

## What the app observes

- Movement, mouse button and wheel events drive local animation. The overlay passes clicks through and leaves the system cursor in place.
- macOS uses the foreground app's name and bundle ID for per-app hiding. Size, mode, follow response, fade timing, gesture switches, refresh preference, skyline and selected bundle IDs are stored in local preferences. The app picker reads the bundle ID from each application you select.
- Windows reads cursor visibility, monitor and DPI information, menu state and foreground window properties such as class, style and bounds. Its button queries are limited to mouse buttons. When the tray menu opens, or when exclusions are enabled and the foreground app changes, Windows can query an executable path. Only the file name is kept. Size, mode, follow response, fade timing, gesture switches, refresh preference and explicitly selected names are stored under the current user’s `Software\Inkstep` registry key. Two executables with the same file name share an exclusion.
- The regular build has no network client, analytics, keystroke collection or screen capture. It keeps recent pointer state in memory for movement and gesture detection. Pause removes the mouse monitors. Quit ends the process.

## Optional developer diagnostics

A macOS build compiled with the `probe` feature can print event types, mouse-button state, display geometry, timing and process statistics. The `check` mode can write an image of Inkstep's own layer when an explicit `INK_SNAPSHOT` path is supplied. The `settings` mode exercises a temporary preferences suite and can write views from the settings window into a directory supplied through `INK_SNAPSHOT`. Use a new, empty destination and review the output before sharing it. The `refresh` mode draws a synthetic path on the display. The opt-in `soak` mode runs a synthetic test without showing the window, creating a menu item or registering mouse monitors. The separate measurement helper reads counters for the PID and executable path you supply.

## 安全通報與隱私

若發現安全問題，請優先使用 GitHub 的私人漏洞回報按鈕。若沒有按鈕，請先在 Issue 詢問私下聯絡方式，等建立私人管道後再提供細節。一般錯誤可附上系統、顯示比例、模式和重現步驟。請先遮蔽個人資料，避免直接貼出整份診斷紀錄、真實文件、金鑰或螢幕畫面。

一般版本僅在本機處理滑鼠事件，沒有鍵盤內容收集、螢幕錄製或網路回傳。Mac 版保存使用者選擇的排除 App 識別碼、大小、互動模式、跟隨手感、淡出時間、動作開關、更新率偏好與日夜窗景。Windows 版查詢前景視窗類別、大小、樣式、選單狀態與游標可見性。開啟系統匣選單或啟用排除清單後切換應用程式時，會短暫查詢執行檔路徑，僅保留檔名。使用者設定與指定排除的執行檔名稱保存在目前使用者的登錄檔，同名程式共用排除設定。測試版可輸出滑鼠事件類別、按鈕狀態、螢幕與效能數據，詳細用法見[驗證紀錄](docs/validation.md)。
