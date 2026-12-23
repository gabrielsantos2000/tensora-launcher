import { useEffect, useRef } from "react";

const COLS = 144;
const ROWS = 81;
const CELL = 7;

/** Desenha a ilustração como uma grade de pontos: quanto mais clara a cor, maior o ponto. */
export default function DotArt({ src }: { src: string }) {
  const canvas = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    let current = true;
    const image = new Image();
    image.onload = () => {
      const target = canvas.current?.getContext("2d");
      const sample = new OffscreenCanvas(COLS, ROWS).getContext("2d");
      if (!current || !target || !sample) return;
      sample.drawImage(image, 0, 0, COLS, ROWS);
      const { data } = sample.getImageData(0, 0, COLS, ROWS);
      target.clearRect(0, 0, COLS * CELL, ROWS * CELL);
      for (let i = 0; i < COLS * ROWS; i++) {
        const [r, g, b, a] = data.subarray(i * 4, i * 4 + 4);
        const light = (Math.max(r, g, b) / 255) * (a / 255);
        if (light < 0.05) continue;
        target.fillStyle = `rgb(${r} ${g} ${b} / ${a / 255})`;
        target.beginPath();
        target.arc(((i % COLS) + 0.5) * CELL, (Math.floor(i / COLS) + 0.5) * CELL, CELL * (0.18 + 0.28 * light), 0, 2 * Math.PI);
        target.fill();
      }
    };
    image.src = src;
    return () => { current = false; };
  }, [src]);

  return <canvas ref={canvas} className="dot-art" width={COLS * CELL} height={ROWS * CELL} aria-hidden />;
}
