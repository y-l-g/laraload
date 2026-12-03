import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

// The bundle is embedded in the laraload crate and served at /vendor/laraload/, so it keeps fixed
// file names: the crate's root view links app.js and app.css, and the URLs carry a content hash.
export default defineConfig({
    base: '/vendor/laraload/',
    publicDir: false,
    plugins: [react(), tailwindcss()],
    build: {
        outDir: '../../crates/laraload/dist',
        emptyOutDir: true,
        cssCodeSplit: false,
        rolldownOptions: {
            input: 'src/app.tsx',
            output: {
                entryFileNames: 'app.js',
                assetFileNames: 'app[extname]',
                codeSplitting: false,
            },
        },
    },
});
