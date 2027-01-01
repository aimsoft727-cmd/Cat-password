# Cat Password｜從零開始的使用旅程與品質檢查

繁體中文 | [English](QA.md)

日期：2026-12-26。測試以虛構資料、隔離的暫存密碼庫執行，未使用任何真實密碼。

## 使用者旅程

這次並非只檢查靜態畫面。使用相同的 HTML/CSS/JavaScript 介面，透過測試用的標準輸入輸出橋接程式，直接呼叫真實 Rust 密碼庫核心。重新建立空白密碼庫、輸入錯誤、修正後再操作。

| 測試範圍 | 結果 |
|---|---|
| 首次使用 | 短密語、確認不符、顯示／隱藏、成功建立空白庫 |
| 日常工作 | 九種資料類型新增、檢視、編輯、收藏、搜尋、名稱排序、刪除及取消 |
| 錯誤與復原 | 無符合搜尋、空分類、錯誤 TOTP 種子、編輯中誤按 Escape、錯誤的解鎖密語 |
| 機密資料 | 遮蔽／顯示／隱藏、複製指令、驗證碼倒數；延遲回應時快速切換、鎖定後清除畫面 |
| 工具 | 安全中心、12–64 字元產生器操作、符號切換、建立加密備份並檢查檔案沒有測試明文 |
| 鍵盤 | 對話框焦點限制、搜尋快捷鍵、列表方向鍵與 Escape |
| 國際化 | 17 種語言切換、系統語言、持久化偏好、阿拉伯語 RTL、長中文／阿拉伯文／英文資料 |
| 裝置模擬 | 2560×1440、1440×900 @2x、900×620、768×1024、390×844 @3x、320×568；淺色及深色、觸控、減少動態效果、150% 縮放 |

重跑結果：七項 Rust 單元測試通過；真實核心＋Chromium 使用旅程與 17 語言介面 fixture 通過。另以互動預覽實際從空白庫開始，完成虛構登入與 TOTP 項目。

## 找到並修正的問題

- **首次使用不清楚：** 建立介面清楚顯示最低 12 字元與不可復原密語提示，錯誤定位到對應欄位。
- **搜尋後編輯項目會消失：** 儲存後清除舊搜尋條件，選取已儲存項目；無結果狀態有明確清除搜尋按鈕。
- **名稱排序看似可點但無作用：** 實作可切換方向的語系感知排序。
- **切換驗證器時非同步資料競爭：** 過時回應不能新增舊筆記或重新顯示鎖定前資料；視窗失焦時遮蔽機密。TOTP 更新不再使整個詳情區域反覆播報。
- **誤取消編輯：** 有變更時要求明確捨棄；可繼續原本表單，限制對話框焦點並在錯誤時保留輸入。
- **空白資料顯示成假的密碼圓點：** Rust 詳情回傳密碼存在狀態；沒有密碼不會顯示或複製不存在的機密。
- **小視窗與超寬螢幕：** 整組導覽可捲動，鎖定控制留在底部。平板與手機尺寸使用可收起導覽與清單／詳情切換；超寬螢幕限制資料欄閱讀寬度。窄視窗長標題不再擠壓編輯按鈕。
- **國際化與可操作性：** 174 個訊息鍵、17 語言；按鈕名稱與焦點提示；減少重複的登入標語、深色密碼區外的裝飾陰影及誤導性的空狀態。
- **桌面剪貼簿競態（原始碼檢閱）：** 複製時維持保險庫鎖的範圍，避免取得機密後、寫入前與鎖定流程交錯。仍需 Mac 原生測試。

## 相容性回歸測試（2026-12-28）

