# Inkstep 0.1.0 驗證紀錄

2026-12-28　·　Apple M5 Pro，24 GB，macOS 27.3　·　受測版本 [`0e30f4f`](https://github.com/Chi-An-Chen/inkstep/commit/0e30f4f7ad1e31d33c54955e36d05483d303bf01)

## 結論與測試範圍

Mac 版完成本機啟動、原生滑鼠操作、兩台螢幕的幾何檢查、動畫資產和短時間效能測試。Windows x64 完成交叉建置與靜態檢查，仍待實機試用。數字來自單一測試環境，無法代表其他機型、作業系統版本或所有應用程式。

### 實際使用取樣

使用 `proc_pid_rusage` 每秒取樣。CPU 以一顆邏輯核心為 100%，包含該程序的使用者與系統 CPU 時間。physical footprint 與 RSS 是兩種記憶體計量，後者包含行程的駐留映射，不能互相替代。兩次取樣均為混合操作，沒有控制使用者動作或選單開啟頻率。

| 版本 | 有效時間 | CPU 平均 | CPU 中位數 | 一秒峰值 | 平均 physical footprint | 平均 RSS |
|---|---:|---:|---:|---:|---:|---:|
| [`3c9c45b`](https://github.com/Chi-An-Chen/inkstep/commit/3c9c45b50e3f64f79afcfb37364efa04351f746f) | 150.6 秒 | 4.20% | 2.55% | 26.76% | 20.12 MiB | 59.37 MiB |
| [`0e30f4f`](https://github.com/Chi-An-Chen/inkstep/commit/0e30f4f7ad1e31d33c54955e36d05483d303bf01) | 34.1 秒 | 2.23% | 0.87% | 14.78% | 18.46 MiB | 53.10 MiB |

第二輪最高取樣為 physical footprint 27.19 MiB、RSS 73.44 MiB。原定 150 秒的第二輪取樣在應用程式正常結束後停止，取得 34 個完整區間。無法用兩次實際操作的平均值推算節省比例。兩輪平均 RSS 都超過 50 MiB，CPU 在部分一秒區間超過 5%。前一版峰值時的堆疊包含原生選單開啟及繪製，無法將所有峰值都歸因於同一來源。

### 開發期間的分項測試

1. 在同一版早期模型上，使用同一路徑從每幀搬移 NSPanel 改成優先位移單一 CALayer，並改用原始大小的貼圖。兩次各 6 秒，視窗搬移從 302 次降為 3 次，平均 CPU 從 8.37% 降為 4.07%。這是整組修改的效果。
2. 開發中以 AppKit 實際繪製小貓，在程式內輸入既定路徑，不移動作業系統的游標。每輪 12 秒，三輪平均 CPU 分別為 3.78%、3.87%、2.24%。共 2,157 個取樣全數可見，保護區、圖層位置、滑鼠穿透及焦點檢查均無違規。靜態睡眠與淡出後兩個無外部輸入的取樣段都無重繪，CPU 分別為 0.0043% 與 0.0017%。有外部滑鼠事件的兩段待機分別測到 0.90% 與 1.28%，沒有列入完全靜止的數字。這組測試早於左右揮爪細修及輸入優化，反映渲染與控制邏輯的負載，不涵蓋全部實際事件處理。
3. 為了分離輸入的成本，同時執行不繪圖的兩種取樣器 45 秒。舊版收到 1,334 個事件、執行 1,234 次更新，CPU 0.6354%。新版收到 213 個事件、執行 1,184 次更新，CPU 0.2136%。新版在追逐期間暫停重複的移動事件訂閱，保留按鈕和滾輪通知，動畫時鐘直接讀取當前位置。此項只比較輸入與調度，不能代表整個 App 的耗電。

### 互動與相容性

- 原生獨立測試視窗接收到短按、單行選字、多行反向選取、滑桿雙向拖動、捲動。複測時記錄到 7 次拖曳開始，黑貓都隱藏，浮動面板未取得鍵盤焦點。這些測試沒有覆蓋所有 App。
- 真實雙螢幕的工作區為 1728 × 1010 點、2×，以及 1920 × 1050 點、1×。測試使用程式內部樣本在兩台螢幕交替定位，四角與中心乘三種大小，共 30 次，無越界、落錯螢幕或搶焦點。尚未驗證熱插拔或跨睡眠喚醒。
- 新版原生檢查驗證選單建立、暫停與重啟滑鼠監聽、移動喚醒重新掛接，以及 App 本身透明圖層的輸出。沒有讀取螢幕背景。
- 共用核心 22 項測試與素材、ABI 3 項測試通過。包含 1,000 組固定種子的隨機停點、連續反向、邊緣退讓、微抖、拖選、捲動冷卻、閒置停繪和喚醒。619 張影格逐張檢查預乘透明通道與邊緣留白，重新產生的圖集與版本庫圖集逐位元組相同。
- Windows x64 產物為 GUI PE32+，檢查過圖示資源、Raw Input、UpdateLayeredWindow、Shell_NotifyIconW 與 DPI 匯入。沒有實機驗證點擊、混合 DPI、全螢幕或 CPU。本次也沒有做跨日續航、整機 GPU、WindowServer 或硬體輸入到螢幕呈現延遲的量測。

### 建置與打包複查

在 Apple Silicon 上分別以 Rust 1.88.0 與 1.101.0 跑過上述 25 項測試。Mac 版通過本機 ad-hoc 簽章檢查。Windows 版以 PowerShell 和 LLVM-MinGW 交叉編譯至 `x86_64-pc-windows-gnullvm`，未測試原生 MSVC 工具鏈。兩個平台的打包腳本都會附上程式授權、美術權利範圍和第三方聲明。複查使用建置產物，沒有重新量測上方的效能數據。

## 重現

在測試機先退出其他 Inkstep 實例。於專案根目錄執行，若另設了 CARGO_TARGET_DIR，請替換下列 target 路徑。

```sh
cargo test --workspace --release --locked
cargo build --release --features probe -p inkstep --locked
INK_PROBE=check ./target/release/inkstep
INK_PROBE=displays ./target/release/inkstep
INK_PROBE=bench INK_SECONDS=12 ./target/release/inkstep
INK_PROBE=live INK_SECONDS=90 ./target/release/inkstep
```

`check` 驗證選單、面板與事件監聽。`displays` 在已連接的螢幕上顯示小貓。`bench` 依序測試暫停、移動、選取後靜止、休息、睡眠與試演，並重複移動。沒有外部事件時的靜態數字須看 `external_inputs=0` 的行。`selection` 是選取後停止活動的負載，沒有測量持續移動滑鼠的拖曳成本。

`live` 輸出事件類別、滑鼠按鈕狀態和計數。僅在明確設定 `INK_SNAPSHOT` 時，`check` 才會另存自己的透明圖層。分享測試結果前請先閱讀[隱私說明](../SECURITY.md)。

要量測一般版本，先退出診斷版，於專案根目錄執行下列指令。取樣器會核對程序 PID 與執行檔絕對路徑，一旦程序結束或路徑不符就停止。

```sh
./scripts/build-mac.sh
mkdir -p scratch
xcrun clang -O2 scripts/measure-mac.c -o scratch/measure-mac
APP="$(pwd -P)/dist/Inkstep.app/Contents/MacOS/inkstep"
"$APP" &
PID=$!
./scratch/measure-mac "$PID" 150 "$APP"
```
