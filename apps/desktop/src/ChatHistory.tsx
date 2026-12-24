import { Trash2 } from "lucide-react";
import { useEffect, useState } from "react";
import { getChats, removeChat, type ChatSummary } from "./api";
import type { Locale, Messages } from "./i18n";

function when(seconds: number, locale: Locale) {
  const date = new Date(seconds * 1000);
  const today = date.toDateString() === new Date().toDateString();
  return new Intl.DateTimeFormat(locale, today ? { hour: "2-digit", minute: "2-digit" } : { day: "numeric", month: "short", year: "numeric" }).format(date);
}

/** Ocupa o lugar da conversa. `onRemove` sem número: todas foram apagadas. */
export default function ChatHistory({ t, locale, current, onOpen, onRemove, onFail }: {
  t: Messages; locale: Locale; current: number | null;
  onOpen: (id: number) => void; onRemove: (id: number | null) => void; onFail: (error: unknown) => void;
}) {
  const [chats, setChats] = useState<ChatSummary[] | null>(null);
  // O que espera confirmação para ser apagado.
  const [asking, setAsking] = useState<number | "all" | null>(null);

  useEffect(() => { getChats().then(setChats, onFail); }, []);

  async function remove(id: number | null) {
    try {
      await removeChat(id);
      setChats((all) => all && all.filter((chat) => id !== null && chat.id !== id));
      setAsking(null);
      onRemove(id);
    } catch (e) {
      onFail(e);
    }
  }

  const confirm = (id: number | null) => (
    <div className="confirm">
      <span>{id === null ? t.removeAllChats : t.removeChat}</span>
      <button type="button" className="danger" onClick={() => void remove(id)}>{t.deleteChat}</button>
      <button type="button" className="quiet" autoFocus onClick={() => setAsking(null)}>{t.cancel}</button>
    </div>
  );

  return (
    <div className="history">
      <p className="hint">{t.historyHint}</p>
      {chats?.length === 0 && <p className="empty">{t.noChats}</p>}
      <ul>
        {chats?.map((chat) => (
          <li key={chat.id}>
            {asking === chat.id ? confirm(chat.id) : (
              <>
                <button type="button" className="open" aria-current={chat.id === current || undefined} onClick={() => onOpen(chat.id)}>
                  <span>{chat.title}</span>
                  <small>{when(chat.updatedAt, locale)}</small>
                </button>
                <button type="button" className="quiet icon" aria-label={`${t.deleteChat}: ${chat.title}`} title={t.deleteChat} onClick={() => setAsking(chat.id)}>
                  <Trash2 aria-hidden />
                </button>
              </>
            )}
          </li>
        ))}
      </ul>
      {chats && chats.length > 1 && (asking === "all" ? confirm(null)
        : <button type="button" className="quiet clear" onClick={() => setAsking("all")}>{t.clearHistory}</button>)}
    </div>
  );
}
