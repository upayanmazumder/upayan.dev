'use client';

import { Copy } from 'lucide-react';

import { buttonVariants } from '@/components/ui/button';
import { profile } from '@/data/profile';
import { useCopyEmail } from '@/hooks/use-copy-email';

export function CopyEmailButton() {
  const copy = useCopyEmail();
  return (
    <button
      type="button"
      onClick={() => void copy()}
      aria-label={`Copy email ${profile.email}`}
      className={buttonVariants({ variant: 'outline', size: 'lg' })}
    >
      <Copy aria-hidden />
      <span className="font-mono">{profile.email}</span>
    </button>
  );
}
