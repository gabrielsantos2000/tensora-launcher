import { ArrowLeft, ArrowUp, Bot, History, PanelRight, Plus, Search, BotMessageSquare, X } from "lucide-react";
import { useEffect, useRef, useState, type FormEvent, type KeyboardEvent, type PointerEvent } from "react";
import { AgentArt, AgentIcon } from "./AgentArt";
import {
  askAssistant, cancelQuestion, getChat, saveChat, toAppError,
  type AppError, type AssistantAnswer, type AssistantSearch, type Repo,
} from "./api";
import ChatHistory from "./ChatHistory";
import { describe, type Locale, type Messages } from "./i18n";
import RepoCard from "./RepoCard";
import { AGENT_NAMES } from "./skills";
import { AgentSelect, ModelSelect } from "./ToolSelects";
import { useModels } from "./useModels";
import { useTools } from "./useTools";

const [MIN_WIDTH, MAX_WIDTH] = [300, 680];

interface Turn {
  id: number;
  question: string;
  answer?: AssistantAnswer;
  error?: AppError;
}

const label = (s: AssistantSearch) => [
  s.text, s.topic && `#${s.topic}`, s.language, s.minStars > 0 && `★ ${s.minStars}+`, s.createdAfter && `≥ ${s.createdAfter}`,
].filter(Boolean).join(" · ");

