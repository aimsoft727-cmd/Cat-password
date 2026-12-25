# Cat Password · macOS 預覽版

[English](README.md) | 繁體中文

一款以 macOS 為核心、安靜簡潔且離線優先的密碼與機密資料保險庫。
由 Rust 負責加密與持久化儲存，Tauri 透過作業系統的 WebView 載入本機 HTML/CSS/JavaScript 介面；不使用 Electron 執行環境，不需要註冊帳號，也不載入遠端內容或進行雲端同步。

> **僅供開發預覽。** 本程式碼尚未經過安全審計，macOS 原生外殼仍需完成編譯及實機測試，目前不適合儲存真實密碼或私密金鑰。在完成安全發布條件前，請使用測試資料。

## 目前預覽版功能

- 九種資料類型：登入帳密、API 憑證、SSH 金鑰、安全筆記、信用卡、身分資料、Wi-Fi、軟體授權及其他。
- 搜尋、標籤、收藏、新增／編輯／刪除項目，以及預設遮蔽機密資料與限時顯示。
- 使用密碼學安全的隨機數產生密碼、在本機計算標準六位數 SHA-1 TOTP 驗證碼、檢查較弱及重複使用的登入密碼。
- 主通行密語、靜態加密的中繼資料與欄位、閒置五分鐘自動鎖定、三十秒後盡力清除剪貼簿。
- 本機加密備份快照，下方提供手動還原指引。
- 曜石藍／瓷白新版介面、原創貓咪鑰匙孔圖標、跟隨系統的淺／深色外觀、清楚的密碼複製操作、TOTP 倒數與 Mac 鍵盤快捷鍵。參閱[設計說明](docs/DESIGN.zh-TW.md)。
- 17 種離線介面語言、自動跟隨系統地區語言、手動切換、本地化日期與數字，以及阿拉伯文右至左排版。參閱[國際化說明](docs/LOCALIZATION.zh-TW.md)。

## 在 Mac 上建置

請從官方管道安裝 Xcode 命令列工具與 Rust，使用符合 macOS 版本的 Xcode 及最新穩定版 Rust 工具鏈。
在儲存庫根目錄執行：

```sh
xcode-select --install
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo install tauri-cli --version '^2' --locked
cargo test -p cat-vault --release --locked
cargo tauri dev
```

建立同時支援 Apple Silicon 與 Intel 的通用開發版磁碟映像檔：

```sh
APPLE_SIGNING_IDENTITY=- cargo tauri build --target universal-apple-darwin --bundles dmg -- --locked
```

預期輸出：`target/universal-apple-darwin/release/bundle/dmg/*.dmg`。
這是以臨時簽章（ad-hoc signing）簽署的開發預覽版，並非已由 Developer ID 簽署及經 Apple 公證的正式發布版本。
`.github/workflows/macos.yml` 已設定 GitHub Actions 流程，於真正的 Mac runner 建置 DMG、執行核心測試並上傳校驗碼。首次原生建置尚未驗證完成。

正式發布時，請在建置環境中安全設定 Apple Developer ID 憑證與公證流程。切勿將憑證內容或認證資訊放入本儲存庫。

## 驗證與測試

Rust 加密及儲存測試已在 Linux 執行並通過。前端介面使用模擬 IPC 與測試資料，透過無頭 Chromium 驗證操作流程。這些測試並未驗證原生 Tauri IPC、剪貼簿、簽章、打包或實際 macOS 啟動。

```sh
cargo test -p cat-vault --release --locked
node --check ui/app.js
# 選用：瀏覽器測試（需 Python Playwright 及相容的 Chromium 執行檔）
CHROMIUM_PATH=/path/to/chromium python3 tests/ui-preview.py
```

## 資料與備份

Tauri 原生外殼將加密密碼庫儲存於應用程式專用的本機資料目錄。
在 macOS 上通常為 `~/Library/Application Support/com.catpassword.desktop/`。
切勿提交 `vault.cat`、備份檔或任何真實憑證至 Git。請使用應用程式的備份工具建立加密快照，並將快照保存在獨立且可信任的儲存裝置中。

手動還原（預覽版）：先完全退出應用程式，保留現有加密密碼庫檔案，再將可信任的備份快照複製至密碼庫路徑並命名為 `vault.cat`。重新啟動後，使用該快照的主通行密語解鎖。切勿覆寫唯一的備份。如果忘記主通行密語，資料將無法復原。

另請參閱[安全說明](docs/SECURITY.zh-TW.md)與[產品路線圖](docs/ROADMAP.zh-TW.md)。
