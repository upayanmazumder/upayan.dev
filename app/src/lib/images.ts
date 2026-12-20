import { IMAGE_WIDTHS } from './image-widths.mjs';

const QUALITY = 75;

/** Images go through Vercel Image Optimization in production builds; dev and tests use the file as is. */
const OPTIMIZE = import.meta.env.PROD && import.meta.env.PUBLIC_IMAGE_OPTIMIZATION !== 'off';

/** Smallest configured width that covers `width`, so the endpoint never rejects it. */
function fitWidth(width: number): number {
  return IMAGE_WIDTHS.find(size => size >= width) ?? IMAGE_WIDTHS.at(-1)!;
}

/**
 * URL of a `public/` image resized to `width`. Pass paths already URI-encoded (`encodeURI`), the same
 * contract next/image had, so names with spaces or `&` stay valid.
 */
export function imageUrl(src: string, width: number): string {
  if (!OPTIMIZE || src.endsWith('.svg')) return src;
  return `/_vercel/image?url=${encodeURIComponent(src)}&w=${fitWidth(width)}&q=${QUALITY}`;
}

/** `src` and a 1x/2x `srcset` for an image shown at a fixed CSS width. */
export function fixedImage(src: string, width: number): { src: string; srcSet?: string } {
  if (!OPTIMIZE || src.endsWith('.svg')) return { src };
  return {
    src: imageUrl(src, width * 2),
    srcSet: `${imageUrl(src, width)} 1x, ${imageUrl(src, width * 2)} 2x`,
  };
}

/** `src` and a width-descriptor `srcset` for an image whose CSS width depends on `sizes`. */
export function responsiveImage(src: string, maxWidth: number): { src: string; srcSet?: string } {
  if (!OPTIMIZE || src.endsWith('.svg')) return { src };
  const widths = IMAGE_WIDTHS.filter(width => width >= 256 && width <= fitWidth(maxWidth));
  return {
    src: imageUrl(src, maxWidth),
    srcSet: widths.map(width => `${imageUrl(src, width)} ${width}w`).join(', '),
  };
}
