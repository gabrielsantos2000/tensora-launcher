import { Bot, FolderCode, Languages, Sparkles } from "lucide-react";
import { Badge, LevelBadge } from "./Badge";
import type { Locale, Messages } from "./i18n";
import type { Progress } from "./progress";

export default function Achievements({ progress, t, locale }: {
  progress: Progress | null; t: Messages; locale: Locale;
}) {
  if (!progress) return <div className="view" aria-busy />;
  const number = (n: number) => n.toLocaleString(locale);
  const date = (s: number) => new Date(s * 1000).toLocaleDateString(locale);
  const unlocked = progress.achievements.filter((a) => a.unlockedAt !== null).length;
  const ways = [
    { Icon: FolderCode, text: t.wayOpen, xp: 50, limit: t.perDay },
    { Icon: Languages, text: t.wayLanguage, xp: 100, limit: t.perLanguage },
    { Icon: Bot, text: t.wayExtension, xp: 50, limit: t.perDay },
  ];

  return (
    <div className="view">
      <header>
        <h1>{t.achievements}</h1>
        <p className="hint">{t.achievementsHint}</p>
      </header>
      <main>
        <div className="progress-top">
          <section className="card level-card">
            <LevelBadge level={progress.level} />
            <div>
              <h2>{t.level} {progress.level} · {t.ranks[progress.rank]}</h2>
              <p><strong>{number(progress.xp)}</strong> <span className="meta">/ {number(progress.nextLevelXp)} XP</span></p>
              <progress aria-label={t.levelProgress} max={progress.nextLevelXp - progress.levelXp}
                value={progress.xp - progress.levelXp} />
              <p className="meta">{t.missingXp} {number(progress.nextLevelXp - progress.xp)} XP</p>
            </div>
          </section>
          <section className="card">
            <h2 className="state"><Sparkles aria-hidden /> {t.howToEarn}</h2>
            <ul className="ways">
              {ways.map(({ Icon, text, xp, limit }) => (
                <li key={text}>
                  <Icon aria-hidden />
                  <span>{text} <span className="meta">{limit}</span></span>
                  <strong>+{xp} XP</strong>
                </li>
              ))}
            </ul>
          </section>
        </div>

        <div className="section-title">
          <h2>{t.badges}</h2>
          <span className="meta">{unlocked} / {progress.achievements.length}</span>
        </div>
        <ul className="badges">
          {progress.achievements.map((a) => {
            const locked = a.unlockedAt === null;
            return (
              <li key={a.id} className="card">
                <Badge id={a.id} rarity={a.rarity} locked={locked} />
                <h3>{t.achievementNames[a.id]}</h3>
                <p className={`rarity ${a.rarity}`}>{t.rarities[a.rarity]}</p>
                <p className="meta">{t.achievementGoals[a.id]}</p>
                {locked && a.goal > 1 && (
                  <progress aria-label={`${t.achievementNames[a.id]}: ${a.current} / ${a.goal}`} max={a.goal} value={a.current} />
                )}
                <p className="meta foot">
                  {a.unlockedAt !== null ? `${t.unlockedOn} ${date(a.unlockedAt)}`
                    : a.goal > 1 ? `${a.current} / ${a.goal}` : t.locked}
                </p>
              </li>
            );
          })}
        </ul>

        {progress.recent.length > 0 && (
          <>
            <div className="section-title"><h2>{t.recentXp}</h2></div>
            <ul className="recent">
              {progress.recent.map((e) => (
                <li key={e.kind + e.origin}>
                  <span>{t.gains[e.kind]} <strong>{e.origin}</strong></span>
                  <span className="meta">{date(e.at)}</span>
                  <strong>+{e.points} XP</strong>
                </li>
              ))}
            </ul>
          </>
        )}
      </main>
    </div>
  );
}
