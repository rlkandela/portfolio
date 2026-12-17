export const ogLocales = {
    en: 'en_US',
    es: 'es_ES',
} as const;

export type Lang = keyof typeof ogLocales;
export const defaultLang: Lang = 'en';

export const stripLang = (pathname: string): string => {
    const [, first, ...rest] = pathname.split('/');
    const isLang = Object.hasOwn(ogLocales, first) && first !== defaultLang;
    return isLang ? `/${rest.join('/')}` : pathname;
};
