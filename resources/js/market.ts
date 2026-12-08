const taipei = new Intl.DateTimeFormat('en-US', {
    timeZone: 'Asia/Taipei',
    weekday: 'short',
    hour: 'numeric',
    minute: 'numeric',
    hourCycle: 'h23',
});

/** Whether the market may be trading, until just after the 13:30 close. Holidays aren't known here. */
export function marketMayBeOpen() {
    const now = Object.fromEntries(taipei.formatToParts(new Date()).map(({ type, value }) => [type, value]));
    const minutes = Number(now.hour) * 60 + Number(now.minute);

    return now.weekday !== 'Sat' && now.weekday !== 'Sun' && minutes >= 9 * 60 && minutes <= 13 * 60 + 31;
}
