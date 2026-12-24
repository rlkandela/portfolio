import { defineConfig } from 'astro/config';

import tailwindcss from '@tailwindcss/vite';

import { ogLocales, defaultLang } from './src/i18n';

// https://astro.build/config
export default defineConfig({
    site: 'https://rlkandela.com',
    trailingSlash: 'always',
    i18n: {
        locales: Object.keys(ogLocales),
        defaultLocale: defaultLang,
    },
    vite: {
        plugins: [tailwindcss()],
    },
});
