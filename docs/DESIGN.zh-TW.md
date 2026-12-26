# Cat Password：安靜而精準的私密空間

[English](DESIGN.md) | 繁體中文

## 設計研究與檢討

第一版的三欄式佈局在功能上實用，但整體綠色過於一致、資訊密度較高，視覺辨識度接近一般管理後台。此次重新設計借鑑下列作品與設計方法的原則，不複製其原始程式碼、圖像或品牌識別：

- [Anthropic Frontend Design Skill](https://github.com/anthropics/skills/tree/main/skills/frontend-design)：建立貼合產品的視覺辨識度，避免套用制式界面。
- [UI/UX Pro Max](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill)：為安全與生產力工具建立有意圖的設計系統，檢查焦點、對比、右至左排版及響應式狀態。
- [Impeccable](https://github.com/pbakaus/impeccable)：檢討資訊層級與操作阻力，去除多餘卡片裝飾，驗證實際互動。
- [Things 3 的 macOS 設計](https://culturedcode.com/things/blog/2025/09/things-for-os-26/)與 [Apple 2026 App Store Awards](https://developer.apple.com/app-store/app-store-awards-2026/)：充足而有效率的留白、克制的側邊導覽、一致且容易辨識的互動模式。
- [2024 Apple Design Awards](https://developer.apple.com/design/awards/2024/)：Crouton 展現清楚的資訊組織與任務導向操作；[2025 入圍作品](https://developer.apple.com/design/awards/2025/)中的 iA Writer 則重視專注工作。
- [Paste 的 Mac 改版](https://pasteapp.io/blog/paste-in-liquid-glass)及 [Apple macOS 設計指引](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos)：讓常用功能近在手邊，減少裝飾，並優先支援鍵盤操作。

## 視覺方向：曜石藍 / 瓷白

把產品做成安靜、具精密感的私密工具。低調礦物藍作為重點，選取的資料與深色密碼區成為核心視覺，而非側邊欄。
原創貓咪與鑰匙孔圖形形成品牌識別，不模仿商業產品標誌。中性色、系統字體及充足水平間距讓資料清晰易讀。

- 畫布 `#F4F6F9`、清單 `#FAFBFD`、紙白 `#FFFFFF`。
- 主要文字 `#1C263B`、次要文字 `#56647B`、輔助文字 `#5D6B80`。
- 主操作及焦點色 `#3159BF`、選取色 `#E8EEFC`。
- 深色密碼區 `#17243F`、高對比文字 `#F1F5FF`。
- 深色模式使用石墨色 `#121924`，搭配礦物藍 `#A5BDFF`。
- 採用原生系統字體、清楚的 13–15 px 介面字級與 28–32 px 標題，等寬字體僅用於機密資料及驗證碼。
- 減少陰影、使用克制的外框及 8／12／16／22 尺度圓角；選取項目及深色密碼區有明確視覺差異。
- 增加有文字的新增／複製按鈕、TOTP 倒數進度、鍵盤快捷鍵、系統外觀及右至左語言支援。
- 保留離線 Rust 後端、本機靜態資源與 17 種語言，不從網路載入圖像，不以裝飾按鈕假裝具備未實作功能，也不宣稱已完成安全審計。

## 驗證

以 1280×820 及最小視窗大小執行 UI 測試，涵蓋淺色／深色、繁體中文與阿拉伯文右至左排版，以及 17 種語言切換、顯示／複製機密、TOTP、編輯、產生器、安全中心、備份與鎖定。
仍需完成 macOS 原生介面測試及安全審查才可正式使用。

## 使用旅程與 QA

[完整端到端品質檢查與修正紀錄](QA.zh-TW.md)
