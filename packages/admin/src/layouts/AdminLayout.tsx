import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import type { SharedProps } from '../types';

export default function AdminLayout({ children }: { children: ReactNode }) {
    const { laraload } = usePage<SharedProps>().props;

    return (
        <div className="flex min-h-screen bg-zinc-50 text-zinc-900 dark:bg-zinc-950 dark:text-zinc-100">
            <aside className="hidden w-60 shrink-0 border-r border-zinc-200 px-4 py-6 md:block dark:border-zinc-800">
                <div className="text-lg font-semibold tracking-tight">Laraload</div>
                <nav className="mt-8 text-sm text-zinc-500">No collections yet.</nav>
            </aside>
            <main className="flex-1 px-6 py-8 md:px-10">{children}</main>
            <footer className="fixed right-4 bottom-3 text-xs text-zinc-400">v{laraload.version}</footer>
        </div>
    );
}
