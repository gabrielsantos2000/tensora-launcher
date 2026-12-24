import { useEffect, useRef, useState } from "react";
import { cancelReading, toAppError, type AppError } from "./api";

/** Um pedido de leitura ao agente. Cancelar volta ao início. */
export function useReading<T>(read: () => Promise<T>) {
  const [result, setResult] = useState<T | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [busy, setBusy] = useState(false);
  const mounted = useRef(false);

  // Sair da tela encerra a leitura em andamento, para não gastar a conta à toa.
  const reading = useRef(false);
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      if (reading.current) void cancelReading();
    };
  }, []);

  async function start() {
    setError(null);
    setBusy(true);
    reading.current = true;
    try {
      const value = await read();
      if (mounted.current) setResult(value);
    } catch (e) {
      const failure = toAppError(e);
      if (mounted.current && failure.kind !== "cancelled") setError(failure);
    }
    reading.current = false;
    if (mounted.current) setBusy(false);
  }

  return { result, error, busy, start, cancel: () => void cancelReading() };
}
