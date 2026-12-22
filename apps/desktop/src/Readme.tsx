import DOMPurify from "dompurify";
import { useEffect, useRef, type MouseEvent } from "react";

/** O README é conteúdo de terceiros: sanitizamos e nenhum link navega dentro do app. */
export default function Readme({ html, fullName, onLink }: { html: string; fullName: string; onLink: (url: string) => void }) {
  const box = useRef<HTMLDivElement>(null);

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
      box.current?.querySelector(`[id="${CSS.escape(id)}"]`)?.scrollIntoView();
    } else if (event.button === 0) onLink(href);
  }

  return <div ref={box} className="readme" onClick={click} onAuxClick={click} />;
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
