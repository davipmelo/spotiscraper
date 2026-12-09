import { invoke } from "@tauri-apps/api/core";

export interface User {
  id: string;
  displayName: string;
  avatar: string | null;
}

export interface Playlist {
  id: string;
  name: string;
  ownerId: string;
  ownerName: string;
  thumb: string | null;
  images: string[];
  tracks: number | null;
  public: boolean | null;
  collaborative: boolean;
  owned: boolean;
}

export interface Library {
  userId: string;
  displayName: string;
  playlists: Playlist[];
}

export interface Progress {
  id: string;
  status: "working" | "done" | "error" | "cancelled";
  width: number | null;
  height: number | null;
  file: string | null;
  error: string | null;
}

export interface Summary {
  saved: number;
  failed: number;
  cancelled: boolean;
  folder: string;
}

export interface Job {
  id: string;
  name: string;
  user: string;
  images: string[];
}

export const api = {
  session: () => invoke<User | null>("session"),
  login: () => invoke<User>("login"),
  cancelLogin: () => invoke<void>("cancel_login"),
  logout: () => invoke<void>("logout"),
  myPlaylists: () => invoke<Library>("my_playlists"),
  userPlaylists: (input: string) => invoke<Library>("user_playlists", { input }),
  fromLinks: (inputs: string[]) => invoke<{ playlists: Playlist[]; failed: string[] }>("playlists_from_links", { inputs }),
  setVisibility: (ids: string[], isPublic: boolean) =>
    invoke<{ id: string; ok: boolean; actual: boolean | null; error: string | null }[]>("set_visibility", { ids, public: isPublic }),
  checkVisibility: (ids: string[]) => invoke<{ id: string; public: boolean | null }[]>("check_visibility", { ids }),
  defaultFolder: () => invoke<string>("default_folder"),
  download: (jobs: Job[], folder: string) => invoke<Summary>("download_covers", { jobs, folder }),
  cancelDownload: () => invoke<void>("cancel_download"),
  openFolder: (folder: string) => invoke<void>("open_folder", { folder }),
};

export const isMac = navigator.userAgent.includes("Mac");
