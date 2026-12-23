import { afterEach, describe, expect, it, vi } from 'vitest';

async function load(prod: boolean) {
  vi.resetModules();
  vi.stubEnv('PROD', prod);
  return import('../images');
}

describe('images', () => {
  afterEach(() => vi.unstubAllEnvs());

  it('serves files from public/ unchanged outside production builds', async () => {
    const { fixedImage, imageUrl } = await load(false);
    expect(imageUrl('/upayan.webp', 576)).toBe('/upayan.webp');
    expect(fixedImage('/upayan.webp', 576)).toEqual({ src: '/upayan.webp' });
  });

  it('resizes through Vercel Image Optimization at configured widths in production', async () => {
    const { fixedImage, imageUrl, responsiveImage } = await load(true);
    expect(imageUrl('/upayan.webp', 576)).toBe('/_vercel/image?url=%2Fupayan.webp&w=640&q=75');
    expect(fixedImage('/upayan.webp', 576)).toEqual({
      src: '/_vercel/image?url=%2Fupayan.webp&w=1200&q=75',
      srcSet:
        '/_vercel/image?url=%2Fupayan.webp&w=640&q=75 1x, /_vercel/image?url=%2Fupayan.webp&w=1200&q=75 2x',
    });
    const cert = responsiveImage(encodeURI('/certificates/A B/x & y.avif'), 1200);
    expect(cert.src).toBe(
      '/_vercel/image?url=%2Fcertificates%2FA%2520B%2Fx%2520%26%2520y.avif&w=1200&q=75'
    );
    expect(cert.srcSet?.split(', ').map(entry => entry.split(' ')[1])).toEqual([
      '256w',
      '384w',
      '640w',
      '750w',
      '828w',
      '1080w',
      '1200w',
    ]);
  });

  it('leaves SVG files alone', async () => {
    const { imageUrl } = await load(true);
    expect(imageUrl('/blobs.svg', 640)).toBe('/blobs.svg');
  });
});
