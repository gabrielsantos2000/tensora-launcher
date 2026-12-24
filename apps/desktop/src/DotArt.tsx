import { useEffect, useRef } from "react";
import { CELL, drawDots, loadImage } from "./dots";

export default function DotArt({ src, cols = 144, rows = 81 }: { src: string; cols?: number; rows?: number }) {
  const canvas = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    let current = true;
    loadImage(src).then((image) => {
      const target = canvas.current?.getContext("2d");
      if (current && target) drawDots(target, image, cols, rows);
    }, () => {});
    return () => { current = false; };
  }, [src]);

  return <canvas ref={canvas} className="dot-art" width={cols * CELL} height={rows * CELL} aria-hidden />;
}
