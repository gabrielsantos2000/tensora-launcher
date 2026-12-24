import { Bell, Bot, CircleCheck, Code, FolderDown, FolderOpen, Languages, LogIn, LogOut, Newspaper, PanelBottom, Scale, Tag, Trophy, UserRound, type LucideIcon } from "lucide-react";
import { getVersion } from "@tauri-apps/api/app";
import { useEffect, useState, type ReactNode } from "react";
import { logout, type Account } from "./account";
import { getCloneParent, pickFolder, setCloneParent, toAppError, type AppError } from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import LoginDialog from "./LoginDialog";
import { AgentSelect, EditorSelect } from "./ToolSelects";
import { NOTICE_KINDS, noticePrefs, saveNoticePrefs, send, type NoticeKind } from "./notices";
import { saveTray, trayOn } from "./tray";
import { useTools } from "./useTools";

const SOURCE = "https://github.com/gabrielsantos2000/tensora-launcher";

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

  const [notices, setNotices] = useState(noticePrefs);
  const [tray, setTray] = useState(trayOn);
  const [version, setVersion] = useState("");
  useEffect(() => { getVersion().then(setVersion, () => {}); }, []);

  function toggleNotice(kind: NoticeKind, on: boolean) {
    const next = { ...notices, [kind]: on };
    saveNoticePrefs(next);
    setNotices(next);
  }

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
            <Group title={t.account} hint={t.accountAbout} className="account-card">
              {account ? (
                <Row Icon={UserRound} image={account.avatarUrl} hint={`@${account.login}. ${t.accountHint}`}
                  title={<>{account.name ?? account.login} <span className="connected"><CircleCheck aria-hidden /> {t.connected}</span></>}>
                  <button type="button" onClick={signOut}><LogOut aria-hidden /> {t.signOut}</button>
                </Row>
              ) : (
                <Row Icon={UserRound} title={t.noAccount} hint={t.signInHint}>
                  <button type="button" className="primary" onClick={() => setSigningIn(true)}><LogIn aria-hidden /> {t.signIn}</button>
                </Row>
              )}
            </Group>
          )}
          <Group title={t.projects} hint={t.projectsAbout}>
            <Row Icon={FolderDown} title={t.baseFolder} hint={t.baseFolderHint} />
            <div className="folder">
              <code>{folder === undefined ? "" : folder ?? t.baseFolderNone}</code>
              <button type="button" className={folder === null ? "primary" : ""} onClick={() => void choose()}>
                <FolderOpen aria-hidden /> {folder ? t.changeFolder : t.chooseFolder}
              </button>
            </div>
          </Group>
          <Group title={t.tools} hint={t.toolsAbout}>
            <Row Icon={Code} title={t.defaultEditor} hint={t.defaultEditorHint} control="set-editor">
              <EditorSelect id="set-editor" tools={tools} t={t} />
            </Row>
            <Row Icon={Bot} title={t.defaultAgent} hint={t.defaultAgentHint} control="set-agent">
              <AgentSelect id="set-agent" tools={tools} t={t} />
            </Row>
          </Group>
          <Group title={t.notices} hint={t.noticesAbout}>
            <Row Icon={PanelBottom} title={t.tray} hint={t.trayHint} control="set-tray">
              <input id="set-tray" type="checkbox" role="switch" className="switch" checked={tray}
                onChange={(e) => { setTray(e.target.checked); saveTray(e.target.checked, t).catch(fail); }} />
            </Row>
            {NOTICE_KINDS.map((kind) => (
              <Row key={kind} Icon={NOTICE_ICONS[kind]} title={t.noticeKinds[kind].title} hint={t.noticeKinds[kind].hint} control={`notice-${kind}`}>
                <input id={`notice-${kind}`} type="checkbox" role="switch" className="switch" checked={notices[kind]}
                  onChange={(e) => toggleNotice(kind, e.target.checked)} />
              </Row>
            ))}
            <Row Icon={Bell} title={t.noticeTest} hint={t.noticeTestHint}>
              <button type="button" onClick={() => {
                setError(null);
                send("achievements", {
                  kicker: t.noticeTestTitle, title: "Tensora Launcher", body: t.noticeTestBody, close: t.close, badge: { id: "firstClone", rarity: "epic" },
                }, { screen: "achievements" }).catch(fail);
              }}>{t.sendTest}</button>
            </Row>
          </Group>
          <Group title={t.appearance} hint={t.appearanceAbout}>
            <Row Icon={Languages} title={t.appLanguage} hint={t.appLanguageHint} control="set-language">
              <select id="set-language" value={locale} onChange={(e) => onLocale(e.target.value as Locale)}>
                <option value="pt-BR" lang="pt-BR">Português (Brasil)</option>
                <option value="en" lang="en">English</option>
              </select>
            </Row>
          </Group>
          <Group title={t.aboutApp} hint={t.aboutHint}>
            <Row Icon={Scale} title={`Tensora Launcher ${version}`} hint={t.licenseHint}>
              <button type="button" onClick={() => onLink(SOURCE)}><Code aria-hidden /> {t.viewSource}</button>
            </Row>
          </Group>
        </div>
      </main>
      {signingIn && (
        <LoginDialog t={t} locale={locale} onLink={onLink}
          onClose={(done) => { setSigningIn(false); if (done) onAccount(done); }} />
      )}
    </div>
  );
}

const NOTICE_ICONS: Record<NoticeKind, LucideIcon> = { clones: FolderDown, achievements: Trophy, releases: Tag, news: Newspaper };

function Group({ title, hint, className = "", children }: { title: string; hint: string; className?: string; children: ReactNode }) {
  return (
    <section>
      <div>
        <h2>{title}</h2>
        <p className="hint">{hint}</p>
      </div>
      <div className={`card ${className}`}>{children}</div>
    </section>
  );
}

function Row({ Icon, image, title, hint, control, children }: {
  Icon: LucideIcon; image?: string; title: ReactNode; hint: string; control?: string; children?: ReactNode;
}) {
  return (
    <div className="setting">
      {image ? <img className="setting-icon" src={image} alt="" /> : <span className="setting-icon"><Icon aria-hidden /></span>}
      <div>
        {control ? <label htmlFor={control}>{title}</label> : <h3>{title}</h3>}
        <p className="meta">{hint}</p>
      </div>
      {children}
    </div>
  );
}
