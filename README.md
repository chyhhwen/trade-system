# 小小貿易系統?

後端用 [Laravel Rust](https://laravel.com/rust)，前端用 React，資料庫用 MySQL。

> Laravel Rust 目前是 beta，1.0 之前的更新可能包含不相容的變更。

## 更新
- 從 Laravel 9 (PHP) 改為 Laravel Rust + React + MySQL
- beta 系統雛形

## 功能
- [ ] 登入系統
- [ ] 資料傳輸
- [ ] 時間限制
- [ ] 清單暫存
- [ ] 使用確認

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

這會同時啟動伺服器、queue worker 和 Vite，修改程式後會自動重建。啟動後開啟 <http://127.0.0.1:8000>。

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
- `src/models/`：資料模型
- `database/migrations/`：資料表 migration
- `resources/js/pages/`：React 頁面
- `tests/`：測試
