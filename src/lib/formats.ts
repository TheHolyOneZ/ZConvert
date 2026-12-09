import type { Format, FormatCategory, SidecarStatus } from "../types/conversion";

export interface FormatInfo {
  id: Format;
  label: string;
  ext: string;
  category: FormatCategory;
}

export const ALL_FORMATS: FormatInfo[] = [
  { id: "jpeg", label: "JPEG", ext: "jpg", category: "image" },
  { id: "png", label: "PNG", ext: "png", category: "image" },
  { id: "web_p", label: "WebP", ext: "webp", category: "image" },
  { id: "avif", label: "AVIF", ext: "avif", category: "image" },
  { id: "heic", label: "HEIC", ext: "heic", category: "image" },
  { id: "tiff", label: "TIFF", ext: "tiff", category: "image" },
  { id: "bmp", label: "BMP", ext: "bmp", category: "image" },
  { id: "svg", label: "SVG", ext: "svg", category: "image" },
  { id: "raw", label: "RAW", ext: "raw", category: "image" },
  { id: "pdf", label: "PDF", ext: "pdf", category: "document" },
  { id: "docx", label: "DOCX", ext: "docx", category: "document" },
  { id: "doc", label: "DOC", ext: "doc", category: "document" },
  { id: "odt", label: "ODT", ext: "odt", category: "document" },
  { id: "markdown", label: "Markdown", ext: "md", category: "document" },
  { id: "html", label: "HTML", ext: "html", category: "document" },
  { id: "txt", label: "TXT", ext: "txt", category: "document" },
  { id: "epub", label: "EPUB", ext: "epub", category: "document" },
  { id: "pptx", label: "PPTX", ext: "pptx", category: "document" },
  { id: "ppt", label: "PPT", ext: "ppt", category: "document" },
  { id: "xlsx", label: "XLSX", ext: "xlsx", category: "data" },
  { id: "xls", label: "XLS", ext: "xls", category: "data" },
  { id: "csv", label: "CSV", ext: "csv", category: "data" },
  { id: "json", label: "JSON", ext: "json", category: "data" },
];

export const FORMAT_MAP = new Map<Format, FormatInfo>(ALL_FORMATS.map((f) => [f.id, f]));

export function getFormatInfo(fmt: Format): FormatInfo | undefined {
  return FORMAT_MAP.get(fmt);
}

export function formatLabel(fmt: Format | null | undefined): string {
  if (!fmt) return "Unknown";
  return FORMAT_MAP.get(fmt)?.label ?? fmt.toUpperCase();
}

export function formatFileSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 ** 2) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 ** 3) return `${(bytes / 1024 ** 2).toFixed(1)} MB`;
  return `${(bytes / 1024 ** 3).toFixed(2)} GB`;
}

export const CONVERTIBLE_TO: Partial<Record<Format, Format[]>> = {
  jpeg: ["png", "web_p", "avif", "tiff", "bmp"],
  png: ["jpeg", "web_p", "avif", "tiff", "bmp"],
  web_p: ["jpeg", "png", "avif", "tiff", "bmp"],
  tiff: ["jpeg", "png", "web_p", "avif", "bmp"],
  bmp: ["jpeg", "png", "web_p", "avif", "tiff"],
  avif: ["jpeg", "png", "web_p", "tiff", "bmp"],
  heic: ["jpeg", "png", "web_p", "avif", "tiff", "bmp"],
  svg: ["png", "jpeg", "web_p"],
  raw: ["jpeg", "png", "tiff"],
  markdown: ["html", "pdf", "docx", "odt", "txt"],
  html: ["pdf", "markdown", "docx", "odt", "txt"],
  txt: ["pdf", "html", "docx", "odt"],
  docx: ["pdf", "odt", "html", "markdown", "txt"],
  doc: ["pdf", "docx", "odt"],
  odt: ["pdf", "docx", "html", "markdown", "txt"],
  epub: ["html", "docx", "markdown", "txt"],
  pdf: ["txt"],
  pptx: ["pdf"],
  ppt: ["pdf", "pptx"],
  xlsx: ["csv", "json", "pdf"],
  xls: ["csv", "json", "xlsx", "pdf"],
  csv: ["json"],
  json: ["csv"],
};

export const PANDOC_ROUTES: Partial<Record<Format, Format[]>> = {
  markdown: ["docx", "odt"],
  html: ["markdown", "docx", "odt", "txt"],
  docx: ["odt", "html", "markdown", "txt"],
  odt: ["docx", "html", "markdown", "txt"],
  epub: ["html", "docx", "markdown", "txt"],
};

export const LIBREOFFICE_ROUTES: Partial<Record<Format, Format[]>> = {
  markdown: ["pdf"],
  html: ["pdf"],
  txt: ["pdf", "docx", "odt"],
  docx: ["pdf"],
  doc: ["pdf", "docx", "odt"],
  odt: ["pdf"],
  pptx: ["pdf"],
  ppt: ["pdf", "pptx"],
  xlsx: ["pdf"],
  xls: ["xlsx", "pdf"],
};

export type Tool = "pandoc" | "libreoffice";

export function toolFor(from: Format, to: Format): Tool | null {
  if (LIBREOFFICE_ROUTES[from]?.includes(to)) return "libreoffice";
  if (PANDOC_ROUTES[from]?.includes(to)) return "pandoc";
  return null;
}

export const TOOL_NAME: Record<Tool, string> = { pandoc: "Pandoc", libreoffice: "LibreOffice" };

export function toolReady(tool: Tool, status: SidecarStatus | null): boolean {
  if (!status) return true;
  return tool === "pandoc" ? status.pandoc : status.soffice;
}

export function canDecode(from: Format, status: SidecarStatus | null): boolean {
  if (!status) return true;
  if (from === "heic") return status.heic;
  if (from === "avif") return status.avif;
  return true;
}

export function targetsFor(from: Format | null): Format[] {
  return from ? CONVERTIBLE_TO[from] ?? [] : [];
}

export const READABLE: { label: string; formats: Format[] }[] = [
  { label: "Images", formats: ["jpeg", "png", "web_p", "heic", "avif", "tiff", "bmp", "svg", "raw"] },
  { label: "Documents", formats: ["docx", "doc", "odt", "pdf", "markdown", "html", "txt", "epub", "pptx", "ppt"] },
  { label: "Data", formats: ["xlsx", "xls", "csv", "json"] },
];
