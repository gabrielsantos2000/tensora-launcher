import { invoke } from "@tauri-apps/api/core";
import { FolderCheck, FolderX, PanelBottom, Tag, X, Zap, type LucideIcon } from "lucide-react";
import { useEffect, useState, type AnimationEvent } from "react";
import { Badge, LevelBadge } from "./Badge";
import mark from "./brand/mark.svg?url&no-inline";
import planet from "./brand/planet.svg?url&no-inline";
import DotArt from "./DotArt";
import type { NoticeView } from "./notices";

const CHIPS: Record<string, LucideIcon> = { cloned: FolderCheck, failed: FolderX, release: Tag, tray: PanelBottom };

/** A janelinha do canto da tela. O Rust guarda a fila e fecha a janela quando ela acaba. */
export default function NoticeWindow() {
  const [view, setView] = useState<NoticeView | null>(null);
  const [count, setCount] = useState(0);
  const [leaving, setLeaving] = useState(false);

  async function next() {
    const found = await invoke<NoticeView | null>("next_notice");
    setLeaving(false);
    setView(found);
    setCount((n) => n + 1);
  }
  useEffect(() => { void next(); }, []);

  /** O tempo na tela é a própria barra: com o mouse em cima, ela para. */
  function ended(event: AnimationEvent) {
    if (event.animationName === "notice-time") setLeaving(true);
    if (event.animationName === "notice-out") void next();
  }

  if (!view) return null;
  return (
    <div key={count} className={`notice-card ${leaving ? "leaving" : ""}`} role="alert" onAnimationEnd={ended}>
      <div className="notice-planet"><DotArt src={planet} /></div>
      <Picture view={view} />
      <div className="notice-text">
        <p className="notice-kicker"><img src={mark} alt="" /> {view.kicker}</p>
        <h1><button type="button" className="cover" onClick={() => { void invoke("open_notice"); setLeaving(true); }}>{view.title}</button></h1>
        {view.body && <p className="notice-body">{view.body}</p>}
        {view.xp ? <p className="notice-xp"><Zap aria-hidden /> +{view.xp} XP</p> : null}
      </div>
      <button type="button" className="notice-close" aria-label={view.close} onClick={() => setLeaving(true)}><X aria-hidden /></button>
      <span className="notice-time" aria-hidden />
    </div>
  );
}

function Picture({ view }: { view: NoticeView }) {
  if (view.badge) return <Badge id={view.badge.id} rarity={view.badge.rarity} />;
  if (view.level) return <LevelBadge level={view.level} />;
  if (view.art) return <div className="notice-art"><DotArt src={view.art} /></div>;
  const Chip = CHIPS[view.chip ?? "release"];
  return (
    <div className="notice-owner">
      {view.avatarUrl ? <><img src={view.avatarUrl} alt="" /><span className={view.chip}><Chip aria-hidden /></span></>
        : <span className="alone"><Chip aria-hidden /></span>}
    </div>
  );
}
