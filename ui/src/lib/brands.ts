import {
  siBrave,
  siDuckduckgo,
  siEcosia,
  siGithub,
  siGoogle,
  siGooglechrome,
  siRust,
  siSvelte,
  type SimpleIcon
} from 'simple-icons';

export interface BrandIconData {
  title: string;
  path: string;
  hex: string;
}

const BRAND_MAP: Record<string, SimpleIcon> = {
  duckduckgo: siDuckduckgo,
  brave: siBrave,
  ecosia: siEcosia,
  google: siGoogle,
  rust: siRust,
  chromium: siGooglechrome,
  svelte: siSvelte,
  github: siGithub
};

export function getBrandIcon(id: string): BrandIconData | null {
  const icon = BRAND_MAP[id];
  if (!icon) return null;
  return {
    title: icon.title,
    path: icon.path,
    hex: `#${icon.hex}`
  };
}
