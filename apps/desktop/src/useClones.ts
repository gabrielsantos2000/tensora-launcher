import { useRef, useState } from "react";
import { cancelClone, cloneProject, toAppError, type AppError, type CloneProgress, type Repo } from "./api";

export type CloneState =
  | { status: "running"; progress: CloneProgress; cancelling: boolean }
  | { status: "done" }
  | { status: "failed"; error: AppError };

/** Fica no topo do app para a clonagem continuar visível ao trocar de tela. */
export function useClones() {
  const [clones, setClones] = useState<Record<string, CloneState>>({});
  const running = useRef(new Set<string>());

  async function start(repo: Repo, parent: string) {
    const name = repo.fullName;
    if (running.current.has(name)) return;
    running.current.add(name);
    const set = (state: CloneState) => setClones((all) => ({ ...all, [name]: state }));
    set({ status: "running", progress: { phase: "connecting" }, cancelling: false });
    try {
      await cloneProject(repo, parent, (progress) => {
        if (!running.current.has(name)) return; // aviso atrasado, após o fim
        setClones((all) => {
          const current = all[name];
          return current?.status === "running" ? { ...all, [name]: { ...current, progress } } : all;
        });
      });
      set({ status: "done" });
    } catch (e) {
      set({ status: "failed", error: toAppError(e) });
    } finally {
      running.current.delete(name);
    }
  }

  function cancel(name: string) {
    void cancelClone(name);
    setClones((all) => {
      const current = all[name];
      return current?.status === "running" ? { ...all, [name]: { ...current, cancelling: true } } : all;
    });
  }

  return { clones, start, cancel };
}
