import { Head } from '@inertiajs/react';

interface ErrorProps {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: ErrorProps) {
    return (
        <>
            <Head title={String(error.status)} />
            <h1 className="text-2xl font-semibold tracking-tight">{error.status}</h1>
            <p className="mt-2 text-zinc-500">{error.message}</p>
        </>
    );
}
