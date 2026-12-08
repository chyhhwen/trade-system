import { Form, Link } from '@inertiajs/react';

import SubmitButton from '../../components/SubmitButton';
import TextField from '../../components/TextField';
import GuestLayout from '../../layouts/GuestLayout';

export default function Register() {
    return (
        <GuestLayout title="註冊" subtitle="新帳號會拿到 1,000,000 元虛擬現金。">
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <TextField label="姓名" name="name" autoComplete="name" required error={errors.name} />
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
                            autoComplete="new-password"
                            required
                            error={errors.password}
                        />
                        <TextField
                            label="再次輸入密碼"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                        />
                        <SubmitButton processing={processing}>註冊</SubmitButton>
                    </>
                )}
            </Form>
            <p className="text-center text-[0.9375rem] text-secondary">
                已經有帳號了？
                <Link href="/login" className="font-medium text-accent underline-offset-4 hover:underline">
                    登入
                </Link>
            </p>
        </GuestLayout>
    );
}
