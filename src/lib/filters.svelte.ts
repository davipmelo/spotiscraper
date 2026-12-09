import type { Playlist } from "./api";

export type VisFilter = "all" | "public" | "private";
export type CoverFilter = "all" | "custom" | "mosaic" | "none";
export type CollabFilter = "all" | "only" | "hide";
export type SizeFilter = "all" | "empty" | "small" | "medium" | "large";
export type SortKey = "default" | "name" | "tracks" | "owner" | "visibility" | "cover";
export type SortDir = "asc" | "desc";
export type CoverKind = "custom" | "mosaic" | "none";

const KEY = "filters-v1";

/** Auto-generated 2×2 covers live on mosaic.scdn.co; anything else is a real image. */
export function coverKind(p: Playlist): CoverKind {
  if (!p.images.length && !p.thumb) return "none";
  return [...p.images, p.thumb ?? ""].some((u) => u.includes("mosaic.scdn.co")) ? "mosaic" : "custom";
}

const collator = new Intl.Collator(undefined, { sensitivity: "base", numeric: true });

class Filters {
  owned = $state(true);
  followed = $state(true);
  visibility = $state<VisFilter>("all");
  cover = $state<CoverFilter>("all");
  collab = $state<CollabFilter>("all");
  size = $state<SizeFilter>("all");
  sortKey = $state<SortKey>("default");
  sortDir = $state<SortDir>("asc");

  /** Filters inside the panel that differ from their default. */
  active = $derived(
    [this.visibility !== "all", this.cover !== "all", this.collab !== "all", this.size !== "all"].filter(Boolean).length,
  );

  constructor() {
    try {
      Object.assign(this, JSON.parse(localStorage.getItem(KEY) ?? "{}"));
    } catch {
      /* ignore corrupt settings */
    }
    $effect.root(() => {
      $effect(() => {
        localStorage.setItem(
          KEY,
          JSON.stringify({
            owned: this.owned,
            followed: this.followed,
            visibility: this.visibility,
            cover: this.cover,
            collab: this.collab,
            size: this.size,
            sortKey: this.sortKey,
            sortDir: this.sortDir,
          }),
        );
      });
    });
  }

  reset() {
    this.visibility = "all";
    this.cover = "all";
    this.collab = "all";
    this.size = "all";
    this.owned = true;
    this.followed = true;
  }

  /** Clicking a column header: same key flips direction, new key starts ascending. */
  sortBy(key: SortKey) {
    if (this.sortKey === key) this.sortDir = this.sortDir === "asc" ? "desc" : "asc";
    else {
      this.sortKey = key;
      this.sortDir = key === "tracks" ? "desc" : "asc";
    }
  }

  apply(list: Playlist[], opts: { ownership: boolean; query: string }): Playlist[] {
    const q = opts.query.trim().toLowerCase();
    const out = list.filter((p) => {
      if (opts.ownership && !(p.owned ? this.owned : this.followed)) return false;
      if (this.visibility === "public" && p.public !== true) return false;
      if (this.visibility === "private" && p.public !== false) return false;
      if (this.cover !== "all" && coverKind(p) !== this.cover) return false;
      if (this.collab === "only" && !p.collaborative) return false;
      if (this.collab === "hide" && p.collaborative) return false;
      if (this.size !== "all") {
        const n = p.tracks;
        if (n == null) return false;
        if (this.size === "empty" && n !== 0) return false;
        if (this.size === "small" && !(n >= 1 && n <= 20)) return false;
        if (this.size === "medium" && !(n >= 21 && n <= 100)) return false;
        if (this.size === "large" && !(n > 100)) return false;
      }
      return !q || p.name.toLowerCase().includes(q) || p.ownerName.toLowerCase().includes(q);
    });

    if (this.sortKey === "default") return this.sortDir === "desc" ? out.reverse() : out;

    const rank = { custom: 0, mosaic: 1, none: 2 };
    const cmp: Record<Exclude<SortKey, "default">, (a: Playlist, b: Playlist) => number> = {
      name: (a, b) => collator.compare(a.name, b.name),
      tracks: (a, b) => (a.tracks ?? -1) - (b.tracks ?? -1),
      owner: (a, b) => collator.compare(a.ownerName, b.ownerName) || collator.compare(a.name, b.name),
      visibility: (a, b) => Number(b.public === true) - Number(a.public === true) || collator.compare(a.name, b.name),
      cover: (a, b) => rank[coverKind(a)] - rank[coverKind(b)] || collator.compare(a.name, b.name),
    };
    const f = cmp[this.sortKey];
    const dir = this.sortDir === "asc" ? 1 : -1;
    // Stable sort keeps library order among ties.
    return out
      .map((p, i) => ({ p, i }))
      .sort((x, y) => dir * f(x.p, y.p) || x.i - y.i)
      .map((x) => x.p);
  }
}

export const filters = new Filters();
