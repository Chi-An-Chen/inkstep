# Inkstep 黑貓游標

一隻跟著滑鼠走的小黑貓。移動時會轉身和跑步，停下來坐著看你，選取文字或拖曳物件時讓開。保留系統游標，貓咪與影子都可以點穿。

![Inkstep 內建試演](docs/Inkstep.gif)

## 開始使用

- **macOS 14 以上、Apple Silicon**　開啟 `Inkstep.app`，移動滑鼠。操作入口在螢幕頂端選單列的貓臉，Dock 不會多一個圖示。
- **Windows 11、Intel 或 AMD x64**　解壓縮後啟動 `Inkstep-Windows-x64.exe`。從系統匣的貓臉操作，找不到時展開隱藏圖示。此版已在 Mac 上交叉編譯，尚待 Windows 實機驗證。

第一次可以先選 **試演所有動作**。約 14 秒，點按或捲動即可中斷。這個示範只移動小貓，系統游標由你控制。遇到遮擋時仍以避讓為優先。

## 怎麼跟牠玩

預設使用 **輕巧** 和 **標準大小**。需要洗臉、打盹和翻滾，改用 **活潑**。兩種模式都沒有聲音。

| 你的動作 | 小貓的反應 |
|---|---|
| 緩慢移動、加速、反向 | 在 16 個方向之間轉身、走路、奔跑。快停下來時收腳煞車 |
| 停下來 | 退讓、眨眼、坐下。輕巧模式約 2.7 秒開始淡出，約 3.15 秒收起 |
| 輕點左鍵或右鍵 | 放開時揮對應的爪子。連點時限制觸發頻率 |
| 按一下滑鼠中鍵 | 雙爪跳起。沒有中鍵的觸控板也能在動作試演裡看到 |
| 按住約 0.18 秒、選取文字或拖曳 | 隱藏。放開後仍留白，移動約 14 個邏輯單位才回來 |
| 滾輪或觸控板捲動 | 輕巧模式收起。活潑模式短捲可翻滾一次，長捲則隱藏，連續慣性事件不反覆觸發 |
| 活潑模式快速左右來回晃動 | 足夠幅度的連續反向可觸發暈頭轉圈，之後冷卻 4 秒 |
| 活潑模式停留 | 約 4.2 秒洗臉、6.8 秒歪頭、8.2 秒伸懶腰、10.2 秒收腳捲尾巴、11 秒睡著。睡熟後停止繪製 |
| 叫醒睡著的貓 | 緩緩移動約 8 至 50 個邏輯單位，牠會抬頭起身。大幅移動時直接跟上 |

在 Mac，邏輯單位為點。Windows 會依螢幕縮放倍率換算。設定選單提供小、標準、大三個尺寸，以及暫停與結束。

- 暫停會停止動畫與全域滑鼠監聽。選「繼續跟隨」恢復。
- Mac 版可在選單勾選「在某個 App 隱藏」，切回該 App 後取消勾選即可恢復。大小、模式和排除項目會保存在本機。Windows 版的大小和模式只維持到程式結束。
- 常見全螢幕情境有自動讓位措施。遊戲、遠端桌面或分享螢幕前可直接暫停，無法保證所有第三方畫面擷取工具都會排除貓。
- 沒有鍵盤內容監聽、截圖辨識、網路請求、分析回傳、AI 串接或開機自動啟動。Mac 觀察前景 App 身分來套用排除設定。另行編譯的診斷版只在明確啟用測試參數時輸出測試資料。

## 實作

- [純 Rust 核心](core/src/lib.rs) 採單調時間與滑鼠取樣。輸出畫格、透明度、位置和下一次更新時間。靜態時回傳 0，等待外部事件喚醒。
- [避讓幾何](core/src/geometry.rs) 以指標左右各 48、上下各 20 個邏輯單位保留操作區。遇到邊界沿安全側滑開，無法取得安全位置便隱藏。它不解析文字、選單或工具提示內容，保護區外仍可能遮到畫面。
- [Mac](src/host.m) 用小型、非啟用式 AppKit 面板和 Core Animation。移動時只在需要越過面板時移窗，其他時間移動單一圖層。滑鼠移動事件負責喚醒，追逐期間改用單次定時器取樣，按鍵和滾輪保留事件通知。
- [Windows](src/windows.rs) 使用 Win32 透明分層視窗、滑鼠 Raw Input 和 Per-Monitor V2 DPI。貼圖未變時只移窗。可見時會低頻檢查前景狀態。註冊 Raw Input 失敗時退回位置與按鈕輪詢，這種情況沒有滾輪事件。
- [美術工具](studio/src/kitten.rs) 以原創的 3D 骨架、橢球和曲線產生 619 張 160 × 160 透明影格，方向鏡射後支援 16 向移動。兩平台共用相同資產，沒有載入外部角色模型。[快取](src/atlas.rs) 限制解碼圖像總量為 2 MiB，靜止無待辦影格時釋放。

## 建置與測試

需要 Rust stable 1.88 以上與 Cargo。本次驗證使用 Rust 1.101.0。已包含動畫素材與圖示，一般建置不需要 Blender、FFmpeg 或額外的常駐服務。

```sh
cargo test --workspace --release --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo fmt --all -- --check
```

在 Apple Silicon 安裝 Xcode Command Line Tools 後執行以下指令。成品使用本機 ad-hoc 簽章，未做 Developer ID 簽署或 Apple 公證。

```sh
./scripts/build-mac.sh
open dist/Inkstep.app
```

在 Windows x64 上使用 Visual Studio C++ 建置工具、Windows SDK 和 Rust MSVC 工具鏈。

```powershell
.\scripts\build-windows.ps1
```

在其他系統交叉編譯時，需安裝 `x86_64-pc-windows-gnullvm` Rust target 並將 LLVM-MinGW 的 bin 加入 PATH。

```sh
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
cargo build --release --locked -p inkstep --target x86_64-pc-windows-gnullvm
```

調整角色後，重新產生圖集。圖示和 README 動畫可以另外以 FFmpeg 更新，圖示腳本也需要 macOS iconutil。

```sh
cargo run -p inkstep-studio --locked --release -- bake assets/ink.pack
./scripts/bake-icons.sh
./scripts/showcase.sh
```

[實測方法與範圍](docs/validation.md) · [第三方元件授權](THIRD-PARTY-NOTICES.txt)
