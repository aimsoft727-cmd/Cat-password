# Cat Password · macOS 預覽版

[English](README.md) | 繁體中文

一款以 macOS 為核心、安靜簡潔且離線優先的密碼與機密資料保險庫。
由 Rust 負責加密與持久化儲存，Tauri 透過作業系統的 WebView 載入本機 HTML/CSS/JavaScript 介面；不使用 Electron 執行環境，不需要註冊帳號，也不載入遠端內容或進行雲端同步。

> **僅供開發預覽。** Universal DMG 已通過原生打包驗證，但仍未完成實機安裝與啟動測試、Apple 公證及獨立安全審計。請僅使用測試資料，不要儲存真實密碼或私密金鑰。

## 0.2.0 Preview.1 新功能

- 獨立驗證碼入口、安全區分 SSH 公開／私密金鑰複製、保留搜尋結果及 Unicode 正規化搜尋、改善鍵盤與輸入法操作。
- 實驗性 Chrome 瀏覽器助手：逐站授權、支援的登入表單提交後顯示工具列儲存提示、於桌面 App 明確批准新增或更新相符帳號，並由使用者觸發同一 HTTPS 來源的填充。[安裝方式與限制](browser-extension/README.zh-TW.md)。
- Touch ID 已實作 macOS LocalAuthentication 與裝置限定的生物辨識鑰匙圈，啟用時需再次驗證主通行密語。**臨時簽章的預覽版不能啟用此功能，仍需符合 Apple Developer ID 及佈建描述檔要求的正式簽章與實機驗證。** 不會使用不安全的替代儲存方式。
- App 與助手支援 17 種離線介面語言；密碼庫格式不變。

## 目前預覽版功能

- 九種資料類型：登入帳密、API 憑證、SSH 金鑰、安全筆記、信用卡、身分資料、Wi-Fi、軟體授權及其他。
- 搜尋、標籤、收藏、新增／編輯／刪除項目，以及預設遮蔽機密資料與限時顯示。
- 使用密碼學安全的隨機數產生密碼、在本機計算標準六位數 SHA-1 TOTP 驗證碼、檢查較弱及重複使用的登入密碼。
- 主通行密語、靜態加密的中繼資料與欄位、閒置五分鐘自動鎖定、三十秒後盡力清除剪貼簿。
- 本機加密備份快照，下方提供手動還原指引。
- 曜石藍／瓷白新版介面、原創貓咪鑰匙孔圖標、跟隨系統的淺／深色外觀、清楚的密碼複製操作、TOTP 倒數與 Mac 鍵盤快捷鍵。參閱[設計說明](docs/DESIGN.zh-TW.md)。
- 17 種離線介面語言、自動跟隨系統地區語言、手動切換、本地化日期與數字，以及阿拉伯文右至左排版。參閱[國際化說明](docs/LOCALIZATION.zh-TW.md)。

## macOS 下載

[所有發布版本](https://github.com/aimsoft727-cmd/Cat-password/releases)。

**[下載 Cat Password v0.2.0-preview.1（Universal DMG，6.96 MiB）](https://github.com/aimsoft727-cmd/Cat-password/releases/download/v0.2.0-preview.1/Cat-Password-0.2.0-preview.1-macOS-universal.dmg)**，適用於 Apple Silicon 與 Intel Mac。

**[下載實驗性 Chrome 瀏覽器助手 ZIP](https://github.com/aimsoft727-cmd/Cat-password/releases/download/v0.2.0-preview.1/Cat-Password-0.2.0-preview.1-Chrome-companion.zip)** · [安裝方式與限制](browser-extension/README.zh-TW.md)

[版本發布說明](https://github.com/aimsoft727-cmd/Cat-password/releases/tag/v0.2.0-preview.1) · [DMG SHA-256](https://github.com/aimsoft727-cmd/Cat-password/releases/download/v0.2.0-preview.1/Cat-Password-0.2.0-preview.1-macOS-universal.dmg.sha256) · [Chrome SHA-256](https://github.com/aimsoft727-cmd/Cat-password/releases/download/v0.2.0-preview.1/Cat-Password-0.2.0-preview.1-Chrome-companion.zip.sha256)

此開發預覽版已通過原生 Rust App／本機瀏覽器通道測試、原生訊息執行檔 framing 測試、原生映像完整性、雙架構、臨時簽章及下載檔案校驗。設定的 macOS 12.0 最低版本並非已驗證的相容性保證；各 macOS 版本的實際安裝、啟動、實機 Chrome 整合及系統 WebView 行為仍待測試。請僅使用虛構測試資料。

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
[成功發布的 GitHub Actions 流程](https://github.com/aimsoft727-cmd/Cat-password/actions/runs/53148466661) 已於 macOS runner 建置及驗證 Universal DMG，並上傳與校驗發布檔案。

正式發布時，請在建置環境中安全設定 Apple Developer ID 憑證與公證流程。切勿將憑證內容或認證資訊放入本儲存庫。

## 驗證與測試

Rust 加密與儲存測試已在 Linux 及 macOS runner 通過。Chromium 前端測試除模擬 IPC 外，亦透過測試專用橋接程式操作真實 Rust 密碼庫核心，僅使用測試資料。原生打包及簽章已另行驗證；原生 Tauri IPC、系統剪貼簿、輔助使用與實機安裝啟動仍待測試。詳見[測試報告](docs/QA.zh-TW.md)。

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
