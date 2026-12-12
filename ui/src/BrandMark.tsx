// The product's mark, the shield (#563): assets/brand/shield.svg drawn
// inline, so it stays sharp at every size and follows no file request. Its
// clip and gradients take ids of their own for each copy (`useId`), as two
// copies on one page would otherwise share the first one's. The drawing is
// the brand's, in its own fixed colours, not steps of DATUM's accent: the
// owner chose them (BRAND.md beside the SVGs); whether DATUM's product mark
// rule asks otherwise of a static mark is lasrod/datum-ui#150.
// BrandMark.test.tsx holds it to the SVG, so a change there fails here.
//
// Named "Assurance Forge" where it stands alone as an image; beside the
// product's name in text it is decoration, hidden from assistive technology
// (DATUM's product mark rule, component-contract.md).

import { useId } from 'react';

/** The shield's outline, in the mark's 100 by 100 units. */
const SHIELD = 'M50 3Q71 13.2 92 18.5C92 56 82 80 50 98.7C18 80 8 56 8 18.5Q29 13.2 50 3Z';

interface BrandMarkProps {
  /** Its accessible name, where nothing beside it names the product; without one it is hidden. */
  label?: string;
  className?: string;
}

export function BrandMark({ label, className }: BrandMarkProps) {
  // React's ids hold characters that are awkward in `url(#…)`: letters, digits and hyphens are kept.
  const id = `af-mark${useId().replace(/[^A-Za-z0-9-]/g, '')}`;
  const named = label !== undefined && label !== '';
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 100 100"
      className={className}
      data-testid="brand-mark"
      focusable="false"
      {...(named ? { role: 'img', 'aria-label': label } : { 'aria-hidden': true })}
    >
      <defs>
        <clipPath id={`${id}-shield`}>
          <path d={SHIELD} />
        </clipPath>
        <linearGradient id={`${id}-left`} x1="0" y1="0" x2="0.35" y2="1">
          <stop offset="0" stopColor="#1E3DA6" />
          <stop offset="1" stopColor="#2A62D6" />
        </linearGradient>
        <linearGradient id={`${id}-right`} x1="0" y1="1" x2="1" y2="0">
          <stop offset="0" stopColor="#2F86F2" />
          <stop offset="1" stopColor="#66CCFF" />
        </linearGradient>
        <linearGradient id={`${id}-band`} x1="0" y1="1" x2="1" y2="0">
          <stop offset="0" stopColor="#1C3C9E" />
          <stop offset="1" stopColor="#2D67DE" />
        </linearGradient>
      </defs>
      <g clipPath={`url(#${id}-shield)`}>
        <rect width="50" height="100" fill={`url(#${id}-left)`} />
        <path d="M50 57 0 87V100H50Z" fill="#2E6FE3" opacity=".5" />
        <rect x="50" width="50" height="100" fill={`url(#${id}-right)`} />
        <path d="M100 32 30 100H100Z" fill={`url(#${id}-band)`} />
      </g>
    </svg>
  );
}
