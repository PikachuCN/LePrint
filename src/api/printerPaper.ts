import type { PrintableArea, PrinterCapabilities, PrinterPaper } from './types';

export const supportedDpiValues = [203, 300, 600] as const;
export type SupportedDpi = (typeof supportedDpiValues)[number];

export function toSupportedDpi(value: unknown, fallback: SupportedDpi = 203): SupportedDpi {
  const dpi = Number(value);
  return supportedDpiValues.includes(dpi as SupportedDpi) ? (dpi as SupportedDpi) : fallback;
}

export function formatMm(value: number) {
  return Number.isInteger(value) ? String(value) : value.toFixed(2).replace(/\.?0+$/, '');
}

export function paperSizeKey(widthMm: number, heightMm: number) {
  return `${formatMm(widthMm)}x${formatMm(heightMm)}`;
}

export function createFallbackPaper(widthMm = 50, heightMm = 30): PrinterPaper {
  return {
    id: paperSizeKey(widthMm, heightMm),
    name: `${formatMm(widthMm)}mm x ${formatMm(heightMm)}mm`,
    widthMm,
    heightMm,
    source: 'fallback',
  };
}

export function rotatedPaperSize(
  widthMm: number,
  heightMm: number,
  rotation: unknown,
  scaleX = 1,
  scaleY = 1,
) {
  const normalizedRotation = Number(rotation);
  const swapsAxis = normalizedRotation === 90 || normalizedRotation === 270;
  const rotatedWidthMm = swapsAxis ? heightMm : widthMm;
  const rotatedHeightMm = swapsAxis ? widthMm : heightMm;
  return {
    widthMm: rotatedWidthMm * scaleX,
    heightMm: rotatedHeightMm * scaleY,
  };
}

export function buildPaperOptions(
  capabilities: PrinterCapabilities | null,
  fallback: PrinterPaper,
): PrinterPaper[] {
  return capabilities?.papers.length ? capabilities.papers : [fallback];
}

export function findPaperById(papers: PrinterPaper[], paperId: string) {
  return papers.find((paper) => paper.id === paperId);
}

export function findPaperBySize(papers: PrinterPaper[], widthMm: number, heightMm: number) {
  return papers.find(
    (paper) =>
      Math.abs(paper.widthMm - widthMm) < 0.2 &&
      Math.abs(paper.heightMm - heightMm) < 0.2,
  );
}

export function paperLabel(paper: PrinterPaper) {
  return `${paper.name}（${formatMm(paper.widthMm)} x ${formatMm(paper.heightMm)}mm）`;
}

export function printableAreaForPaper(
  capabilities: PrinterCapabilities | null,
  paper: PrinterPaper,
): PrintableArea {
  if (!capabilities) {
    return {
      leftMm: 0,
      topMm: 0,
      widthMm: paper.widthMm,
      heightMm: paper.heightMm,
    };
  }

  const area = capabilities.printableArea;
  const leftMm = clamp(area.leftMm, 0, paper.widthMm);
  const topMm = clamp(area.topMm, 0, paper.heightMm);
  return {
    leftMm,
    topMm,
    widthMm: clamp(area.widthMm, 0, paper.widthMm - leftMm),
    heightMm: clamp(area.heightMm, 0, paper.heightMm - topMm),
  };
}

function clamp(value: number, min: number, max: number) {
  return Math.min(Math.max(value, min), Math.max(min, max));
}
