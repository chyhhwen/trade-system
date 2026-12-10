use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions;
use crate::actions::quotes::Quote;
use crate::actions::us_prices;
use crate::http::handlers::MarketQuery;
use crate::models::{Charges, Market, Order, OrderPolicy, OrderStatus, Side, Stock, User};

#[laravel::input(fills = Order)]
#[validate(authenticated)]
#[derive(Clone, Serialize)]
pub struct NewOrder {
    #[validate(required, exists(Stock::id))]
    stock_id: i64,
    #[validate(required.message("請選擇買進或賣出。"), invalid = "請選擇買進或賣出。")]
    side: Side,
    #[validate(
        required.message("請輸入價格。"),
        min_value(0.01).message("價格要大於 0。"),
        max_value(999_999.99).message("價格太高了。"),
        decimal(0, 2).message("價格最多兩位小數。"),
        invalid = "價格要是數字。",
    )]
    price: Decimal,
    #[validate(
        required.message("請輸入股數。"),
        min_value(1).message("最少 1 股。"),
        max_value(499_000).message("一筆最多 499,000 股。"),
        invalid = "股數要是整數。",
    )]
    quantity: i64,
}

impl NewOrder {
    pub async fn stock(&self) -> laravel::Result<Stock> {
        Stock::find_or_fail(self.stock_id).await
    }

    /// Checks the order for `stock` against its exchange's rules and what the user has, and returns its charges at the
    /// limit price.
    pub async fn check(&self, user: &User, stock: &Stock) -> laravel::Result<Charges> {
        if stock.market == Market::Us && !us_prices::enabled() {
            invalid!(quantity => "美股交易沒有開啟。");
        }

        let tick = stock.tick(&self.price);

        if !(&self.price / &tick).is_integer() {
            invalid!(price => format!("這個價位的價格要是 {tick} 元的倍數。"));
        }

        if stock.market == Market::Tw && self.quantity > 1_000 && self.quantity % 1_000 != 0 {
            invalid!(quantity => "超過 1,000 股時要是 1,000 的倍數，零股請另外下單。");
        }

        let charges = stock.charges(self.side, &self.price, self.quantity);
        let cost = charges.cost();

        match self.side {
            Side::Buy if cost > user.cash_for(stock.market) => match stock.market {
                Market::Tw => invalid!(quantity => format!("現金不足，含手續費需要 {cost} 元。")),
                Market::Us => invalid!(quantity => format!("現金不足，需要 {}.{:02} 美元。", cost / 100, cost % 100)),
            },
            Side::Sell if self.quantity > user.sellable(stock).await? => {
                invalid!(quantity => "可以賣的股數不足。")
            }
            _ => Ok(charges),
        }
    }
}

pub async fn index(user: Authenticated<User>, Query(query): Query<MarketQuery>) -> laravel::Result<Page> {
    let market = query.market();

    if market == Market::Tw {
        actions::orders::follow(&user).await?;
    }

    let orders = user
        .orders()
        .has_where(Order::stock, Stock::market.eq(market))
        .with(Order::stock)
        .order_by(Order::id.desc())
        .paginate(50)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "orders/Index",
        props! { market, orders, tradeDate => Order::next_trade_date(market)? },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewOrder>) -> laravel::Result<Redirect> {
    let stock = form.stock().await?;
    let quote = live_quote(&form, &stock).await?;

    let order = db::transaction(async |_| {
        let mut user = User::lock(user.id).await?;
        let charges = form.check(&user, &stock).await?;

        let reserved = match form.side {
            Side::Buy => charges.cost(),
            Side::Sell => 0,
        };

        user.add_cash(stock.market, -reserved).await?;

        let order = create!(Order {
            user: &user,
            reserved,
            trade_date: Order::next_trade_date(stock.market)?,
            ..form.clone()
        })
        .await?;

        let trade = quote
            .as_ref()
            .and_then(|quote| Some((order.fill_price_now(quote)?, quote.date)));

        match trade {
            Some((price, date)) => actions::orders::fill(user, order, price, date).await,
            None => Ok(order),
        }
    })
    .await?;

    let toast = match &order.filled_price {
        Some(price) => format!("已成交，成交價 {} 元。", price.with_scale(2)),
        None if stock.market == Market::Us => format!("委託已送出，美東時間 {} 開盤後生效。", order.trade_date),
        None if actions::quotes::enabled() && order.session_has_opened(Market::Tw)? => {
            "委託已送出，價格到了就會成交。".to_owned()
        }
        None => format!("委託已送出，{} 開盤後生效。", order.trade_date),
    };

    inertia::flash("toast", toast)?;

    Ok(redirect!(index))
}

/// The quote a new order for a Taiwanese stock meets at once while board lots match as they come. Without one, the
/// order waits for the trades after it, as odd lots always do: their market matches once a minute.
async fn live_quote(form: &NewOrder, stock: &Stock) -> laravel::Result<Option<Quote>> {
    if stock.market != Market::Tw
        || !actions::quotes::enabled()
        || form.quantity < 1_000
        || !Order::market_is_matching()?
    {
        return Ok(None);
    }

    let today = Market::Tw.today()?;

    match actions::quotes::quote(&stock.code, false).await {
        Ok(quote) if quote.date == today && !quote.is_close => Ok(Some(quote)),
        Ok(_) => Ok(None),
        Err(error) => {
            tracing::warn!(%error, code = stock.code, "The live quote couldn't be fetched");
            Ok(None)
        }
    }
}

pub async fn destroy(user: Authenticated<User>, order: Order) -> laravel::Result<Redirect> {
    user.authorize(OrderPolicy::delete, &order).await?;

    let toast = if !actions::orders::follow_one(&order).await? {
        "現在查不到即時行情，不知道這筆委託成交了沒有，請稍後再取消。"
    } else if actions::orders::cancel(&order).await? {
        "委託已取消。"
    } else if Order::find_or_fail(order.id).await?.status == OrderStatus::Filled {
        "這筆委託已經成交了。"
    } else {
        "這筆委託已經不能取消了。"
    };

    inertia::flash("toast", toast)?;

    Ok(Redirect::back())
}
