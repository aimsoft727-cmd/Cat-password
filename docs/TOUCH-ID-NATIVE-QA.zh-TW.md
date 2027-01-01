# Touch ID 原生驗收
[English](TOUCH-ID-NATIVE-QA.md) | 繁體中文

只用虛構帳密與主通行密語。須具備正確 Apple Developer ID 簽章及對應 App 專用鑰匙圈存取群組的 macOS 建置；不使用廣泛鑰匙圈權限、不受保護的密語儲存或舊版鑰匙圈備援。

- 在已註冊 Touch ID 的測試 Mac 上，輸入主通行密語後明確啟用；錯誤密語不得建立鑰匙圈項目或改動當前密碼庫。確認使用者了解主通行密語會存於生物辨識保護的系統鑰匙圈。
- 鎖定後點選 Touch ID，系統應顯示生物辨識提示。取消、辨識失敗或感應器不可用時保持鎖定，不使用 OS 登入密碼替代。
- 重新鎖定，以主通行密語解鎖；明確停用 Touch ID、鎖定和重新啟動，確認密語仍可解鎖且鑰匙圈項目已移除。
- 在專用測試裝置上變更指紋註冊集合，舊項目應失效；用主通行密語復原後重新明確啟用，既有密碼庫內容不得遺失。
- 測試系統提示存在時的鎖定、退出與競態，確認不會逾時後意外解鎖。鎖定前端不可殘留機密，密語不得經由瀏覽器 IPC、紀錄、遙測、CLI 參數或 stdout 傳出。
- 無 Touch ID、臨時簽章或缺少存取群組時須安全停用，不建立不受保護的項目。跨目標 Rust 型別檢查不代表實機簽章、Keychain 執行、系統提示或驗收測試已通過。

參考：[Apple biometryCurrentSet](https://developer.apple.com/documentation/security/secaccesscontrolcreateflags/biometrycurrentset)、[macOS Keychain 說明](https://developer.apple.com/documentation/technotes/tn3137-on-mac-keychains)。
