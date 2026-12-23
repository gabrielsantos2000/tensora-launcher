import { Bot, Code, FolderDown, FolderOpen, Languages, LogIn, LogOut, UserRound, type LucideIcon } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { logout, type Account } from "./account";
import { getCloneParent, pickFolder, setCloneParent, toAppError, type AppError } from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import LoginDialog from "./LoginDialog";
import { AgentSelect, EditorSelect } from "./ToolSelects";
import { useTools } from "./useTools";

export default function Settings({ t, locale, onLocale, canLogin, account, onAccount, onLink }: {
  t: Messages; locale: Locale; onLocale: (locale: Locale) => void;
  canLogin: boolean; account: Account | null; onAccount: (account: Account | null) => void; onLink: (url: string) => void;
}) {
  // undefined: ainda carregando.
  const [folder, setFolder] = useState<string | null | undefined>();
  const [signingIn, setSigningIn] = useState(false);
  const [error, setError] = useState<AppError | null>(null);
  const fail = (e: unknown) => setError(toAppError(e));
  const tools = useTools(fail);

  useEffect(() => { getCloneParent().then(setFolder, fail); }, []);

  async function choose() {
    setError(null);
    try {
      const picked = await pickFolder(folder ?? null);
      if (!picked) return;
      await setCloneParent(picked);
      setFolder(picked);
    } catch (e) {
      fail(e);
    }
  }

  function signOut() {
    setError(null);
    logout().then(() => onAccount(null), fail);
  }

  return (
    <div className="view">
      <header>
        <h1>{t.settings}</h1>
        <p className="hint">{t.settingsHint}</p>
      </header>
      <main>
        {error && <p className="notice" role="alert">{describe(error, t, locale)}</p>}
        <div className="settings">
          {(canLogin || account) && (
            <>
              <h2>{t.account}</h2>
              <div className="card">
                {account ? (
                  <Row Icon={UserRound} image={account.avatarUrl} title={account.name ?? account.login} hint={`@${account.login}. ${t.accountHint}`}>
                    <button type="button" onClick={signOut}><LogOut aria-hidden /> {t.signOut}</button>
                  </Row>
                ) : (
                  <Row Icon={UserRound} title={t.noAccount} hint={t.signInHint}>
                    <button type="button" className="primary" onClick={() => setSigningIn(true)}><LogIn aria-hidden /> {t.signIn}</button>
                  </Row>
                )}
              </div>
            </>
          )}
          <h2>{t.projects}</h2>
          <div className="card">
            <Row Icon={FolderDown} title={t.baseFolder} hint={t.baseFolderHint}
              extra={folder !== undefined && <code className="folder">{folder ?? t.baseFolderNone}</code>}>
              <button type="button" className={folder === null ? "primary" : ""} onClick={() => void choose()}>
                <FolderOpen aria-hidden /> {folder ? t.changeFolder : t.chooseFolder}
              </button>
            </Row>
          </div>
          <h2>{t.tools}</h2>
          <div className="card">
            <Row Icon={Code} title={t.defaultEditor} hint={t.defaultEditorHint} control="set-editor">
              <EditorSelect id="set-editor" tools={tools} t={t} />
            </Row>
            <Row Icon={Bot} title={t.defaultAgent} hint={t.defaultAgentHint} control="set-agent">
              <AgentSelect id="set-agent" tools={tools} t={t} />
            </Row>
          </div>
          <h2>{t.appearance}</h2>
          <div className="card">
            <Row Icon={Languages} title={t.appLanguage} hint={t.appLanguageHint} control="set-language">
              <select id="set-language" value={locale} onChange={(e) => onLocale(e.target.value as Locale)}>
                <option value="pt-BR" lang="pt-BR">Português (Brasil)</option>
                <option value="en" lang="en">English</option>
              </select>
            </Row>
          </div>
        </div>
      </main>
      {signingIn && (
        <LoginDialog t={t} locale={locale} onLink={onLink}
          onClose={(done) => { setSigningIn(false); if (done) onAccount(done); }} />
      )}
    </div>
  );
}

function Row({ Icon, image, title, hint, extra, control, children }: {
  Icon: LucideIcon; image?: string; title: string; hint: string; extra?: ReactNode; control?: string; children: ReactNode;
}) {
  return (
    <div className="setting">
      {image ? <img className="setting-icon" src={image} alt="" /> : <span className="setting-icon"><Icon aria-hidden /></span>}
      <div>
        {control ? <label htmlFor={control}>{title}</label> : <h3>{title}</h3>}
        <p className="meta">{hint}</p>
        {extra}
      </div>
      {children}
    </div>
  );
}
