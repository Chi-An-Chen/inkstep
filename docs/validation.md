# Inkstep 0.2.0 驗證紀錄

2026-12-29 · Apple M5 Pro，24 GB，macOS 27.3 · [固定路徑短測 a3711f5](https://github.com/Chi-An-Chen/inkstep/commit/a3711f55f128d635f49acec7be96f05772e72d7e)

本頁區分原生視窗操作、固定路徑量測、純 Rust 模擬和交叉編譯。數據來自一台 Mac，不能代表其他機型、整機耗電或 Windows 上的表現。[0.1.0 的早期測試](validation-0.1.0.md)另存供對照。

## Mac 原生操作

- 用獨立 AppKit 測試視窗操作按鈕、單行與反向多行選字、雙擊單字、開啟右鍵選單、滑桿雙向拖動和上下捲動。測試視窗有收到按鈕點擊，曾選取 31、230 和 162 個字元，滑桿從 0 拖到 88 再回到 16，捲動位置從 0 到 468 再回到 0。
- 這輪使用 0.2.0 開發版和原生視窗操作工具。在 90 秒事件紀錄中，7 次左鍵拖曳開始時小貓皆已隱藏。91 筆事件或可見狀態變化紀錄中，沒有違反保護區、失去滑鼠穿透或浮動面板變成鍵盤焦點的紀錄。這些是狀態取樣，無法證明每個畫面、每個 App 都不遮擋。
- 在候選版驗證選單建立、暫停與恢復、移動監聽解除與重新掛接，以及小貓自己的透明圖層。兩台實際螢幕工作區為 1728 × 1010 點（2×）與 1920 × 1050 點（1×）。以程式內部樣本交替定位到四角和中央，三種大小共 30 個位置，無越界、落錯螢幕或搶焦點。
- 系統圖示服務能讀到新圖示。Mac App 為 arm64，採本機 ad-hoc 簽章，沒有 Developer ID 簽署或公證。尚未涵蓋熱插拔、所有全螢幕模式、長時間跨睡眠喚醒或各種觸控板慣性設定。

## 相同路徑的短測

從 [0.1.0 的 b80ada7](https://github.com/Chi-An-Chen/inkstep/commit/b80ada744f352ffc533e1319931140bb2f43c51b) 和本版分別建置帶有 `probe` 的 release。兩版同日依序測試，每版三段各 12 秒。以相同方程式在 AppKit 視窗中移動黑貓，約每秒 60 次更新，未移動真實游標。三段之間會穿插其他狀態及該版內建的試演。舊版試演約 14 秒，新版約 26 秒，兩段試演未納入移動平均。

| 版本 | 三段移動 CPU | 平均 CPU | 段末平均實體記憶體負擔 | 段末平均 RSS | 可見取樣 | 保護區或視窗檢查失敗 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 0.1.0 | 2.50%、1.96%、2.40% | 2.29% | 20.22 MiB | 58.96 MiB | 2157 / 2157 | 0 |
| 0.2.0 | 2.25%、1.26%、1.58% | 1.70% | 28.90 MiB | 61.77 MiB | 2157 / 2157 | 0 |

CPU 使用程序的系統與使用者時間，以單一邏輯核心為 100%。記憶體欄位是每段結束時的三次取樣平均，實體記憶體負擔指 physical footprint，RSS 則包含駐留映射。兩者不可相加。這次新版的 CPU 平均較低，記憶體較高。測試時的系統負載和前一階段的視窗資源均可能影響結果，不能推算固定的節能比例。

新版的 `rest` 和 `sleep` 各 12 秒，在零外部事件下都沒有重繪，平均 CPU 分別為 0.0015% 和 0.0033%。這兩段在開始取樣前已將內部時鐘推進至完全靜止，未包含進入休息或睡眠的動畫。舊版相應兩段有外部事件，故不直接比較。這個測試未計入 WindowServer、GPU 或整機電池消耗。

## 一般版與離屏量測

固定路徑的短測之後，補上了按住滑鼠同時捲動的處理。兩個操作重疊時立即隱藏，既不揮爪也不翻滾。這項修正在[最終一般版 a73a2f5](https://github.com/Chi-An-Chen/inkstep/commit/a73a2f54a7ba0fee84dd8f940bba3a6edaa97973)完成。修正前的一般版量測到第 474 筆時由測試者停止，以便更換版本。兩段一般版資料分開列出。

| 一般版 | 約每秒一筆 | 期間平均 CPU | 一秒峰值 | 平均實體記憶體負擔 | 平均 RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| 按住並捲動修正前 | 474 | 0.26% | 3.59% | 17.02 MiB | 50.10 MiB |
| 修正後 | 22 | 1.70% | 7.77% | 23.35 MiB | 56.20 MiB |

修正後的使用者介面程序正常結束，取樣器隨後停止。上述兩段的操作內容沒有控制，前段包含大量靜止時間，後段樣本很少。不能由此推斷新舊版的負載差異或日常平均，也沒有對一般版做連續兩小時可見視窗量測。

另外提供選用的離屏耐久測試，確認在重複移動與休息時，黑貓會持續更新且不侵入保護區。它以每分鐘一輪的內部樣本驅動 Rust 核心、圖集解碼、AppKit 面板與圖層，包含移動、拖曳、捲動、畫圈、靜止、入睡、點按和淡出。測試不顯示面板，不建立選單列圖示，也不註冊滑鼠監聽。它省略了真實輸入與上屏合成成本。

## 動作、影格與流暢度

- 最終一般版以 Rust 1.88.0 和 1.101.0 分別跑過 Mac 工作區 48 項測試。涵蓋手勢與避讓、素材、快取、AppKit 介面佈局及模型銜接。以合成輸入覆蓋雙擊、睡眠喚醒、慢速討摸、畫圈、捲動與冷卻、跨 App 和跨螢幕拖曳、邊緣探頭及 1,000 組固定種子的隨機停點。[混合輸入測試](../core/tests/mixed.rs)另跑過 200 萬筆合成狀態，包含 2,500 次停止輸入後的計時器檢查。
- 25 組動作共 965 張影格，逐格檢查透明邊界和預乘色彩。使用相同工具鏈重新產生的圖集與版本庫逐位元組相同。新增的轉身收腳與站姿、坐姿使用相同端點。3 MiB 解碼快取可容納 Mac 上完整的 24 張呼吸影格，連播兩輪的測試只解碼 24 次。
- [固定路徑模擬](../core/examples/cadence.rs)以 30、45、60、90、120 Hz 向 Rust 核心輸入相同的 30 秒移動。相鄰可見取樣的位移第 95 百分位分別為 14.56、9.49、7.07、5.10、4.12 點。30 Hz 有一個取樣因避讓不可見，其他四組全數可見。保留移動時約 16 ms 的更新間隔。此項比較邏輯位置，未測螢幕實際更新率或輸入延遲。

## Windows 驗證範圍

在 Apple Silicon 以 PowerShell、LLVM-MinGW 與 `x86_64-pc-windows-gnullvm` 交叉建置 x64 GUI 執行檔和編譯測試，檢查 PE 圖示、Raw Input、分層視窗、系統匣、DPI 與設定相關匯入。以 Rust 1.88.0 對 `x86_64-pc-windows-msvc` 執行 `cargo check`，未進行原生 MSVC 連結。尚未在 Windows 實機確認登錄檔持久化、系統匣、權限、混合 DPI、全螢幕或效能。

## 重現

請先結束其他 Inkstep 實例。若另設了 `CARGO_TARGET_DIR`，請替換下方的 `target` 路徑。Windows 的建置方式與圖集比對見[貢獻指南](../CONTRIBUTING.md)。

```sh
cargo test --workspace --release --locked
cargo run --release --locked -p inkstep-core --example cadence
cargo build --release --features probe -p inkstep --locked
INK_PROBE=check ./target/release/inkstep
INK_PROBE=displays ./target/release/inkstep
INK_PROBE=bench INK_SECONDS=12 ./target/release/inkstep
INK_PROBE=live INK_SECONDS=90 ./target/release/inkstep
```

`check` 只在另設 `INK_SNAPSHOT` 時寫出自己的透明圖層。`displays` 會在已連接的顯示器上顯示小貓。`bench` 的 `selection` 是拖選後靜止的狀態，並未測量持續拖動的負載。`live` 輸出事件類別、按鈕狀態和計數。分享測試結果前請閱讀[安全與隱私說明](../SECURITY.md)。

要量測一般版，可另建置並執行下列指令。取樣器會核對程序 PID 和執行檔路徑，程序結束或路徑不符就停止。參數 7200 表示約每秒一筆，共 7200 筆。

```sh
./scripts/build-mac.sh
mkdir -p scratch
xcrun clang -O2 scripts/measure-mac.c -o scratch/measure-mac
APP="$(pwd -P)/dist/Inkstep.app/Contents/MacOS/inkstep"
"$APP" &
PID=$!
./scratch/measure-mac "$PID" 7200 "$APP" > scratch/usage.csv
```

要在 Mac 重現兩小時的離屏測試，請先依上面指令編譯診斷版和取樣器。下例將內部檢查結果與程序資源分開紀錄。取樣器核對 PID 與路徑，在受測程式依時限離開時會回傳 3。請分別確認程式的退出狀態、最終經過時間及違規次數。

```sh
APP="$(pwd -P)/target/release/inkstep"
INK_PROBE=soak INK_SECONDS=7200 "$APP" > scratch/offscreen-frames.csv &
PID=$!
./scratch/measure-mac "$PID" 7300 "$APP" > scratch/offscreen-stats.csv || test "$?" -eq 3
wait "$PID"
tail -n 1 scratch/offscreen-frames.csv
```
