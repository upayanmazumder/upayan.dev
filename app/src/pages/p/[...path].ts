import type { APIRoute } from 'astro';

// Project pages of the previous site lived under /p/*; every one now points at the project list.
export const prerender = false;

export const GET: APIRoute = () =>
  new Response(null, { status: 308, headers: { Location: '/#projects' } });