export default function Assistant({ t, locale, hidden, onClose, onOpen, onSearch, onAgents }: {
  t: Messages; locale: Locale; hidden: boolean; onClose: () => void;
  onOpen: (repo: Repo) => void; onSearch: (search: AssistantSearch) => void; onAgents: () => void;
}) {
  const [turns, setTurns] = useState<Turn[]>([]);
  const [text, setText] = useState("");
  const [width, setWidth] = useState(() => Number(localStorage.getItem("assistantWidth")) || 380);
  const [failure, setFailure] = useState<AppError | null>(null);
  const tools = useTools((e) => setFailure(toAppError(e)), !hidden);
  const input = useRef<HTMLTextAreaElement>(null);
  const last = useRef<HTMLLIElement>(null);
  const next = useRef(0);
  const { agent } = tools;
  const choice = useModels(agent);
  const [chat, setChat] = useState<number | null>(null);
  const [listing, setListing] = useState(false);
  // Muda ao trocar de conversa: o que chegar da anterior é ignorado.
  const session = useRef(0);
  const waiting = turns.some((turn) => !turn.answer && !turn.error);

  const fail = (e: unknown) => setFailure(toAppError(e));

  // Leva à pergunta nova, e não ao fim: a resposta é lida de cima para baixo.
  useEffect(() => { last.current?.scrollIntoView({ block: "start" }); }, [turns.length]);

  useEffect(() => { if (!hidden) input.current?.focus(); }, [hidden]);

  function resize(next: number) {
    const value = Math.round(Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, next)));
    setWidth(value);
    localStorage.setItem("assistantWidth", String(value));
  }

  function drag(event: PointerEvent<HTMLDivElement>) {
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      resize(event.currentTarget.parentElement!.getBoundingClientRect().right - event.clientX);
    }
  }

  async function ask(question: string) {
    if (!agent || waiting || !question.trim()) return;
    const id = next.current++;
    const started = session.current;
    const answered = turns.flatMap(({ question, answer }) => (answer ? [{ question, answer }] : []));
    const history = answered.map(({ question, answer }) => ({ question, reply: answer.reply, searches: answer.searches }));
    const finish = (result: Partial<Turn>) =>
      setTurns((all) => all.map((turn) => (turn.id === id ? { ...turn, ...result } : turn)));
    question = question.trim();
    setText("");
    setFailure(null);
    setTurns((all) => [...all, { id, question }]);
    try {
      const answer = await askAssistant(agent, choice.model, history, question);
      if (session.current !== started) return;
      finish({ answer });
      saveChat(chat, [...answered, { question, answer }]).then((saved) => {
        if (session.current === started) setChat(saved);
      }, fail);
    } catch (e) {
      if (session.current !== started) return;
      const error = toAppError(e);
      if (error.kind !== "cancelled") return finish({ error });
      setTurns((all) => all.filter((turn) => turn.id !== id));
      setText((current) => current || question);
    }
    input.current?.focus();
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    void ask(text);
  }

  function keys(event: KeyboardEvent) {
    // Durante a composição de acentos, Enter confirma o caractere.
    if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return;
    event.preventDefault();
    void ask(text);
  }

  function reset() {
    session.current++;
    void cancelQuestion();
    setChat(null);
    setTurns([]);
    setText("");
    setFailure(null);
    setListing(false);
    input.current?.focus();
  }

  async function open(id: number) {
    if (id === chat) return setListing(false);
    try {
      const saved = await getChat(id);
      reset();
      setChat(id);
      setTurns(saved.map((turn) => ({ ...turn, id: next.current++ })));
    } catch (e) {
      fail(e);
    }
  }

  return (
    <aside className="assistant" hidden={hidden} style={{ width }} aria-label={t.assistant}>
      <div className="grip" role="separator" aria-orientation="vertical" aria-label={t.resizePanel} tabIndex={0}
        aria-valuenow={width} aria-valuemin={MIN_WIDTH} aria-valuemax={MAX_WIDTH}
        onPointerDown={(e) => { e.preventDefault(); e.currentTarget.setPointerCapture(e.pointerId); }} onPointerMove={drag}
        onKeyDown={(e) => {
          if (e.key === "ArrowLeft") resize(width + 20);
          if (e.key === "ArrowRight") resize(width - 20);
        }} />
      <div className="assistant-top">
        {listing && (
          <button type="button" className="quiet icon" onClick={() => setListing(false)} aria-label={t.back} title={t.back}><ArrowLeft aria-hidden /></button>
        )}
        <h2>{!listing && <BotMessageSquare aria-hidden />} {listing ? t.history : t.assistant}</h2>
        {!listing && (
          <button type="button" className="quiet icon" onClick={() => setListing(true)} aria-label={t.history} title={t.history}><History aria-hidden /></button>
        )}
        {turns.length > 0 && (
          <button type="button" className="quiet icon" onClick={reset} aria-label={t.newChat} title={t.newChat}><Plus aria-hidden /></button>
        )}
        <button type="button" className="quiet icon" onClick={onClose} aria-label={t.closeAssistant} title={`${t.closeAssistant} (Ctrl+L)`}>
          <PanelRight aria-hidden />
        </button>
      </div>
      {listing && (
        <div className="chat">
          {failure && <p className="notice" role="alert">{describe(failure, t, locale)}</p>}
          <ChatHistory t={t} locale={locale} current={chat} onOpen={(id) => void open(id)} onFail={fail}
            onRemove={(id) => { if (id === null || id === chat) { reset(); setListing(true); } }} />
        </div>
      )}
      <div className="chat" hidden={listing}>
        {failure && <p className="notice" role="alert">{describe(failure, t, locale)}</p>}
        {turns.length === 0 && (
          <div className="chat-start">
            {agent ? <AgentArt agent={agent} /> : <Bot aria-hidden />}
            <h2>{agent ? t.assistantStart : t.assistantNoAgent}</h2>
            {agent && <p>{t.assistantHint}</p>}
            {agent ? (
              <div className="chips">
                {t.assistantExamples.map((example) => (
                  <button key={example} type="button" onClick={() => void ask(example)}>{example}</button>
                ))}
              </div>
            ) : (
              <>
                <p>{t.assistantInstall}</p>
                <button type="button" onClick={onAgents}>{t.seeAgents}</button>
              </>
            )}
          </div>
        )}
        <ol className="turns" aria-live="polite">
          {turns.map((turn, i) => (
            <li key={turn.id} ref={i === turns.length - 1 ? last : undefined}>
              <p className="question">{turn.question}</p>
              {turn.answer ? (
                <Result answer={turn.answer} t={t} locale={locale} onOpen={onOpen} onSearch={onSearch} />
              ) : turn.error ? (
                <div className="notice" role="alert">
                  <p>{describe(turn.error, t, locale)}</p>
                </div>
              ) : (
                <p className="thinking">{t.thinking}</p>
              )}
            </li>
          ))}
        </ol>
      </div>
      <form className="ask" hidden={listing} onSubmit={submit}>
        <div className="ask-box">
          <textarea ref={input} rows={2} value={text} onChange={(e) => setText(e.target.value)} onKeyDown={keys} maxLength={1000}
            disabled={!agent} aria-label={t.askLabel} placeholder={t.askPlaceholder} />
          <div className="ask-tools">
            <label title={t.agent}>{agent ? <AgentIcon agent={agent} /> : <Bot aria-hidden />} <AgentSelect tools={tools} t={t} /></label>
            <ModelSelect tools={tools} choice={choice} t={t} />
            {waiting ? (
              <button type="button" className="icon" onClick={() => void cancelQuestion()} aria-label={t.cancel} title={t.cancel}><X aria-hidden /></button>
            ) : (
              <button type="submit" className="primary icon" disabled={!agent || !text.trim()} aria-label={t.send} title={t.send}><ArrowUp aria-hidden /></button>
            )}
          </div>
        </div>
        {agent && <p className="hint">{t.assistantPrivacy.replace("{agent}", AGENT_NAMES[agent])}</p>}
      </form>
    </aside>
  );
}

function Result({ answer, t, locale, onOpen, onSearch }: {
  answer: AssistantAnswer; t: Messages; locale: Locale;
  onOpen: (repo: Repo) => void; onSearch: (search: AssistantSearch) => void;
}) {
  return (
    <>
      <p className="reply">{answer.reply}</p>
      {answer.repos.length > 0 && (
        <ul className="repos">
          {answer.repos.map((repo) => (
            <li key={repo.id}><RepoCard repo={repo} t={t} locale={locale} onOpen={() => onOpen(repo)} /></li>
          ))}
        </ul>
      )}
      {answer.searches.length > 0 && answer.repos.length === 0 && <p className="meta">{t.assistantNothing}</p>}
      {answer.searches.length > 0 && (
        <div className="chips">
          <span className="meta">{t.continueInCatalog}</span>
          {answer.searches.map((search) => (
            <button key={label(search)} type="button" onClick={() => onSearch(search)}><Search aria-hidden /> {label(search)}</button>
          ))}
        </div>
      )}
    </>
  );
}
