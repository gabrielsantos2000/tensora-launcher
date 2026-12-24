import { useEffect, useMemo, useState } from "react";
import { getEditions } from "./api";
import { bundled, type Edition } from "./newsData";

const EVERY = 60 * 60 * 1000;

/** Edições da mais nova para a mais antiga. Consulta ao abrir o app e a cada hora. */
export function useEditions() {
  const [published, setPublished] = useState<Edition[]>([]);
  const [ready, setReady] = useState(false);

  useEffect(() => {
    // Sem mudança, mantém os mesmos objetos: as ilustrações não são desenhadas de novo.
    const load = (refresh: boolean) => getEditions(refresh).then((next) => {
      setPublished((old) => (JSON.stringify(old) === JSON.stringify(next) ? old : next));
    }, () => {});
    // As guardadas aparecem logo, sem esperar a internet.
    load(false).then(() => load(true)).then(() => setReady(true));
    const timer = setInterval(() => void load(true), EVERY);
    return () => clearInterval(timer);
  }, []);

  const editions = useMemo(() => {
    const byDay = new Map([...bundled, ...published].map((e) => [e.to, e]));
    return [...byDay.values()].sort((a, b) => b.to.localeCompare(a.to));
  }, [published]);

  /** `ready`: a primeira consulta terminou, com ou sem internet. */
  return { editions, ready };
}
