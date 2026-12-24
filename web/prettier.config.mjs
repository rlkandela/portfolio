/** @type {import('prettier').Config} */
export default {
    singleQuote: true,
    tabWidth: 4,
    useTabs: false,

    plugins: ['prettier-plugin-astro'],

    overrides: [
        {
            files: ['*.astro'],
            options: {
                tabWidth: 2,
            },
        },
    ],
};
