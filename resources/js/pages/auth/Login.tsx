import { Form, Link } from '@inertiajs/react';

import SubmitButton from '../../components/SubmitButton';
import TextField from '../../components/TextField';
import GuestLayout from '../../layouts/GuestLayout';

export default function Login() {
    return (
        <GuestLayout title="登入" subtitle="繼續你的模擬交易。">
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label="電子郵件"
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            error={errors.email}
                        />
                        <TextField
                            label="密碼"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <label className="flex cursor-pointer items-center gap-2.5 py-1 text-[0.9375rem]">
                            <input type="checkbox" name="remember" className="size-4 accent-accent-fill" />
                            保持登入
                        </label>
                        <SubmitButton processing={processing}>登入</SubmitButton>
                    </>
                )}
            </Form>
            <p className="text-center text-[0.9375rem] text-secondary">
                還沒有帳號？
                <Link href="/register" className="font-medium text-accent underline-offset-4 hover:underline">
                    註冊
                </Link>
            </p>
        </GuestLayout>
    );
}
