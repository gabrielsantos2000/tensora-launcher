import { Bot, Boxes, Hourglass, Languages, Rocket, type LucideIcon } from "lucide-react";
import type { AchievementId, Rarity } from "./progress";

const ICONS: Record<AchievementId, LucideIcon> = {
  firstClone: Rocket,
  polyglot: Languages,
  collector: Boxes,
  archaeologist: Hourglass,
  doubleAgent: Bot,
};

const OUTER = [[50, 2], [97, 29], [97, 83], [50, 110], [3, 83], [3, 29]];
const INNER = [[50, 13], [87.5, 34.5], [87.5, 77.5], [50, 99], [12.5, 77.5], [12.5, 34.5]];
/** Luz vindo de cima, à esquerda: cada face da moldura tem o seu tom. */
const TONES = ["f1", "f2", "f3", "f3", "f2", "f1"];
const points = (list: number[][]) => list.map((p) => p.join(",")).join(" ");
const face = (i: number) => {
  const next = (i + 1) % 6;
  return points([OUTER[i], OUTER[next], INNER[next], INNER[i]]);
};

/** Decorativa: o nome e a raridade ficam sempre escritos ao lado. */
export function Badge({ id, rarity, locked = false }: { id: AchievementId; rarity: Rarity; locked?: boolean }) {
  const Icon = ICONS[id];
  return (
    <span className={`badge ${locked ? "locked" : rarity}`} aria-hidden>
      <svg viewBox="0 0 100 112">
        <polygon className="core" points={points(INNER)} />
        {TONES.map((tone, i) => <polygon key={i} className={tone} points={face(i)} />)}
        <Icon x="29" y="35" width="42" height="42" />
      </svg>
    </span>
  );
}

/** Hexágono aberto embaixo, com a estrela do símbolo. */
export function LevelBadge({ level }: { level: number }) {
  return (
    <span className="badge level" aria-hidden>
      <svg viewBox="0 0 100 116">
        <polygon className="core" points={points(INNER)} />
        {[5, 0, 1, 4].map((i) => <polygon key={i} className={TONES[i]} points={face(i)} />)}
        <polygon className="f3" points="97,86 97,83 87.5,77.5 62,92 62,103.5" />
        <polygon className="f2" points="3,86 3,83 12.5,77.5 38,92 38,103.5" />
        <path className="star" d="M50 89q2 10.500 12 12.500q-10 2-12 12.500q-2-10.500-12-12.500q10-2 12-12.500Z" />
        <text x="50" y="57" textAnchor="middle" dominantBaseline="central"
          fontSize={level > 99 ? 26 : 34}>{level}</text>
      </svg>
    </span>
  );
}
