import { describe, expect, it } from "vitest";
import {
  ALL_FORMATS,
  CONVERTIBLE_TO,
  LIBREOFFICE_ROUTES,
  PANDOC_ROUTES,
  READABLE,
  canDecode,
  formatFileSize,
  formatLabel,
  getFormatInfo,
  targetsFor,
  toolFor,
  toolReady,
} from "../lib/formats";
import type { Format, SidecarStatus } from "../types/conversion";

const none: SidecarStatus = { pandoc: false, soffice: false, heic: false, avif: false, pandocPath: null, sofficePath: null };

describe("format catalogue", () => {
  it("has a label for every format the backend can detect", () => {
    const ids: Format[] = ["jpeg", "png", "web_p", "heic", "avif", "tiff", "bmp", "svg", "raw", "pdf", "docx", "doc", "xlsx", "xls", "pptx", "ppt", "odt", "markdown", "epub", "html", "txt", "csv", "json"];
    for (const id of ids) expect(getFormatInfo(id), id).toBeDefined();
    expect(new Set(ALL_FORMATS.map((f) => f.id)).size).toBe(ALL_FORMATS.length);
  });

  it("falls back to Unknown for files it can't read", () => {
    expect(formatLabel(null)).toBe("Unknown");
    expect(formatLabel("web_p")).toBe("WebP");
  });

  it("formats sizes", () => {
    expect(formatFileSize(512)).toBe("512 B");
    expect(formatFileSize(1536)).toBe("1.5 KB");
    expect(formatFileSize(1024 ** 2 * 3)).toBe("3.0 MB");
    expect(formatFileSize(1024 ** 3 * 2)).toBe("2.00 GB");
  });
});

describe("conversion table", () => {
  it("never offers a format as a target of itself", () => {
    for (const [from, targets] of Object.entries(CONVERTIBLE_TO)) {
      expect(targets, from).not.toContain(from);
    }
  });

  it("lists every readable format as a source with at least one target", () => {
    for (const group of READABLE) {
      for (const from of group.formats) expect(targetsFor(from).length, from).toBeGreaterThan(0);
    }
  });

  it("only marks routes the table offers", () => {
    for (const table of [PANDOC_ROUTES, LIBREOFFICE_ROUTES]) {
      for (const [from, targets] of Object.entries(table)) {
        for (const to of targets ?? []) expect(CONVERTIBLE_TO[from as Format], `${from} to ${to}`).toContain(to);
      }
    }
  });

  it("never sends PDF through pandoc, and makes every PDF with LibreOffice", () => {
    expect(PANDOC_ROUTES.pdf).toBeUndefined();
    for (const [from, targets] of Object.entries(CONVERTIBLE_TO)) {
      if (targets?.includes("pdf")) expect(toolFor(from as Format, "pdf"), from).toBe("libreoffice");
    }
    expect(CONVERTIBLE_TO.pdf).toEqual(["txt"]);
    expect(toolFor("pdf", "txt")).toBeNull();
  });

  it("does not need any tool for images, data or Markdown to HTML", () => {
    expect(toolFor("jpeg", "png")).toBeNull();
    expect(toolFor("csv", "json")).toBeNull();
    expect(toolFor("markdown", "html")).toBeNull();
    expect(toolFor("docx", "html")).toBe("pandoc");
  });

  it("knows which tools and decoders are ready", () => {
    expect(toolReady("libreoffice", null)).toBe(true);
    expect(toolReady("libreoffice", none)).toBe(false);
    expect(toolReady("pandoc", { ...none, pandoc: true })).toBe(true);
    expect(canDecode("heic", none)).toBe(false);
    expect(canDecode("avif", { ...none, avif: true })).toBe(true);
    expect(canDecode("jpeg", none)).toBe(true);
  });
});
