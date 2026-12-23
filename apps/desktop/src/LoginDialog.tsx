import { CircleAlert, Copy, LoaderCircle } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { cancelLogin, finishLogin, startLogin, type Account, type LoginCode } from "./account";
import { toAppError, type AppError } from "./api";
import { describe, type Locale, type Messages } from "./i18n";

export default function LoginDialog({ t, locale, onLink, onClose }: {
  t: Messages; locale: Locale; onLink: (url: string) => void; onClose: (account: Account | null) => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const open = useRef(true);
  const [code, setCode] = useState<LoginCode | null>(null);
  const [error, setError] = useState<AppError | null>(null);

  async function run() {
    setCode(null);
    setError(null);
    try {
      const next = await startLogin();
      if (!open.current) return void cancelLogin();
      setCode(next);
      const account = await finishLogin();
      if (open.current) onClose(account);
    } catch (e) {
      const failure = toAppError(e);
      if (!open.current || failure.kind === "cancelled") return;
      setCode(null);
      setError(failure);
    }
  }

  useEffect(() => {
    open.current = true;
    dialog.current!.showModal();
    void run();
    return () => {
      open.current = false;
      void cancelLogin();
    };
  }, []);

  function copyAndOpen() {
    // Sem acesso à área de transferência, o código continua visível para digitar.
    navigator.clipboard.writeText(code!.userCode).catch(() => {});
    onLink(code!.verificationUri);
  }

  return (
    <dialog ref={dialog} className="login" aria-labelledby="login-title" onCancel={(e) => { e.preventDefault(); onClose(null); }}>
      <h2 id="login-title">{t.signIn}</h2>
      {!error && <p className="path">{t.loginSteps}</p>}
      {code && <p className="user-code" aria-label={t.loginCode}>{code.userCode}</p>}
      <div role="status">
        {error ? <p className="problem"><CircleAlert aria-hidden /> {describe(error, t, locale)}</p>
          : <p className="meta state"><LoaderCircle className="spin" aria-hidden /> {code ? t.loginWaiting : t.connecting}</p>}
      </div>
      <div className="actions">
        {error && <button type="button" className="primary" onClick={() => void run()}>{t.retry}</button>}
        {code && <button type="button" className="primary" onClick={copyAndOpen}><Copy aria-hidden /> {t.loginOpen}</button>}
        <button type="button" className="quiet" onClick={() => onClose(null)}>{t.cancel}</button>
      </div>
    </dialog>
  );
}
