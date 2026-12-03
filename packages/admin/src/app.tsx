import './css/app.css';
import { createInertiaApp } from '@inertiajs/react';
import type { ComponentType } from 'react';
import AdminLayout from './layouts/AdminLayout';

const pages = import.meta.glob<{ default: ComponentType }>('./pages/**/*.tsx', { eager: true });

void createInertiaApp({
    resolve: (name) => {
        const page = pages[`./pages/${name}.tsx`];
        if (!page) {
            throw new Error(`Laraload has no page named "${name}".`);
        }
        return page.default;
    },
    layout: () => AdminLayout,
    title: (title) => (title ? `${title} · Laraload` : 'Laraload'),
    progress: { color: '#4f46e5' },
});