- 較舊的系統 WebKit 可能沒有 `Object.hasOwn`（[Safari 15.4](https://webkit.org/blog/12445/new-webkit-features-in-safari-15-4/) 才加入）。原來的本地化初始化會在註冊首次使用的表單事件前中止。改用區域自有屬性檢查函式，不修改全域 Object。
- 新增 Chromium fixture：載入前移除該 API，在 900×620 視窗中模擬空白庫，確認 17 種語言的首次使用畫面並以虛構密語建立密碼庫，包含繁體中文與阿拉伯文 RTL。原始碼未修正前測試失敗；修正後 17 語言與既有介面測試均通過。此為指定 API 的模擬測試，並非實際舊版 macOS WebKit 或原生 IPC 驗證。
- 修正已納入 main，供下一版預覽使用；未替換 v0.1.0-preview.1 DMG。舊版 WebKit 對話框輔助使用及實機首次啟動仍待測試。

## 設計參考

實際閱讀公開專案，不安裝、不執行第三方 skill 的腳本，也不複製其設計或品牌。

- [Taste Skill](https://github.com/Leonxlnx/taste-skill)（約 133.7k Star）：以真實主流程、焦點回復、不同尺寸與純粹文字優先，而不是為了截圖裝飾。
- [Impeccable](https://github.com/pbakaus/impeccable)（約 131k Star）：操作型介面重視一致性與精確性；審核後逐項修正，而非無理由推翻既有品牌。
- [Apple macOS 設計指引](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos) 與 [無障礙](https://developer.apple.com/design/human-interface-guidelines/accessibility)：支援視窗變更、鍵盤、不同輸入方式及舒適的操作區域。

## 重現

```sh
python3 scripts/build-i18n.py
cargo test --locked -p cat-vault
cargo build --locked -p cat-vault --example qa_bridge
# 安裝 Python playwright 並提供可執行的 Chromium 路徑
CHROMIUM_PATH=/path/to/chromium python3 tests/ui-preview.py
CHROMIUM_PATH=/path/to/chromium python3 tests/qa-journey.py
```

`qa_bridge` 僅為測試範例，不納入 App；不接受使用者提供的檔案路徑，也不開啟網路服務。每次只建立隔離暫存測試密碼庫。

## 尚未驗證

這不是 macOS 原生測試、真實使用者研究或獨立安全審計。Chromium 尺寸/DPR/觸控模擬不等於真實 iPhone、iPad 或 Safari/WebKit。Mac 的 Tauri IPC、系統剪貼簿清除、VoiceOver、原生睡眠／喚醒、簽章／公證、DMG 安裝及啟動需後續驗證。[v0.1.0-preview.1 發布](https://github.com/aimsoft727-cmd/Cat-password/releases/tag/v0.1.0-preview.1) 後續已通過原生打包、雙架構、臨時簽章及下載檔案完整性驗證，但未完成實機安裝與啟動、舊版 WebKit 相容性、Apple 公證或獨立安全審計。請勿使用開發預覽儲存真實機密。

## 0.2.0 使用體驗追加測試（2027-01-01）

- 九項 Rust 核心測試通過，包括清單僅回傳 TOTP 存在狀態、公開金鑰精確複製與鎖定後拒絕，以及再次驗證主通行密語失敗時保留已解鎖階段。真實核心＋Chromium 六種尺寸模擬旅程通過；獨立 17 語言 fixture 通過，包括保留搜尋結果、全半形／假名／重音搜尋、模擬輸入法 Escape、驗證碼入口，以及模擬瀏覽器或 Touch ID 確認。Mac 原生最小視窗仍為 900×620；更窄尺寸屬瀏覽器模擬。
- Chrome 助手 worker 測試替身、真實 Chromium 虛構表單提交（攔截所有網路請求），以及隔離 Rust 的訊息 framing、來源驗證、明確批准、重複防護、精確帳號更新、鎖定拒絕通過。Linux 執行環境拒絕實際 Unix socket 綁定；已新增原生 CI 的 socket 來回測試，不能宣稱 Linux 實際通道通過。實機 Mac／Chrome 原生訊息仍未驗證。
- Touch ID 原生模組已通過 Apple Silicon 與 Intel 目標型別檢查；成功註冊、取消、變更指紋、刪除鑰匙圈項目及鎖定競態仍需足夠簽章及專用實機。臨時簽章版安全停用 Touch ID，保留主通行密語解鎖。介面測試替身並非原生生物辨識或已安裝瀏覽器結果。參閱[助手說明](../browser-extension/README.zh-TW.md)及 [Touch ID 實機驗收](TOUCH-ID-NATIVE-QA.md)。
