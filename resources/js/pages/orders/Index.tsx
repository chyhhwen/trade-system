import OrderTable from '../../components/OrderTable';
import Pagination from '../../components/Pagination';
import AppLayout from '../../layouts/AppLayout';
import type { Order, Paginated } from '../../types/models';

interface Props {
    orders: Paginated<Order>;
    tradeDate: string;
}

export default function Index({ orders, tradeDate }: Props) {
    return (
        <AppLayout title="委託">
            <p className="text-sm text-zinc-600">
                早上 9 點開盤前的委託算當天，之後的算下一個交易日。開盤後就不能取消。
            </p>
            {orders.data.length === 0 ? (
                <p className="text-sm text-zinc-600">還沒有委託，到「股票」頁選一檔下單。</p>
            ) : (
                <OrderTable orders={orders.data} tradeDate={tradeDate} />
            )}
            <Pagination page={orders} />
        </AppLayout>
    );
}
