const COLS = 144;
const ROWS = 81;
export const CELL = 7;
export const WIDTH = COLS * CELL;
export const HEIGHT = ROWS * CELL;

export async function loadImage(src: string) {
  const image = new Image();
  // Sem isto, a imagem de outro site não pode ser lida de volta.
  image.crossOrigin = "anonymous";
  image.src = src;
  await image.decode();
  return image;
}

/** Desenha a ilustração como uma grade de pontos: quanto mais clara a cor, maior o ponto. */
export function drawDots(target: CanvasRenderingContext2D | OffscreenCanvasRenderingContext2D, image: HTMLImageElement, cols = COLS, rows = ROWS) {
  const sample = new OffscreenCanvas(cols, rows).getContext("2d")!;
  sample.drawImage(image, 0, 0, cols, rows);
  const { data } = sample.getImageData(0, 0, cols, rows);
  target.clearRect(0, 0, cols * CELL, rows * CELL);
  for (let i = 0; i < cols * rows; i++) {
    const [r, g, b, a] = data.subarray(i * 4, i * 4 + 4);
    const light = (Math.max(r, g, b) / 255) * (a / 255);
    if (light < 0.05) continue;
    target.fillStyle = `rgb(${r} ${g} ${b} / ${a / 255})`;
    target.beginPath();
    target.arc(((i % cols) + 0.5) * CELL, (Math.floor(i / cols) + 0.5) * CELL, CELL * (0.18 + 0.28 * light), 0, 2 * Math.PI);
    target.fill();
  }
}
