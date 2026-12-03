import { Head } from '@inertiajs/react';

export default function Dashboard() {
    return (
        <>
            <Head title="Dashboard" />
            <h1 className="text-2xl font-semibold tracking-tight">Dashboard</h1>
            <p className="mt-2 text-zinc-500">
                Define a collection in Rust and register it with <code>Laraload::collection</code> to see it here.
            </p>
        </>
    );
}
