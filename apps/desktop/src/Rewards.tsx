import { X } from "lucide-react";
import { useEffect } from "react";
import { Badge, LevelBadge } from "./Badge";
import type { Messages } from "./i18n";
import type { Reward } from "./progress";

export default function Rewards({ rewards, t, onDismiss }: {
  rewards: Reward[]; t: Messages; onDismiss: (key: number) => void;
}) {
  return (
    <div className="rewards" role="status">
      {rewards.map((r) => <Toast key={r.key} reward={r} t={t} onDismiss={() => onDismiss(r.key)} />)}
    </div>
  );
}

function Toast({ reward, t, onDismiss }: { reward: Reward; t: Messages; onDismiss: () => void }) {
  // Só o ganho simples some sozinho; insígnia e nível novo esperam o usuário.
  const brief = !reward.level && !reward.achievements.length;
  useEffect(() => {
    if (!brief) return;
    const timer = setTimeout(onDismiss, 6000);
    return () => clearTimeout(timer);
  }, []);

  return (
    <div className="reward">
      <div>
        {reward.achievements.map((a) => (
          <div key={a.id} className="reward-line">
            <Badge id={a.id} rarity={a.rarity} />
            <div>
              <p className="meta">{t.newBadge}</p>
              <strong>{t.achievementNames[a.id]}</strong>
              <p className={`rarity ${a.rarity}`}>{t.rarities[a.rarity]}</p>
            </div>
          </div>
        ))}
        {reward.level && (
          <div className="reward-line">
            <LevelBadge level={reward.level} />
            <div><p className="meta">{t.levelUp}</p><strong>{t.level} {reward.level}</strong></div>
          </div>
        )}
        {reward.xp > 0 && <p className="gain">+{reward.xp} XP</p>}
      </div>
      <button type="button" className="quiet" aria-label={t.close} onClick={onDismiss}><X aria-hidden /></button>
    </div>
  );
}
