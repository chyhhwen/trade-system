import { Link, usePage } from '@inertiajs/react';

import OrderTable from '../../components/OrderTable';
import Pagination from '../../components/Pagination';
import AppLayout from '../../layouts/AppLayout';
import type { Order, Paginated } from '../../types/models';
import { buttonClass } from '../../ui';

interface Props {
    orders: Paginated<Order>;
    tradeDate: string;
}

export default function Index({ orders, tradeDate }: Props) {
    const { live } = usePage().props;

    return (
        <AppLayout
            title="委託"
            subtitle={
                live
                    ? '下午 1 點半收盤前的委託算當天，盤中照即時行情撮合；之後的算下一個交易日。還沒成交的委託，撮合日收盤前都能取消。'
                    : '早上 9 點開盤前的委託算當天，之後的算下一個交易日。開盤後就不能取消。'
            }
        >
            {orders.data.length === 0 ? (
                <div className="card flex flex-col items-start gap-4 p-6">
                    <p className="text-[0.9375rem] text-secondary">還沒有委託。到股票頁選一檔，下第一張委託。</p>
                    <Link href="/stocks" className={buttonClass({ size: 'sm' })}>
                        去看股票
                    </Link>
                </div>
            ) : (
                <OrderTable orders={orders.data} tradeDate={tradeDate} />
            )}
            <Pagination page={orders} />
        </AppLayout>
    );
}
