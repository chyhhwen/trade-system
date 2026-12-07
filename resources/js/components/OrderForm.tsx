import { Form, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { formatPrice, formatWhole } from '../format';
import type { OrderPreview, Stock } from '../types/models';
import SubmitButton from './SubmitButton';
import TextField from './TextField';

interface Props {
    stock: Stock;
    /** The live price, or else the last close. */
    lastPrice?: string;
    cash: number;
    sellable: number;
}

export default function OrderForm({ stock, lastPrice, cash, sellable }: Props) {
    const [preview, setPreview] = useState<OrderPreview>();

    return (
        <section className="flex flex-col gap-4 rounded-lg border border-zinc-200 bg-white p-6">
            <h2 className="font-semibold">{preview ? '確認委託' : '下單'}</h2>
            {/* Hidden rather than removed, so going back keeps what was typed. */}
            <Form
                action="/order-previews"
                method="post"
                options={{ preserveScroll: true }}
                onSuccess={({ flash }) => setPreview(flash.preview)}
                hidden={preview !== undefined}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="stock_id" value={stock.id} />
                        <fieldset className="flex gap-6 text-sm">
                            <legend className="sr-only">買進或賣出</legend>
                            <label className="flex items-center gap-2">
                                <input type="radio" name="side" value="buy" defaultChecked />
                                買進
                            </label>
                            <label className="flex items-center gap-2">
                                <input type="radio" name="side" value="sell" />
                                賣出
                            </label>
                        </fieldset>
                        <TextField
                            label="限價（元）"
                            name="price"
                            inputMode="decimal"
                            autoComplete="off"
                            defaultValue={lastPrice}
                            required
                            error={errors.price}
                        />
                        <TextField
                            label="股數（1 張 = 1,000 股）"
                            name="quantity"
                            inputMode="numeric"
                            autoComplete="off"
                            defaultValue="1000"
                            required
                            error={errors.quantity}
                        />
                        <p className="text-sm text-zinc-600">
                            可用現金 {formatWhole(cash)} 元，可賣 {formatWhole(sellable)} 股
                        </p>
                        <SubmitButton processing={processing}>下一步：確認</SubmitButton>
                    </>
                )}
            </Form>
            {preview && <OrderConfirmation stock={stock} preview={preview} onEdit={() => setPreview(undefined)} />}
        </section>
    );
}

interface ConfirmationProps {
    stock: Stock;
    preview: OrderPreview;
    onEdit: () => void;
}

function OrderConfirmation({ stock, preview, onEdit }: ConfirmationProps) {
    const { live } = usePage().props;
    const { amount, fee, tax } = preview;
    const isBuy = preview.side === 'buy';

    const rows = [
        ['股票', `${stock.name} ${stock.code}`],
        ['買賣', isBuy ? '買進' : '賣出'],
        ['限價', `${formatPrice(preview.price)} 元`],
        ['股數', `${formatWhole(preview.quantity)} 股`],
        ['金額', `${formatWhole(amount)} 元`],
        ['手續費', `${formatWhole(fee)} 元`],
        ['證交稅', `${formatWhole(tax)} 元`],
        isBuy ? ['最多支付', `${formatWhole(amount + fee)} 元`] : ['最少收入', `${formatWhole(amount - fee - tax)} 元`],
        ['撮合日', preview.trade_date],
    ];

    return (
        <Form action="/orders" method="post" className="flex flex-col gap-4">
            {({ errors, processing }) => (
                <>
                    <input type="hidden" name="stock_id" value={preview.stock_id} />
                    <input type="hidden" name="side" value={preview.side} />
                    <input type="hidden" name="price" value={preview.price} />
                    <input type="hidden" name="quantity" value={preview.quantity} />
                    <dl className="grid grid-cols-[auto_1fr] gap-x-6 gap-y-2 text-sm">
                        {rows.map(([label, value]) => (
                            <div key={label} className="contents">
                                <dt className="text-zinc-600">{label}</dt>
                                <dd className="text-right tabular-nums">{value}</dd>
                            </div>
                        ))}
                    </dl>
                    <p className="text-sm text-zinc-600">
                        {live
                            ? '盤中照即時行情撮合：價格對得上就馬上成交，不然先掛著，等成交價碰到限價再成交。零股每分鐘撮合一次，要等下一次。收盤還沒成交就失效，不會留到隔天。'
                            : '收盤後用當天的開盤、最高、最低價決定有沒有成交。沒成交就失效，不會留到隔天。'}
                    </p>
                    {Object.values(errors).map((message) => (
                        <p key={message} role="alert" className="text-sm text-red-600">
                            {message}
                        </p>
                    ))}
                    <SubmitButton processing={processing}>確認下單</SubmitButton>
                    <button
                        type="button"
                        onClick={onEdit}
                        className="cursor-pointer text-sm font-medium underline underline-offset-4"
                    >
                        返回修改
                    </button>
                </>
            )}
        </Form>
    );
}
