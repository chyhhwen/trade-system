# 啟動與關閉

每次要用網站時，先開 MySQL，再啟動網站；用完反過來關掉。第一次使用請先照 [README 的安裝步驟](README.md#安裝)建立 `.env` 和資料表。

## 1. 開 MySQL

MySQL 在 Windows 上是一個背景服務，開關服務需要系統管理員權限。

1. 按開始，輸入 `cmd`，在「命令提示字元」上按右鍵，選「以系統管理員身分執行」。
2. 輸入：

   ```bat
   net start MySQL
   ```

   看到「MySQL 服務已經啟動成功」就好了。如果顯示「要求的服務已經啟動」，代表本來就開著。

不想打指令的話，也可以按 Win + R，輸入 `services.msc`，在清單裡找到 MySQL，按左邊的「啟動」。

服務名稱是安裝 MySQL 時決定的，有些電腦叫 `MySQL80` 或 `MySQL84`。`net start` 說「服務名稱無效」時，用這個指令查名稱，再把查到的 `SERVICE_NAME` 換進上面的指令：

```bat
sc query state= all | findstr /i mysql
```

macOS 用 Homebrew 安裝的話是 `brew services start mysql`，Linux 通常是 `sudo systemctl start mysql`。

## 2. 啟動網站

在專案資料夾開一般的命令提示字元或終端機（不用系統管理員）：

```shell
npm run dev
```

這會同時啟動伺服器、queue worker、排程和 Vite。第一次要編譯幾分鐘，看到這行就好了：

```text
[server] Server running at `http://127.0.0.1:8000`. Press Ctrl+C to stop.
```

接著用瀏覽器開 <http://127.0.0.1:8000>。

`127.0.0.1` 和 `localhost` 都是指自己這台電腦，所以 <http://localhost:8000> 也會開到同一個網站。不過瀏覽器把它們當成兩個網站，登入狀態分開記，固定用其中一個比較不會搞混。

`npm run dev` 開著的時候，改程式或 `.env` 都會自動重建，重新整理頁面就好。

排程每分鐘檢查一次股價。股票清單如果還停在之前的日期，網站開著一分鐘內就會匯入證交所最新的收盤資料，視窗裡會出現 `[schedule]` 開頭的 `prices:import` 這行。平日 16:00 以後才有當天的資料，所以盤中清單顯示的是前一個交易日。

## 3. 用完關掉

1. 在執行 `npm run dev` 的視窗按 Ctrl + C，伺服器、queue worker、排程和 Vite 會一起停。
2. 在系統管理員的命令提示字元輸入：

   ```bat
   net stop MySQL
   ```

## 常見問題

- **`net start` 顯示「系統發生錯誤 5。存取被拒。」**：命令提示字元不是用系統管理員身分開的，照第 1 步重開一個。
- **頁面或 `npm run dev` 的視窗出現 `couldn't connect to database ... make sure the database server is running`**：MySQL 沒開。如果已經開了，檢查 `.env` 的 `DATABASE_URL` 帳號密碼。
- **瀏覽器顯示無法連上這個網站**：`npm run dev` 還在編譯、已經停了，或是出錯了，看它的視窗裡的訊息。
- **8000 埠被別的程式占用**：在 `.env` 加上 `SERVER_PORT=8001`，`APP_URL` 也改成 `http://127.0.0.1:8001`，之後改開 <http://127.0.0.1:8001>。
- **別台電腦或手機連不到**：伺服器只接受這台電腦的連線，這是故意的。填了富果的金鑰時更不能讓別人連到，原因見 [README 的即時模式](README.md#即時模式)。
