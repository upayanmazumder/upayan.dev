import { Montserrat, Montserrat_Alternates, Red_Hat_Display, Red_Hat_Mono } from 'next/font/google';

/** Hero name and footer wordmark only. */
export const montserratAlternates = Montserrat_Alternates({
  subsets: ['latin'],
  weight: ['600', '700'],
  variable: '--font-montserrat-alternates',
  display: 'swap',
});

export const montserrat = Montserrat({
  subsets: ['latin'],
  variable: '--font-montserrat',
  display: 'swap',
});

export const redHatDisplay = Red_Hat_Display({
  subsets: ['latin'],
  variable: '--font-red-hat-display',
  display: 'swap',
});

export const redHatMono = Red_Hat_Mono({
  subsets: ['latin'],
  variable: '--font-red-hat-mono',
  display: 'swap',
});

export const fontVariables = [
  montserratAlternates.variable,
  montserrat.variable,
  redHatDisplay.variable,
  redHatMono.variable,
].join(' ');
