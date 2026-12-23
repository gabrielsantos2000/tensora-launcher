import {
  Building2, CalendarDays, Code, ExternalLink, FolderDown, FolderGit2, Globe, MapPin, Pencil, Trophy, UserRound, UsersRound,
} from "lucide-react";
import { useEffect, useState } from "react";
import { getProfile, type Account, type Profile as ProfileData } from "./account";
import { getLibrary, getRepo, toAppError, type AppError, type LibraryItem, type Repo } from "./api";
import { Badge, LevelBadge } from "./Badge";
import { describe, type Locale, type Messages } from "./i18n";
import type { Progress } from "./progress";
import { Fact, Panel } from "./RepoAside";
import RepoCard from "./RepoCard";

type Section = "library" | "repos" | "starred";

export default function Profile({ account, progress, t, locale, onOpen, onLink, onTab }: {
  account: Account; progress: Progress | null; t: Messages; locale: Locale;
  onOpen: (repo: Repo) => void; onLink: (url: string) => void; onTab: (tab: "achievements" | "catalog") => void;
}) {
  const [profile, setProfile] = useState<ProfileData | null>(null);
  const [library, setLibrary] = useState<LibraryItem[] | null>(null);
  const [section, setSection] = useState<Section>("library");
  const [profileError, setProfileError] = useState<AppError | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const fail = (e: unknown) => setError(toAppError(e));

  function load() {
    setProfileError(null);
    getProfile().then(setProfile, (e) => setProfileError(toAppError(e)));
  }
  useEffect(() => {
    load();
    getLibrary().then(setLibrary, fail);
  }, []);

  function openCloned(item: LibraryItem) {
    setError(null);
    getRepo(item.fullName).then(onOpen, fail);
  }

  const number = (n: number) => n.toLocaleString(locale);
  const date = (d: Date) => d.toLocaleDateString(locale);
  const unlocked = progress?.achievements.filter((a) => a.unlockedAt !== null) ?? [];
  const languages = new Set(library?.map((p) => p.language).filter(Boolean)).size;
  const tabs = [
    { id: "library", label: t.library, count: library?.length },
    { id: "repos", label: t.myRepos, count: profile?.publicRepos },
    { id: "starred", label: t.starred, count: undefined },
  ] as const;
  const repos = section === "repos" ? profile?.repos : profile?.starred;

  return (
    <div className="view">
      <main className="repo-page">
        <section className="banner">
          <img className="banner-art" src={account.avatarUrl} alt="" />
          <div className="head title">
            <img src={account.avatarUrl} alt="" width={104} height={104} />
            <div className="name">
              <h1>{account.name ?? account.login}</h1>
              <p className="facts">
                <span>@{account.login}</span>
                {progress && <span className="rank">{t.level} {progress.level} · {t.ranks[progress.rank]}</span>}
              </p>
            </div>
          </div>
          <div className="dock">
            <div className="dock-text">
              {profile?.bio && <strong>{profile.bio}</strong>}
              <span className="meta">{t.profilePrivate}</span>
            </div>
            <div className="actions">
              <button type="button" onClick={() => onLink("https://github.com/settings/profile")}><Pencil aria-hidden /> {t.editGithub}</button>
              <button type="button" disabled={!profile} onClick={() => onLink(profile!.url)}><ExternalLink aria-hidden /> {t.viewGithub}</button>
            </div>
          </div>
        </section>

        <div className="repo-grid">
          <div className="repo-main">
            <div className="segments" role="group" aria-label={t.projects}>
              {tabs.map(({ id, label, count }) => (
                <button key={id} type="button" aria-pressed={section === id} onClick={() => setSection(id)}>
                  {label} {count !== undefined && <span className="count">{number(count)}</span>}
                </button>
              ))}
            </div>
            {error && <p className="notice" role="alert">{describe(error, t, locale)}</p>}
            {section === "library" ? (
              <>
                {library?.length === 0 && (
                  <div className="empty">
                    <p>{t.libraryEmpty}</p>
                    <button type="button" className="primary" onClick={() => onTab("catalog")}>{t.seeCatalog}</button>
                  </div>
                )}
                <ul className="repos">
                  {library?.map((item) => (
                    <li key={item.id}><ClonedCard item={item} t={t} date={date} onOpen={() => openCloned(item)} /></li>
                  ))}
                </ul>
              </>
            ) : profileError ? (
              <div className="notice" role="alert">
                <p>{describe(profileError, t, locale)}</p>
                <button type="button" onClick={load}>{t.retry}</button>
              </div>
            ) : (
              <>
                {repos?.length === 0 && <p className="empty">{section === "repos" ? t.noRepos : t.noStarred}</p>}
                <ul className="repos" aria-busy={!repos}>
                  {repos?.map((repo) => (
                    <li key={repo.id}><RepoCard repo={repo} t={t} locale={locale} onOpen={() => onOpen(repo)} /></li>
                  )) ?? Array.from({ length: 4 }, (_, i) => <li key={i} className="skeleton" />)}
                </ul>
              </>
            )}
          </div>

          <aside className="aside">
            {progress && (
              <Panel title={t.level}>
                <div className="profile-level">
                  <LevelBadge level={progress.level} />
                  <div>
                    <strong>{t.ranks[progress.rank]}</strong>
                    <progress aria-label={t.levelProgress} max={progress.nextLevelXp - progress.levelXp} value={progress.xp - progress.levelXp} />
                    <span className="meta">{number(progress.xp)} / {number(progress.nextLevelXp)} XP</span>
                  </div>
                </div>
              </Panel>
            )}
            {progress && (
              <Panel title={`${t.badges} (${unlocked.length}/${progress.achievements.length})`}>
                {unlocked.length === 0 && <p className="meta">{t.noBadges}</p>}
                <ul className="profile-badges">
                  {unlocked.map((a) => (
                    <li key={a.id}>
                      <Badge id={a.id} rarity={a.rarity} />
                      <div><strong>{t.achievementNames[a.id]}</strong><p className={`rarity ${a.rarity}`}>{t.rarities[a.rarity]}</p></div>
                    </li>
                  ))}
                </ul>
                <button type="button" className="row-button see-all" onClick={() => onTab("achievements")}><Trophy aria-hidden /> {t.seeAll}</button>
              </Panel>
            )}
            <Panel title={t.statistics}>
              <dl className="numbers">
                <Fact Icon={FolderDown} label={t.clonedProjects}>{number(library?.length ?? 0)}</Fact>
                <Fact Icon={Code} label={t.usedLanguages}>{number(languages)}</Fact>
              </dl>
            </Panel>
            {profile && (
              <Panel title="GitHub">
                <dl className="numbers">
                  <Fact Icon={FolderGit2} label={t.publicRepos}>{number(profile.publicRepos)}</Fact>
                  <Fact Icon={UsersRound} label={t.followers}>{number(profile.followers)}</Fact>
                  <Fact Icon={UserRound} label={t.following}>{number(profile.following)}</Fact>
                  {profile.createdAt && <Fact Icon={CalendarDays} label={t.memberSince}>{date(new Date(profile.createdAt))}</Fact>}
                </dl>
                {(profile.location || profile.company || profile.website) && (
                  <ul className="about">
                    {profile.location && <li><MapPin aria-hidden /> <span>{profile.location}</span></li>}
                    {profile.company && <li><Building2 aria-hidden /> <span>{profile.company}</span></li>}
                    {profile.website && (
                      <li><Globe aria-hidden />
                        <button type="button" className="link" onClick={() => onLink(profile.website!)}>{profile.website.replace(/^https?:\/\//, "")}</button>
                      </li>
                    )}
                  </ul>
                )}
              </Panel>
            )}
          </aside>
        </div>
      </main>
    </div>
  );
}

function ClonedCard({ item, t, date, onOpen }: {
  item: LibraryItem; t: Messages; date: (d: Date) => string; onOpen: () => void;
}) {
  const [owner, name] = item.fullName.split("/");
  return (
    <article className="card">
      <div className="head">
        <img src={`https://github.com/${owner}.png?size=96`} alt="" width={40} height={40} loading="lazy" />
        <div className="name">
          <h2 title={item.fullName}><button type="button" className="cover" onClick={onOpen}>{name}</button></h2>
          <span>{owner}</span>
        </div>
      </div>
      <p className="description">{item.description ?? t.noDescription}</p>
      <p className="facts">
        {item.language && <span>{item.language}</span>}
        <span>{!item.exists ? t.missing : item.lastUsedAt ? `${t.lastUsed} ${date(new Date(item.lastUsedAt * 1000))}` : t.neverUsed}</span>
      </p>
    </article>
  );
}
