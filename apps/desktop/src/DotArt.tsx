import { useEffect, useRef } from "react";
import { drawDots, HEIGHT, loadImage, WIDTH } from "./dots";

export default function DotArt({ src }: { src: string }) {
  const canvas = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    let current = true;
    loadImage(src).then((image) => {
      const target = canvas.current?.getContext("2d");
      if (current && target) drawDots(target, image);
    }, () => {});
    return () => { current = false; };
  }, [src]);

  return <canvas ref={canvas} className="dot-art" width={WIDTH} height={HEIGHT} aria-hidden />;
}
