import { ChevronDown, ChevronUp } from "lucide-react";
import { useEffect, useRef, useState, type FocusEvent, type MouseEvent } from "react";
import type { Messages } from "./i18n";
import { clickedLink, safeHtml } from "./safeHtml";

/** Altura do README recolhido. A mesma do CSS. */
const COLLAPSED = 420;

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

  useEffect(() => box.current!.replaceChildren(safeHtml(html, fullName)), [html, fullName]);

  function click(event: MouseEvent) {
    const href = clickedLink(event);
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
