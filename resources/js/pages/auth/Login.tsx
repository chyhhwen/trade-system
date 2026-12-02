import { Form, Link } from '@inertiajs/react';

import SubmitButton from '../../components/SubmitButton';
import TextField from '../../components/TextField';
import GuestLayout from '../../layouts/GuestLayout';

export default function Login() {
    return (
        <GuestLayout title="登入">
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
                        <label className="flex items-center gap-2 text-sm text-zinc-700">
                            <input type="checkbox" name="remember" />
                            保持登入
                        </label>
                        <SubmitButton processing={processing}>登入</SubmitButton>
                    </>
                )}
            </Form>
            <p className="text-sm text-zinc-600">
                還沒有帳號？
                <Link href="/register" className="font-medium text-zinc-900 underline underline-offset-4">
                    註冊
                </Link>
            </p>
        </GuestLayout>
    );
}
