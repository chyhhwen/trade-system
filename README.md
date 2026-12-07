# 小小貿易系統?

給人練習台股的模擬交易網站。用虛擬的錢和真實的收盤資料練習，不會真的下單。

後端用 [Laravel Rust](https://laravel.com/rust)，前端用 React，資料庫用 MySQL。

> Laravel Rust 目前是 beta，1.0 之前的更新可能包含不相容的變更。

## 更新
- 模擬交易第一版
- 從 Laravel 9 (PHP) 改為 Laravel Rust + React + MySQL
- beta 系統雛形

## 功能
- [x] 登入系統
- [x] 資料傳輸：收盤後匯入證交所的上市股價
- [x] 時間限制：早上 9 點開盤前的委託算當天，之後的算下一個交易日
- [x] 清單暫存：自選股
- [x] 使用確認：下單前先確認金額、手續費和稅
- [x] 即時模式：設定富果行情 API 的金鑰後，盤中照即時行情撮合（只限個人使用）

## 模擬交易規則
- 新帳號有 1,000,000 元虛擬現金。
- 可以買賣上市的普通股和新台幣計價的 ETF，不包含上櫃股票、債券 ETF、特別股、TDR、ETN 和 REITs。
- 只有限價單，當天有效。開盤前可以取消，開盤後不行。
- 收盤後用當天的開盤、最高、最低價撮合：

  | | 用開盤價成交 | 用限價成交 | 不成交 |
  | --- | --- | --- | --- |
  | 買進 | 開盤價不高於限價 | 最低價不高於限價 | 其他情況，或整天只有一個上漲的價格（鎖漲停） |
  | 賣出 | 開盤價不低於限價 | 最高價不低於限價 | 其他情況，或整天只有一個下跌的價格（鎖跌停） |

  委託股數超過當天成交量也不會成交，而且不會只成交一部分。
- 手續費是成交金額的 0.1425%，1,000 股以上最低 20 元，零股最低 1 元。賣出時另收證交稅，股票 0.3%，ETF 0.1%。

還沒處理的部分：
- 股利、股票分割和減資。遇到時持股的股數和成本不會跟著調整，損益會不準。
- 國定假日。假日的委託會等到下一次有股價的那天撮合，這段期間不能取消。
- 當天買進當天賣出，以及漲跌停價格檢查。

設定即時行情後的規則見[即時模式](#即時模式)。

## 股價資料

```shell
cargo run -- prices:import
```

這會匯入最近一個交易日的收盤資料，並撮合等待中的委託。重複執行不會重複撮合。

排程每分鐘檢查一次。資料庫裡最新的股價比證交所應該已經公布的那天舊，就會匯入。平日 16:00（台北時間）以後以當天為準，之前以前一個平日為準。所以網站一啟動，一分鐘內就會補上錯過的最新一天。檔案還沒更新時，一小時後再試。國定假日在這裡看起來跟交易日一樣，所以放假期間會每小時試一次，直到下一個交易日的資料出來。

`npm run dev` 會一起啟動排程（`schedule:work`），正式環境則用 cron 每分鐘執行 `schedule:run`。匯入檔案只有最近一天，漏掉的日子補不回來，委託會改用下一次匯入的股價撮合。

資料來自臺灣證券交易所的[上市個股日成交資訊](https://data.gov.tw/dataset/11549)，依[政府資料開放授權條款](https://data.gov.tw/license)使用。條款規定要標示出處，所以頁尾的資料來源不能拿掉。公開的網站要用即時或延遲報價，需要另外和證交所簽約，所以預設只用收盤資料。

## 即時模式

只限個人使用。在 `.env` 填入[富果行情 API](https://developer.fugle.tw/docs/key/) 的金鑰，盤中就會照即時行情撮合；沒填就是上面的收盤撮合：

```ini
FUGLE_API_KEY=金鑰
```

- 早上 9 點到下午 1 點 25 分送出的整股委託，會先對照當下的五檔：買進看委賣、賣出看委買，限價以內的股數夠就馬上成交，價格用需要吃到的最遠一檔。
- 對不上的委託先掛著。之後哪一分鐘的成交價碰到限價，就照收盤撮合的規則，用那一分鐘的開盤價或限價成交。委託股數超過掛單後的成交量、或整天鎖漲跌停時不成交。
- 零股每分鐘撮合一次，所以零股委託都先掛著，等下一次撮合。1 點 25 分以後是收盤集合競價，這時送出的委託等收盤價。
- 還沒成交的委託在撮合日收盤前都能取消，收盤還沒成交就失效。下午 1 點半以後的委託算下一個交易日。
- 打開主頁或委託頁時，才會對照行情更新委託。收盤後的 `prices:import` 會先用當天的即時成交撮合，富果查不到時才改用收盤資料；這時盤中送出的委託只看收盤價，因為開盤、最高、最低價可能發生在下單之前。
- 免費方案每分鐘只能查 60 次。股票頁盤中每 5 秒更新一次報價，主頁和委託頁每檔有委託的股票要查 1 到 2 次。查不到時委託會先掛著，稍後再撮合。

富果的資料只限申請金鑰的人自己使用，不能提供給別人。填了金鑰的網站不要讓別人連到：伺服器維持只聽 `127.0.0.1`，不要部署到公開的網址，也不要把 `.env` 加進 git。證交所的使用條款禁止用程式抓取它的網頁，所以不要改用爬蟲。

## 使用技術
- 後端：Laravel Rust 0.1
- 前端：Inertia 3、React 19、TypeScript、Tailwind CSS 4、Vite Plus
- 資料庫：MySQL

## 環境需求
- [Rust](https://rustup.rs) 1.99 以上（Windows 另外需要 Visual Studio Build Tools 的 C++ 工具）
- [Node.js](https://nodejs.org) 24.11 以上的 24.x（或 22.18 以上的 22.x、26 以上）
- MySQL 8.0.19 以上，建議 8.4 LTS

> XAMPP 內建的「MySQL」其實是 MariaDB 10.4，不支援框架產生的 SQL，不能用在這個專案。

## 安裝

1. 安裝前端套件，並建立 `.env`：

   ```shell
   npm ci
   cp .env.example .env
   ```

2. 在 `.env` 填入自己的 MySQL 帳號密碼。密碼裡的特殊字元要做 URL 編碼，例如 `@` 寫成 `%40`：

   ```ini
   DB_CONNECTION=mysql
   DATABASE_URL=mysql://root:密碼@127.0.0.1/trade_system
   ```

3. 產生金鑰並建立資料表。資料庫不存在時，`migrate` 會詢問是否建立：

   ```shell
   cargo run -- key:generate
   cargo run -- migrate
   ```

## 開發

```shell
npm run dev
```

這會同時啟動伺服器、queue worker 和 Vite，修改程式後會自動重建。啟動後開啟 <http://127.0.0.1:8000>。每次怎麼開關 MySQL 和網站，見 [START.md](START.md)。

| 指令 | 用途 |
| --- | --- |
| `cargo run -- list` | 列出所有指令 |
| `cargo run -- route:list` | 列出路由 |
| `cargo run -- make:migration <名稱>` | 新增 migration |
| `cargo test` | 執行測試，使用另外建立的 `trade_system_1` 等資料庫，不會動到開發資料 |
| `cargo fmt`、`cargo clippy --all-targets` | Rust 排版與檢查 |
| `npm run check`、`npm run types:check` | 前端排版、lint 與型別檢查 |
| `npm run build` | 建置前端 |

如果有安裝 [Laravel CLI](https://laravel.com/rust/docs/installation#installing-the-laravel-cli)，可以用 `laravel dev` 代替 `npm run dev`，用 `laravel migrate` 代替 `cargo run -- migrate`，其他指令也一樣。

## 目錄
- `src/routes/`：路由
- `src/http/handlers/`：處理請求（相當於 PHP 版的 Controller）
- `src/actions/`：匯入股價、查即時行情、撮合與取消委託
- `src/console/`：指令與排程
- `src/models/`：資料模型
- `database/migrations/`：資料表 migration
- `resources/js/pages/`：React 頁面
- `tests/`：測試
