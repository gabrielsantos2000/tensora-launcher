import DOMPurify from "dompurify";
import type { MouseEvent } from "react";

/** HTML de terceiros (README e notas de versão), sem scripts, formulários nem estilos. */
export function safeHtml(html: string, fullName: string): DocumentFragment {
  const content = DOMPurify.sanitize(html, {
    RETURN_DOM_FRAGMENT: true,
    USE_PROFILES: { html: true },
    FORBID_TAGS: ["style", "form", "input", "button", "textarea", "select", "source", "video", "audio"],
    FORBID_ATTR: ["style", "class", "srcset"],
  }) ?? new DocumentFragment();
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
  return content;
}

/** Nenhum link navega dentro do app: devolve o endereço para abrir no navegador. */
export function clickedLink(event: MouseEvent): string | null {
  const link = (event.target as Element).closest("a");
  if (!link) return null;
  event.preventDefault();
  return link.getAttribute("href");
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
