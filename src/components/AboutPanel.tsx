import { ArrowRight, ArrowUpRight } from "lucide-react";
import { version } from "../../package.json";
import { CONVERTIBLE_TO, formatLabel, READABLE, toolFor } from "../lib/formats";
import { openUrl } from "../ipc/commands";
import Logo from "./Logo";

const LINKS = [
  { label: "Source code", detail: "github.com/TheHolyOneZ/ZConvert", href: "https://github.com/TheHolyOneZ/ZConvert" },
  { label: "Website and downloads", detail: "zsync.eu/zconvert", href: "https://zsync.eu/zconvert/" },
  { label: "More from TheHolyOneZ", detail: "zsync.eu", href: "https://zsync.eu" },
];

export default function AboutPanel() {
  return (
    <section aria-labelledby="about-title" className="min-h-0 flex-1 overflow-y-auto bg-panel">
      <div className="mx-auto max-w-[640px] px-8 py-10">
        <div className="flex items-center gap-3.5">
          <div className="grid size-12 place-items-center rounded-pop bg-raised shadow-[inset_0_0_0_1px_var(--line-2)]">
            <Logo size={26} className="text-accent" />
          </div>
          <div>
            <h1 id="about-title" className="text-xl font-[650] text-text-1">
              ZConvert
            </h1>
            <p className="text-sm text-text-2">
              Version <span className="mono num">{version}</span>, free software under the GNU GPL 3.0
            </p>
          </div>
        </div>

        <p className="mt-5 max-w-[60ch] text-sm text-text-2">
          ZConvert changes files from one format to another on this computer. Your files are not uploaded and the app
          does not connect to the internet. The links at the bottom of this page open your browser.
        </p>

        <h2 className="mt-9 text-md font-[650] text-text-1">What it converts</h2>
        <p className="mt-1 text-xs text-text-2">
          Formats with a dashed outline need LibreOffice installed. Everything else is built in.
        </p>
        <div className="mt-3 overflow-hidden rounded-pop shadow-[inset_0_0_0_1px_var(--line-2)]">
          {READABLE.map((group) => (
            <div key={group.label} className="border-b border-line-1 last:border-b-0">
              <h3 className="bg-[color-mix(in_oklab,var(--ground)_55%,transparent)] px-3.5 py-1.5 text-xs font-[550] text-text-3">
                {group.label}
              </h3>
              <ul>
                {group.formats.map((from) => (
                  <li key={from} className="flex items-center gap-2 px-3.5 py-1.5">
                    <span className="sort sort-source h-[22px] w-[74px] px-1.5 text-2xs">{formatLabel(from)}</span>
                    <ArrowRight size={12} strokeWidth={1.75} className="shrink-0 text-text-4" aria-label="to" />
                    <span className="flex flex-wrap gap-1">
                      {(CONVERTIBLE_TO[from] ?? []).map((to) => (
                        <span
                          key={to}
                          className="sort h-[22px] min-w-0 px-1.5 text-2xs"
                          data-needs={toolFor(from, to) === "libreoffice" ? "libreoffice" : undefined}
                        >
                          {formatLabel(to)}
                        </span>
                      ))}
                    </span>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </div>
        <p className="mt-3 max-w-[64ch] text-xs text-text-2">
          Spreadsheets convert their first sheet. PDF to TXT reads the text layer, so scanned pages without text come
          out empty. WebP is always saved without loss.
        </p>

        <h2 className="mt-9 text-md font-[650] text-text-1">Links</h2>
        <ul className="mt-2">
          {LINKS.map((link) => (
            <li key={link.href}>
              <button
                type="button"
                onClick={() => openUrl(link.href)}
                className="row flex w-full items-center gap-3 rounded-control px-2 py-2 text-left"
              >
                <span className="min-w-0 flex-1">
                  <span className="block text-sm font-[550] text-text-1">{link.label}</span>
                  <span className="mono block text-2xs text-text-3">{link.detail}</span>
                </span>
                <ArrowUpRight size={15} strokeWidth={1.75} className="text-text-3" aria-hidden />
              </button>
            </li>
          ))}
        </ul>

        <p className="mt-8 max-w-[64ch] text-xs text-text-3">
          Made by TheHolyOneZ with Tauri, React, the Rust image, resvg, rawler, libheif, lopdf and calamine libraries,
          Pandoc for documents and LibreOffice for PDFs.
        </p>
      </div>
    </section>
  );
}
