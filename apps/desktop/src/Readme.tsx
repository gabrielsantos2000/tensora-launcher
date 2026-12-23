import DOMPurify from "dompurify";
import { ChevronDown, ChevronUp } from "lucide-react";
import { useEffect, useRef, useState, type FocusEvent, type MouseEvent } from "react";
import type { Messages } from "./i18n";

/** Altura do README recolhido. A mesma do CSS. */
const COLLAPSED = 420;

/** O README é conteúdo de terceiros: sanitizamos e nenhum link navega dentro do app. */
export default function Readme({ html, fullName, t, onLink }: { html: string; fullName: string; t: Messages; onLink: (url: string) => void }) {
  const box = useRef<HTMLDivElement>(null);
  const section = useRef<HTMLElement>(null);
  const [open, setOpen] = useState(false);
  const [long, setLong] = useState(false);

  // As imagens chegam depois e mudam a altura.
  useEffect(() => {
    const watcher = new ResizeObserver(() => setLong(box.current!.scrollHeight > COLLAPSED + 80));
    watcher.observe(box.current!);
    return () => watcher.disconnect();
  }, []);

  useEffect(() => {
    const content = DOMPurify.sanitize(html, {
      RETURN_DOM_FRAGMENT: true,
      USE_PROFILES: { html: true },
      FORBID_TAGS: ["style", "form", "input", "button", "textarea", "select", "source", "video", "audio"],
      FORBID_ATTR: ["style", "class", "srcset"],
    });
    if (!content) return;
    for (const img of content.querySelectorAll("img")) {
      const src = resolve(img.getAttribute("src"), `https://github.com/${fullName}/raw/HEAD/`);
      if (src) img.src = src;
      img.loading = "lazy";
    }
    for (const link of content.querySelectorAll("a")) {
      const href = link.getAttribute("href");
      if (href?.startsWith("#")) continue;
      const url = resolve(href, `https://github.com/${fullName}/blob/HEAD/`);
      if (url) {
        link.href = url;
        link.title = url;
      } else link.removeAttribute("href");
    }
    box.current!.replaceChildren(content);
  }, [html, fullName]);

  function click(event: MouseEvent) {
    const link = (event.target as Element).closest("a");
    if (!link) return;
    event.preventDefault();
    const href = link.getAttribute("href");
    if (!href) return;
    if (href.startsWith("#")) {
      const id = `user-content-${decodeURIComponent(href.slice(1))}`;
      setOpen(true);
      requestAnimationFrame(() => box.current?.querySelector(`[id="${CSS.escape(id)}"]`)?.scrollIntoView());
    } else if (event.button === 0) onLink(href);
  }

  /** Quem navega pelo teclado não pode cair em um link escondido. */
  function focus(event: FocusEvent) {
    const top = box.current!.getBoundingClientRect().top;
    if (event.target.getBoundingClientRect().bottom - top > COLLAPSED) setOpen(true);
  }

  function toggle() {
    if (open) section.current?.scrollIntoView({ block: "start" });
    setOpen(!open);
  }

  return (
    <section ref={section} className="card readme-card">
      <h2>README</h2>
      <div className={long && !open ? "clip" : undefined} onFocus={focus}>
        <div ref={box} className="readme" onClick={click} onAuxClick={click} />
      </div>
      {long && (
        <button type="button" className="more" aria-expanded={open} onClick={toggle}>
          {open ? <><ChevronUp aria-hidden /> {t.showLess}</> : <><ChevronDown aria-hidden /> {t.showMore}</>}
        </button>
      )}
    </section>
  );
}

function resolve(value: string | null, base: string): string | null {
  if (!value) return null;
  try {
    const url = new URL(value, base);
    return url.protocol === "https:" || url.protocol === "http:" ? url.href : null;
  } catch {
    return null;
  }
}
