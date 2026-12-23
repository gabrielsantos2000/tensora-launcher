import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { Repo } from "./api";

export interface Account {
  login: string;
  name: string | null;
  avatarUrl: string;
}

export interface LoginCode {
  userCode: string;
  verificationUri: string;
}

export interface Profile {
  url: string;
  bio: string | null;
  company: string | null;
  location: string | null;
  website: string | null;
  followers: number;
  following: number;
  publicRepos: number;
  createdAt: string | null;
  repos: Repo[];
  starred: Repo[];
}

export const getProfile = () => invoke<Profile>("get_profile");
export const startLogin = () => invoke<LoginCode>("start_login");
export const finishLogin = () => invoke<Account>("finish_login");
export const cancelLogin = () => invoke<void>("cancel_login");
export const logout = () => invoke<void>("logout");

/** Conta do GitHub. `refresh` muda quando vale conferir se ela ainda está ativa. */
export function useAccount(refresh: unknown) {
  const [view, setView] = useState<{ available: boolean; account: Account | null }>({ available: false, account: null });
  useEffect(() => {
    // A conta é opcional: se falhar, o app segue sem ela.
    invoke<typeof view>("get_account").then(setView, () => {});
  }, [refresh]);
  return { ...view, setAccount: (account: Account | null) => setView((v) => ({ ...v, account })) };
}
